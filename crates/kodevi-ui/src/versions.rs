//! "Son çalışan sürüme dön": the last versions of each file that was run.
//!
//! Every time a saved file runs, its text is kept in Kodevi's data folder,
//! in `surumler/<key>/`, where the key comes from the file's path. A run
//! that ends without an error marks its version as one that worked. At most
//! [`LIMIT`] versions are kept per file; the oldest go first.
//!
//! The text never leaves the student's computer, and a missing or broken
//! folder is never an error: it only means there is nothing to go back to.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Versions kept per file.
pub const LIMIT: usize = 20;

/// Files larger than this (in bytes) get no versions, so twenty copies of
/// a huge file never fill a school computer's disk.
pub const MAX_BYTES: usize = 1_000_000;

const FOLDER: &str = "surumler";
const INDEX: &str = "liste.toml";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Index {
    /// The file these versions belong to, to tell two files apart should
    /// their keys ever be the same.
    dosya: PathBuf,
    /// Oldest first.
    surum: Vec<Entry>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Entry {
    /// Number of the copy, `<no>.py`; never reused for one file.
    no: u64,
    /// Seconds since 1970 when it was run.
    zaman: u64,
    /// The run ended without an error.
    calisti: bool,
}

/// A version to go back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub no: u64,
    /// Seconds since 1970 when it ran.
    pub time: u64,
    pub text: String,
}

/// The folder of `file`'s versions.
fn folder(root: &Path, file: &Path) -> PathBuf {
    root.join(FOLDER).join(format!("{:016x}", key(file)))
}

/// The path as the versions compare it: Windows paths ignore case, so
/// `C:\Okul\Ders.py` and `c:\okul\ders.py` are one file.
fn normal(file: &Path) -> String {
    file.to_string_lossy().to_lowercase()
}

/// FNV-1a of the path: stable between Kodevi versions, unlike std's hasher.
fn key(file: &Path) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normal(file).bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn read_index(dir: &Path, file: &Path) -> Index {
    let index = fs::read_to_string(dir.join(INDEX))
        .ok()
        .and_then(|text| toml::from_str::<Index>(&text).ok())
        .unwrap_or_default();
    if normal(&index.dosya) == normal(file) {
        index
    } else {
        Index::default()
    }
}

fn write_index(dir: &Path, index: &Index) -> io::Result<()> {
    let text = toml::to_string(index).map_err(io::Error::other)?;
    let temp = dir.join("liste.tmp");
    fs::write(&temp, text)?;
    fs::rename(temp, dir.join(INDEX))
}

fn copy_path(dir: &Path, no: u64) -> PathBuf {
    dir.join(format!("{no}.py"))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Keeps `text` as the newest version of `file`, run now, and returns its
/// number. Running the same text again keeps no second copy.
pub fn record(root: &Path, file: &Path, text: &str) -> io::Result<u64> {
    if text.len() > MAX_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "file too large to keep versions of",
        ));
    }
    let dir = folder(root, file);
    fs::create_dir_all(&dir)?;
    let mut index = read_index(&dir, file);
    index.dosya = file.to_path_buf();
    if let Some(last) = index.surum.last_mut()
        && fs::read_to_string(copy_path(&dir, last.no)).is_ok_and(|old| old == text)
    {
        last.zaman = now();
        let no = last.no;
        write_index(&dir, &index)?;
        return Ok(no);
    }
    let no = index.surum.last().map_or(1, |last| last.no + 1);
    fs::write(copy_path(&dir, no), text)?;
    index.surum.push(Entry {
        no,
        zaman: now(),
        calisti: false,
    });
    while index.surum.len() > LIMIT {
        let old = index.surum.remove(0);
        let _ = fs::remove_file(copy_path(&dir, old.no));
    }
    write_index(&dir, &index)?;
    Ok(no)
}

/// Marks version `no` of `file` as one that ran without an error.
pub fn mark_worked(root: &Path, file: &Path, no: u64) -> io::Result<()> {
    let dir = folder(root, file);
    let mut index = read_index(&dir, file);
    match index.surum.iter_mut().find(|entry| entry.no == no) {
        Some(entry) if !entry.calisti => {
            entry.calisti = true;
            write_index(&dir, &index)
        }
        _ => Ok(()),
    }
}

/// The newest version of `file` that ran without an error and whose text
/// is not `current`.
pub fn last_working(root: &Path, file: &Path, current: &str) -> Option<Version> {
    let dir = folder(root, file);
    let index = read_index(&dir, file);
    index
        .surum
        .iter()
        .rev()
        .filter(|entry| entry.calisti)
        .find_map(|entry| {
            let text = fs::read_to_string(copy_path(&dir, entry.no)).ok()?;
            (text != current).then_some(Version {
                no: entry.no,
                time: entry.zaman,
                text,
            })
        })
}

/// One line of the preview of a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// The line stays; its number in the new text.
    Same(u32, String),
    /// The line goes; its number in the current text.
    Removed(u32, String),
    /// The line comes back; its number in the new text.
    Added(u32, String),
}

/// Longest texts compared line by line; longer ones get no preview lines.
const DIFF_LIMIT: usize = 3000;

/// Most cells of the comparison table (about 4 MB). Two long texts that
/// differ almost everywhere get no preview lines rather than a huge table.
const TABLE_LIMIT: usize = 1_000_000;

/// The lines that change from `current` to `new`, each with up to one line
/// around it, and how many lines change in all (a line changed in place
/// counts once). Texts too long to compare
/// give no lines.
pub fn changes(current: &str, new: &str) -> (Vec<Line>, usize) {
    let a: Vec<&str> = current.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    if a.len() > DIFF_LIMIT || b.len() > DIFF_LIMIT {
        return (Vec::new(), a.len().max(b.len()));
    }
    // Common start and end first: most changes are a few lines.
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..]
        .iter()
        .rev()
        .zip(b[start..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (x, y) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    if (x.len() + 1).saturating_mul(y.len() + 1) > TABLE_LIMIT {
        return (Vec::new(), x.len().max(y.len()));
    }
    // Longest common subsequence of the middle.
    let mut table = vec![vec![0u32; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            table[i][j] = if x[i] == y[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    let mut all = Vec::new();
    for (i, line) in a[..start].iter().enumerate() {
        all.push(Line::Same(i as u32 + 1, (*line).to_string()));
    }
    let (mut i, mut j) = (0, 0);
    while i < x.len() || j < y.len() {
        if i < x.len() && j < y.len() && x[i] == y[j] {
            all.push(Line::Same((start + j) as u32 + 1, x[i].to_string()));
            i += 1;
            j += 1;
        } else if j < y.len() && (i == x.len() || table[i][j + 1] > table[i + 1][j]) {
            all.push(Line::Added((start + j) as u32 + 1, y[j].to_string()));
            j += 1;
        } else {
            all.push(Line::Removed((start + i) as u32 + 1, x[i].to_string()));
            i += 1;
        }
    }
    for (k, line) in b[b.len() - end..].iter().enumerate() {
        all.push(Line::Same(
            (b.len() - end + k) as u32 + 1,
            (*line).to_string(),
        ));
    }
    // A line changed in place counts once.
    let removed = all
        .iter()
        .filter(|l| matches!(l, Line::Removed(..)))
        .count();
    let added = all.iter().filter(|l| matches!(l, Line::Added(..))).count();
    let changed = removed.max(added);
    let near = |k: usize| {
        all[k.saturating_sub(1)..(k + 2).min(all.len())]
            .iter()
            .any(|l| !matches!(l, Line::Same(..)))
    };
    let shown = (0..all.len())
        .filter(|&k| near(k))
        .map(|k| all[k].clone())
        .collect();
    (shown, changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> PathBuf {
        PathBuf::from(format!("C:/okul/{name}.py"))
    }

    #[test]
    fn keeps_twenty_versions_and_finds_the_last_working_one() {
        let root = crate::recovery::tests::temp_root("surumler");
        let path = file("ders");
        assert_eq!(last_working(&root, &path, ""), None);

        let one = record(&root, &path, "print(1)\n").unwrap();
        mark_worked(&root, &path, one).unwrap();
        let two = record(&root, &path, "print(2\n").unwrap();
        assert_ne!(one, two);
        // The same text run again is the same version.
        assert_eq!(record(&root, &path, "print(2\n").unwrap(), two);

        let back = last_working(&root, &path, "print(2\n").unwrap();
        assert_eq!(back.text, "print(1)\n");
        // Nothing to go back to when the text already is that version.
        assert_eq!(last_working(&root, &path, "print(1)\n"), None);
        // Another file has its own versions.
        assert_eq!(last_working(&root, &file("baska"), ""), None);

        for n in 0..30 {
            record(&root, &path, &format!("print({n})\n")).unwrap();
        }
        let dir = folder(&root, &path);
        let copies = fs::read_dir(&dir)
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|x| x == "py")
            })
            .count();
        assert_eq!(copies, LIMIT);
        // The working version was the oldest, so it is gone now.
        assert_eq!(last_working(&root, &path, ""), None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_broken_index_means_no_versions() {
        let root = crate::recovery::tests::temp_root("surumler-bozuk");
        let path = file("ders");
        let no = record(&root, &path, "x = 1\n").unwrap();
        mark_worked(&root, &path, no).unwrap();
        fs::write(folder(&root, &path).join(INDEX), "bozuk [[").unwrap();
        assert_eq!(last_working(&root, &path, ""), None);
        // Recording again starts over and works.
        let no = record(&root, &path, "x = 2\n").unwrap();
        mark_worked(&root, &path, no).unwrap();
        assert_eq!(last_working(&root, &path, "").unwrap().text, "x = 2\n");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn turkish_letters_spaces_and_case_keep_one_history() {
        let root = crate::recovery::tests::temp_root("surumler-ad");
        let path = PathBuf::from("C:/Okul Ödevleri/Çarpım tablosu.py");
        let no = record(&root, &path, "x = 1\n").unwrap();
        mark_worked(&root, &path, no).unwrap();
        // The same file opened with other letter case on Windows.
        let other = PathBuf::from("c:/okul ödevleri/çarpım TABLOSU.py");
        assert_eq!(last_working(&root, &other, "").unwrap().text, "x = 1\n");
        let two = record(&root, &other, "x = 2\n").unwrap();
        assert_eq!(two, no + 1, "the history went on, it did not start over");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_huge_file_gets_no_versions() {
        let root = crate::recovery::tests::temp_root("surumler-buyuk");
        let path = file("buyuk");
        let text = "x = 1\n".repeat(MAX_BYTES / 6 + 1);
        assert!(record(&root, &path, &text).is_err());
        assert!(!folder(&root, &path).exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn two_long_different_texts_skip_the_line_preview() {
        let a: String = (0..2000).map(|i| format!("a{i}\n")).collect();
        let b: String = (0..2000).map(|i| format!("b{i}\n")).collect();
        let (lines, changed) = changes(&a, &b);
        assert!(lines.is_empty());
        assert_eq!(changed, 2000);
        // Long texts with a small change still get their preview.
        let c = a.replacen("a1000\n", "x\n", 1);
        let (lines, changed) = changes(&a, &c);
        assert_eq!(changed, 1);
        assert_eq!(lines.len(), 4);
    }

    #[test]
    fn changes_shows_changed_lines_with_one_line_around() {
        let current = "a\nb\nc\nX\nd\ne\nf\n";
        let new = "a\nb\nc\nY\nd\ne\nf\n";
        let (lines, changed) = changes(current, new);
        assert_eq!(changed, 1);
        assert_eq!(
            lines,
            vec![
                Line::Same(3, "c".into()),
                Line::Removed(4, "X".into()),
                Line::Added(4, "Y".into()),
                Line::Same(5, "d".into()),
            ]
        );
        let (lines, changed) = changes("a\n", "a\nb\n");
        assert_eq!(changed, 1);
        assert_eq!(
            lines,
            vec![Line::Same(1, "a".into()), Line::Added(2, "b".into())]
        );
    }
}
