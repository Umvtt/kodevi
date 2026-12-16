//! Öğretmen: making an Ödev paketi and checking the hand-ins (F1 commands
//! only, D-072). Nothing here runs student code by itself: a check starts
//! only when the teacher presses the button, one file at a time, in the
//! limited runner.

use std::path::{Path, PathBuf};

use kodevi_i18n::t;
use serde::Deserialize;

use crate::exercise::{Case, Exercise};
use crate::package::{self, Package};

/// More hand-in files than this in one folder are not listed.
pub const MAX_FILES: usize = 200;
/// The teacher's own extra checks, kept next to the hand-ins.
pub const EXTRA_FILE: &str = "ek-kontrol.toml";

/// What the Öğretmen part of the Alıştırmalar panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Teacher {
    Make(Maker),
    HandIns(HandIns),
}

/// "Ödev paketi oluştur": the exercise and the due date being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maker {
    pub exercise: Exercise,
    pub due: String,
    pub busy: bool,
}

/// "Teslimleri kontrol et": the hand-in files of one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandIns {
    pub folder: PathBuf,
    /// `ek-kontrol.toml`: none, its checks, or why it was not read.
    pub extra: Option<Result<Vec<Case>, String>>,
    pub items: Vec<Item>,
    /// More files than [`MAX_FILES`] were found.
    pub cut: bool,
    /// The item being checked now.
    pub checking: Option<usize>,
    /// Hepsini kontrol et goes on to the next item when one is done.
    pub all: bool,
}

/// One hand-in file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub path: PathBuf,
    /// The package, or why it could not be read.
    pub package: Result<Package, String>,
    pub result: Option<Outcome>,
}

impl Item {
    /// The file name, as shown.
    pub fn file_name(&self) -> String {
        crate::package::clean_label(&crate::files::display_name(&self.path), 120)
    }

    /// The answer inside, if this is a hand-in.
    pub fn code(&self) -> Option<&str> {
        self.package
            .as_ref()
            .ok()
            .and_then(|p| p.hand_in.as_ref())
            .map(|h| h.code.as_str())
    }
}

/// What a check of one hand-in found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Done(Tally),
    /// The code deletes files or runs programs, so it was not run.
    Risky,
    /// The check could not run; why.
    Failed(String),
}

/// Cases passed out of all, counted apart. Every case is run, so a
/// failure does not hide the ones after it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    pub samples: (usize, usize),
    pub checks: (usize, usize),
    pub extra: (usize, usize),
    /// Cases not run because the program ran out of time twice.
    pub skipped: usize,
}

impl Tally {
    pub fn all_passed(&self) -> bool {
        self.samples.0 == self.samples.1
            && self.checks.0 == self.checks.1
            && self.extra.0 == self.extra.1
    }
}

/// Empties `dir` (Kodevi's own run folder for hand-ins) and makes it
/// again. On Windows a program that just ended may hold a file for a
/// moment, so it tries a few times.
pub fn fresh_folder(dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let mut last = Ok(());
    for _ in 0..5 {
        last = match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
        if last.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    last?;
    std::fs::create_dir_all(dir)?;
    Ok(dir.to_path_buf())
}

/// The exercise for "Ödev paketi oluştur": the file in front when it is an
/// exercise file, else the exercise open in the panel.
pub fn source(
    text: Option<&str>,
    is_toml: bool,
    open: Option<&Exercise>,
) -> Result<Exercise, String> {
    if let Some(text) = text
        && is_toml
    {
        return Exercise::parse(text).map_err(|why| t!("ogretmen.toml-bozuk", neden = why));
    }
    open.cloned()
        .ok_or_else(|| t!("ogretmen.alistirma-yok").to_string())
}

/// Lists and reads the hand-in files of `folder` and its extra checks.
/// Blocking; reads files only, runs nothing.
pub fn scan(folder: &Path) -> Result<HandIns, String> {
    let entries =
        std::fs::read_dir(folder).map_err(|e| t!("ogretmen.klasor-okunamadi", hata = e))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && package::is_package(p))
        .collect();
    paths.sort_by_key(|p| crate::files::display_name(p).to_lowercase());
    let cut = paths.len() > MAX_FILES;
    paths.truncate(MAX_FILES);
    let items = paths
        .into_iter()
        .map(|path| {
            let package = package::load(&path).and_then(|p| {
                if p.hand_in.is_some() {
                    Ok(p)
                } else {
                    Err(t!("ogretmen.cevap-yok").to_string())
                }
            });
            Item {
                path,
                package,
                result: None,
            }
        })
        .collect();
    let extra_path = folder.join(EXTRA_FILE);
    let extra = extra_path.is_file().then(|| read_extra(&extra_path));
    Ok(HandIns {
        folder: folder.to_path_buf(),
        extra,
        items,
        cut,
        checking: None,
        all: false,
    })
}

/// `ek-kontrol.toml`: `[[kontrol]]` tables, as in an exercise file.
fn read_extra(path: &Path) -> Result<Vec<Case>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Extra {
        kontrol: Vec<Case>,
    }
    let text = std::fs::read(path)
        .ok()
        .filter(|b| b.len() <= 256 * 1024)
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| t!("ogretmen.ek-okunamadi").to_string())?;
    let extra: Extra = toml::from_str(&text.replace("\r\n", "\n"))
        .map_err(|e| t!("ogretmen.ek-bozuk", neden = e.message()))?;
    if extra.kontrol.len() > 50 {
        return Err(t!("ogretmen.ek-cok").to_string());
    }
    Ok(extra.kontrol)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hand_in_runs_in_an_empty_folder() {
        let base = std::env::temp_dir().join(format!("kodevi-taze-{}", std::process::id()));
        let dir = base.join("teslim");
        std::fs::create_dir_all(dir.join("alt")).unwrap();
        // What an earlier hand-in left: a file named like a module.
        std::fs::write(dir.join("random.py"), "raise SystemExit(5)").unwrap();
        std::fs::write(dir.join("alt").join("not.txt"), "x").unwrap();
        let fresh = fresh_folder(&dir).unwrap();
        assert_eq!(fresh, dir);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        // Also when it is not there yet.
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(fresh_folder(&dir).unwrap().is_dir());
        std::fs::remove_dir_all(&base).unwrap();
    }

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("kodevi-ogretmen-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_folder_lists_hand_ins_and_says_why_others_are_not() {
        let dir = folder("tara");
        let exercise = crate::exercise::find("selam").unwrap().clone();
        let package = Package::new(exercise, None);
        std::fs::write(dir.join("bos.kodevi-odev"), package.write()).unwrap();
        let student = package::Student {
            ad: "Ece Kaya".into(),
            ..Default::default()
        };
        std::fs::write(
            dir.join("Ece-teslim.KODEVI-ODEV"),
            package.write_hand_in("print('Merhaba')\n", None, &student),
        )
        .unwrap();
        std::fs::write(dir.join("bozuk.kodevi-odev"), b"bu bir paket degil").unwrap();
        std::fs::write(dir.join("not.txt"), b"x").unwrap();
        std::fs::create_dir_all(dir.join("klasor.kodevi-odev")).unwrap();
        std::fs::write(
            dir.join(EXTRA_FILE),
            "[[kontrol]]\ngirdi = [\"Ada\"]\ncikti = \"Merhaba Ada\"\n",
        )
        .unwrap();

        let found = scan(&dir).unwrap();
        let names: Vec<String> = found.items.iter().map(Item::file_name).collect();
        assert_eq!(
            names,
            [
                "bos.kodevi-odev",
                "bozuk.kodevi-odev",
                "Ece-teslim.KODEVI-ODEV"
            ]
        );
        assert!(found.items[0].package.is_err());
        assert!(found.items[1].package.is_err());
        assert_eq!(found.items[2].code(), Some("print('Merhaba')\n"));
        assert_eq!(found.extra.unwrap().unwrap().len(), 1);
        assert!(!found.cut);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_broken_extra_file_says_why() {
        let dir = folder("ek");
        std::fs::write(dir.join(EXTRA_FILE), "[[kontrol]]\ngirdi = 3\n").unwrap();
        let found = scan(&dir).unwrap();
        assert!(found.extra.unwrap().is_err());
        assert!(found.items.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_source_is_the_toml_in_front_or_the_open_exercise() {
        let open = crate::exercise::find("selam");
        let toml = crate::package::exercise_toml(crate::exercise::find("iki-sayi").unwrap());
        assert_eq!(source(Some(&toml), true, open).unwrap().id, "iki-sayi");
        assert_eq!(source(Some("print(1)"), false, open).unwrap().id, "selam");
        assert!(source(Some("id = 3"), true, open).is_err());
        assert!(source(None, false, None).is_err());
    }
}
