//! Programlarım: the folder where Kodevi keeps the student's programs
//! without asking (D-076).
//!
//! It is `Kodevi` in the student's Belgeler (Documents) folder. When that
//! folder is missing, moved or cannot be written (a school network drive
//! that is offline), Kodevi falls back to `Programlarım` in its own data
//! folder and says so once.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use crate::files;

/// The name of Kodevi's folder inside Belgeler.
pub const FOLDER: &str = "Kodevi";
/// The fallback folder inside Kodevi's data folder.
pub const FALLBACK: &str = "Programlarım";

/// Where programs are kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub path: PathBuf,
    /// Belgeler could not be used; this is the fallback folder.
    pub fallback: bool,
}

/// Finds (and creates) the programs folder. `KODEVI_PROGRAMLAR` overrides
/// it, for tests and for schools that want another place.
pub fn find(data_root: Option<&Path>) -> Option<Folder> {
    if let Some(path) = std::env::var_os("KODEVI_PROGRAMLAR") {
        let path = PathBuf::from(path);
        if usable(&path) {
            return Some(Folder {
                path,
                fallback: false,
            });
        }
    }
    find_in(documents_folder().as_deref(), data_root)
}

/// Checks the programs folder again before a program is saved or listed.
/// When it was deleted, or Belgeler was moved, while Kodevi was open, it
/// is found again the same way as at start, which may mean the fallback
/// folder. `None` when nothing could be found; the caller keeps going
/// without Programlarım.
pub fn recheck(current: &Folder, data_root: Option<&Path>) -> Option<Folder> {
    if current.path.is_dir() {
        return Some(current.clone());
    }
    find(data_root)
}

/// [`recheck`] with the Belgeler folder given.
#[cfg(test)]
fn recheck_in(
    current: &Folder,
    documents: Option<&Path>,
    data_root: Option<&Path>,
) -> Option<Folder> {
    if current.path.is_dir() {
        return Some(current.clone());
    }
    find_in(documents, data_root)
}

/// [`find`] with the Belgeler folder given.
fn find_in(documents: Option<&Path>, data_root: Option<&Path>) -> Option<Folder> {
    if let Some(documents) = documents {
        let path = documents.join(FOLDER);
        if documents.is_dir() && usable(&path) {
            return Some(Folder {
                path,
                fallback: false,
            });
        }
    }
    let path = data_root?.join(FALLBACK);
    usable(&path).then_some(Folder {
        path,
        fallback: true,
    })
}

/// Creates `path` if needed and checks that a file can be written there.
fn usable(path: &Path) -> bool {
    if std::fs::create_dir_all(path).is_err() {
        return false;
    }
    let probe = path.join(".kodevi-yazma-denemesi");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The student's Belgeler folder. On Windows it is read from the shell's
/// own record, so a Documents folder moved to OneDrive or a network drive
/// is found too.
fn documents_folder() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(path) = windows::documents() {
            return Some(path);
        }
        std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join("Documents"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Documents"))
    }
}

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";

    pub fn documents() -> Option<PathBuf> {
        let reg = std::env::var_os("SystemRoot")
            .map(|root| PathBuf::from(root).join("System32").join("reg.exe"))?;
        let output = Command::new(reg)
            .args(["query", KEY, "/v", "Personal"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        super::parse_reg_value(&String::from_utf8_lossy(&output.stdout))
    }
}

/// The value of a `reg query /v` answer: `    Personal    REG_SZ    C:\...`.
#[cfg_attr(not(windows), allow(dead_code))]
fn parse_reg_value(answer: &str) -> Option<PathBuf> {
    answer.lines().find_map(|line| {
        let (_, value) = line.split_once("REG_SZ")?;
        let value = value.trim();
        (!value.is_empty()).then(|| PathBuf::from(value))
    })
}

/// The name of a new program: "Programım 1", "Programım 2", … the first
/// one that is neither a file in `folder` nor in `taken`.
pub fn new_name(folder: &Path, taken: &[PathBuf]) -> String {
    let base = kodevi_i18n::t!("programlar.yeni-ad");
    for n in 1.. {
        let name = format!("{base} {n}");
        let path = folder.join(format!("{name}.{}", files::KDV));
        if !path.exists() && !taken.contains(&path) {
            return name;
        }
    }
    unreachable!("there is always a free number")
}

/// A free `.kdv` path in `folder` for a program called `name` (an example,
/// an exercise or a recovered program): `name.kdv`, then `name (2).kdv`, …
pub fn free_path(folder: &Path, name: &str, taken: &[PathBuf]) -> PathBuf {
    // An example's .py name becomes a .kdv one.
    let stem = stem(&files::save_name(name, false, false));
    let stem = clean(&stem);
    for n in 1.. {
        let file = if n == 1 {
            format!("{stem}.{}", files::KDV)
        } else {
            format!("{stem} ({n}).{}", files::KDV)
        };
        let path = folder.join(file);
        if !path.exists() && !taken.contains(&path) {
            return path;
        }
    }
    unreachable!("there is always a free number")
}

/// A program's name without `.kdv`; other files keep their extension.
pub fn stem(name: &str) -> String {
    let path = Path::new(name);
    if files::is_kdv(path) {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| name.to_string())
    } else {
        name.to_string()
    }
}

/// Leaves out what Windows does not allow in a file name.
pub fn clean(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| {
            !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') && !c.is_control()
        })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches('.').trim().to_string();
    if cleaned.is_empty() {
        kodevi_i18n::t!("programlar.yeni-ad").to_string()
    } else {
        cleaned
    }
}

/// The folder in Kodevi's data folder that deleted programs move to.
pub const BIN: &str = "silinen-programlar";

/// How many programs Başlangıç shows.
pub const SHOWN: usize = 24;
/// Files bigger than this get no picture on Başlangıç.
const PICTURE_MAX_BYTES: u64 = 200_000;

/// A small picture of a program's flowchart (its main program).
pub type Picture = Arc<(kodevi_akis::chart::Diagram, kodevi_akis::layout::Layout)>;

/// One program on Başlangıç.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub path: PathBuf,
    pub name: String,
    pub changed: SystemTime,
    /// In Programlarım, so it can be renamed and deleted there. Recent
    /// files from elsewhere are only opened.
    pub own: bool,
    pub picture: Option<Picture>,
}

/// The programs for Başlangıç: those in `folder` (`.kdv` and `.py`) and
/// recently opened files from elsewhere that still exist, newest first, at
/// most [`SHOWN`]. Reads the files, so it runs on a background thread.
pub fn list(folder: Option<&Path>, recent: &[PathBuf]) -> Vec<Program> {
    let mut programs = Vec::new();
    if let Some(folder) = folder
        && let Ok(entries) = std::fs::read_dir(folder)
    {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(program) = program(&path, true) {
                programs.push(program);
            }
        }
    }
    for path in recent {
        let inside = folder.is_some_and(|f| path.parent() == Some(f));
        if !inside
            && !programs.iter().any(|p| p.path == *path)
            && let Some(program) = program(path, false)
        {
            programs.push(program);
        }
    }
    programs.sort_by(|a, b| b.changed.cmp(&a.changed).then(a.name.cmp(&b.name)));
    programs.truncate(SHOWN);
    for program in &mut programs {
        program.picture = std::fs::metadata(&program.path)
            .ok()
            .filter(|meta| meta.len() <= PICTURE_MAX_BYTES)
            .and_then(|_| std::fs::read_to_string(&program.path).ok())
            .and_then(|code| picture(&code));
    }
    programs
}

fn program(path: &Path, own: bool) -> Option<Program> {
    if !(files::is_kdv(path) || files::is_python(path)) {
        return None;
    }
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    Some(Program {
        name: stem(&files::display_name(path)),
        changed: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        path: path.to_path_buf(),
        own,
        picture: None,
    })
}

/// The main program of `code` as a laid-out flowchart.
pub fn picture(code: &str) -> Option<Picture> {
    use kodevi_akis::layout::{Metrics, Words, layout};
    let chart = kodevi_akis::chart::chart(code);
    let diagram = chart.diagrams.into_iter().find(|d| d.function.is_none())?;
    let laid = layout(&diagram, Words::Turkish, Metrics::default());
    Some(Arc::new((diagram, laid)))
}

/// Moves a deleted program into `bin` instead of removing it, so a
/// mistake can still be undone by hand. Returns where it went.
pub fn delete(path: &Path, bin: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(bin)?;
    let name = files::display_name(path);
    let (base, extension) = match name.rsplit_once('.') {
        Some((base, extension)) => (base.to_string(), format!(".{extension}")),
        None => (name.clone(), String::new()),
    };
    let mut target = bin.join(&name);
    let mut n = 2;
    while target.exists() {
        target = bin.join(format!("{base} ({n}){extension}"));
        n += 1;
    }
    if std::fs::rename(path, &target).is_err() {
        // Another drive (a OneDrive Belgeler, say): copy, then remove.
        std::fs::copy(path, &target)?;
        std::fs::remove_file(path)?;
    }
    Ok(target)
}

/// Moves a deleted program back from the bin, unless a file with its
/// name was made meanwhile (D-144).
pub fn restore(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            kodevi_i18n::t!("baslangic.ayni-ad").to_string(),
        ));
    }
    if std::fs::rename(from, to).is_err() {
        std::fs::copy(from, to)?;
        std::fs::remove_file(from)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("kodevi-programs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn new_programs_get_the_first_free_number() {
        let dir = temp("numbers");
        assert_eq!(new_name(&dir, &[]), "Programım 1");
        std::fs::write(dir.join("Programım 1.kdv"), "").unwrap();
        assert_eq!(new_name(&dir, &[]), "Programım 2");
        let taken = vec![dir.join("Programım 2.kdv")];
        assert_eq!(new_name(&dir, &taken), "Programım 3");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_name_is_made_safe_and_free() {
        let dir = temp("free");
        assert_eq!(
            free_path(&dir, "Çarpım tablosu.kdv", &[]),
            dir.join("Çarpım tablosu.kdv")
        );
        std::fs::write(dir.join("Çarpım tablosu.kdv"), "").unwrap();
        assert_eq!(
            free_path(&dir, "Çarpım tablosu", &[]),
            dir.join("Çarpım tablosu (2).kdv")
        );
        assert_eq!(clean("a/b:c?"), "abc");
        assert_eq!(clean(" ..."), "Programım");
        assert_eq!(stem("x.kdv"), "x");
        assert_eq!(stem("x.py"), "x.py");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_documents_folder_falls_back_to_the_data_folder() {
        let dir = temp("fallback");
        let folder = find_in(Some(&dir.join("Belgeler-yok")), Some(&dir)).unwrap();
        assert!(folder.fallback);
        assert_eq!(folder.path, dir.join(FALLBACK));
        let documents = dir.join("Belgeler");
        std::fs::create_dir_all(&documents).unwrap();
        let folder = find_in(Some(&documents), Some(&dir)).unwrap();
        assert!(!folder.fallback);
        assert_eq!(folder.path, documents.join(FOLDER));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_goes_away_is_found_again() {
        let dir = temp("recheck");
        let documents = dir.join("Belgeler");
        std::fs::create_dir_all(&documents).unwrap();
        let first = find_in(Some(&documents), Some(&dir)).unwrap();
        assert_eq!(first.path, documents.join(FOLDER));
        // Still there: kept as it is.
        assert_eq!(
            recheck_in(&first, Some(&documents), Some(&dir)),
            Some(first.clone())
        );
        // Kodevi's folder deleted while open: made again in Belgeler.
        std::fs::remove_dir_all(&first.path).unwrap();
        assert_eq!(
            recheck_in(&first, Some(&documents), Some(&dir)),
            Some(first.clone())
        );
        assert!(first.path.is_dir());
        // Belgeler moved away while open: the fallback folder, and the old
        // Belgeler is not made again.
        std::fs::rename(&documents, dir.join("Tasinan")).unwrap();
        let again = recheck_in(&first, Some(&documents), Some(&dir)).unwrap();
        assert!(again.fallback);
        assert_eq!(again.path, dir.join(FALLBACK));
        assert!(!documents.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_windows_answer_is_read() {
        let answer = "\r\nHKEY_CURRENT_USER\\Software\\...\\Shell Folders\r\n    Personal    REG_SZ    D:\\Okul\\Belgeler\r\n\r\n";
        assert_eq!(
            parse_reg_value(answer),
            Some(PathBuf::from("D:\\Okul\\Belgeler"))
        );
        assert_eq!(parse_reg_value("hata"), None);
    }

    #[test]
    fn the_list_has_programs_only_newest_first() {
        let dir = temp("list");
        std::fs::write(dir.join("eski.kdv"), "print(1)\n").unwrap();
        std::fs::write(dir.join("not.txt"), "").unwrap();
        std::fs::create_dir(dir.join("klasor.kdv")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(dir.join("yeni.py"), "print(2)\n").unwrap();
        let elsewhere = temp("list-baska");
        std::fs::write(elsewhere.join("odev.py"), "x = 1\n").unwrap();
        let recent = [
            elsewhere.join("odev.py"),
            elsewhere.join("yok.py"),
            dir.join("eski.kdv"),
        ];
        let programs = list(Some(&dir), &recent);
        let names: Vec<&str> = programs.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["odev.py", "yeni.py", "eski"]);
        assert!(!programs[0].own);
        assert!(programs[1].own && programs[2].own);
        assert!(programs.iter().all(|p| p.picture.is_some()));
        assert!(list(Some(&dir.join("yok")), &[]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&elsewhere);
    }

    #[test]
    fn a_deleted_program_goes_to_the_bin() {
        let dir = temp("silme");
        let bin = dir.join("silinenler");
        for _ in 0..2 {
            std::fs::write(dir.join("Programım 1.kdv"), "print(1)\n").unwrap();
            delete(&dir.join("Programım 1.kdv"), &bin).unwrap();
        }
        assert!(!dir.join("Programım 1.kdv").exists());
        assert!(bin.join("Programım 1.kdv").exists());
        assert!(bin.join("Programım 1 (2).kdv").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
