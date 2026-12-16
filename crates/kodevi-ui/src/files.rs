//! File dialogs and file reads and writes, all away from the UI thread.
//!
//! The dialogs are Windows' own (through `rfd`). Kodevi is a Windows app;
//! other systems build it only for tests and get no dialogs.

use std::path::{Path, PathBuf};

use kodevi_editor::encoding::{self, Decoded, Encoding, LineEnding};
use kodevi_editor::file::{self, FileStamp, LoadError};

/// A file read from disk.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub path: PathBuf,
    pub decoded: Decoded,
    pub stamp: FileStamp,
}

/// Why a file could not be opened, in a form the window can explain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// Over 10 MB: the student is asked first.
    TooLarge {
        megabytes: u64,
    },
    /// Over 64 MB: never opens.
    Huge {
        megabytes: u64,
    },
    NotText,
    /// The system's message (shown under a Turkish sentence).
    Io(String),
}

pub async fn load(path: PathBuf) -> Result<Loaded, OpenError> {
    read(path, false)
}

/// Like [`load`], for a large file the student agreed to open.
pub async fn load_large(path: PathBuf) -> Result<Loaded, OpenError> {
    read(path, true)
}

fn read(path: PathBuf, allow_large: bool) -> Result<Loaded, OpenError> {
    let megabytes = |size: u64| size.div_ceil(1024 * 1024);
    match file::load(&path, allow_large) {
        Ok((decoded, stamp)) => Ok(Loaded {
            path,
            decoded,
            stamp,
        }),
        Err(LoadError::TooLarge { size }) => Err(OpenError::TooLarge {
            megabytes: megabytes(size),
        }),
        Err(LoadError::Huge { size }) => Err(OpenError::Huge {
            megabytes: megabytes(size),
        }),
        Err(LoadError::Decode(_)) => Err(OpenError::NotText),
        Err(LoadError::Io(e)) => Err(OpenError::Io(e.to_string())),
    }
}

/// What happened on disk to an open file since Kodevi last read or wrote it.
#[derive(Debug, Clone)]
pub enum DiskChange {
    /// Another program changed it; its new content.
    Changed(Loaded),
    /// It is gone (deleted, moved, or its USB stick removed).
    Deleted,
}

/// Compares each file with the stamp Kodevi knows and reads the ones that
/// changed. Only metadata is read for the unchanged ones.
pub async fn check_disk(files: Vec<(u64, PathBuf, FileStamp)>) -> Vec<(u64, DiskChange)> {
    let mut changes = Vec::new();
    for (id, path, known) in files {
        match FileStamp::of(&path) {
            Ok(stamp) if stamp == known => {}
            Ok(_) => {
                // A file that became unreadable or binary is left alone.
                if let Ok(loaded) = read(path, true) {
                    changes.push((id, DiskChange::Changed(loaded)));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                changes.push((id, DiskChange::Deleted));
            }
            Err(_) => {}
        }
    }
    changes
}

/// A finished save.
#[derive(Debug, Clone)]
pub struct Saved {
    pub path: PathBuf,
    pub stamp: FileStamp,
    /// The encoding actually written: UTF-8 when the file's own encoding
    /// could not store every character.
    pub encoding: Encoding,
    /// Set when the encoding had to change to UTF-8.
    pub switched_to_utf8: bool,
    /// The line ends written (a `.kdv` file always gets LF).
    pub line_ending: LineEnding,
}

/// A Kodevi program file: plain UTF-8 Python with LF line ends, no BOM
/// (docs/KDV-BICIMI.md, D-075).
pub const KDV: &str = "kdv";

/// True for a `.kdv` file.
pub fn is_kdv(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(KDV))
}

/// True for a `.py` or `.pyw` file.
pub fn is_python(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("py") || e.eq_ignore_ascii_case("pyw"))
}

/// The name to suggest when saving a program called `name`: `.py` when
/// `python` is set (or the file already is a Python file and `keep_python`),
/// otherwise `.kdv`.
pub fn save_name(name: &str, python: bool, keep_python: bool) -> String {
    let path = Path::new(name);
    let stem = if is_kdv(path) || is_python(path) {
        path.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| name.to_string())
    } else {
        name.to_string()
    };
    if python {
        format!("{stem}.py")
    } else if keep_python && is_python(path) {
        name.to_string()
    } else {
        format!("{stem}.{KDV}")
    }
}

pub async fn save(
    path: PathBuf,
    text: String,
    encoding: Encoding,
    line_ending: LineEnding,
) -> Result<Saved, String> {
    // A .kdv file is always UTF-8 without a BOM, with LF line ends.
    let (encoding, line_ending) = if is_kdv(&path) {
        (Encoding::Utf8, LineEnding::Lf)
    } else {
        (encoding, line_ending)
    };
    let (bytes, encoding, switched) = match encoding::encode(&text, encoding, line_ending) {
        Ok(bytes) => (bytes, encoding, false),
        Err(_) => (
            encoding::encode(&text, Encoding::Utf8, line_ending).map_err(|e| e.to_string())?,
            Encoding::Utf8,
            true,
        ),
    };
    let stamp = file::save(&path, &bytes).map_err(|e| e.to_string())?;
    Ok(Saved {
        path,
        stamp,
        encoding,
        switched_to_utf8: switched,
        line_ending,
    })
}

/// The file name for a tab.
pub fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Asks for a Python file to open.
pub async fn pick_file(folder: Option<PathBuf>) -> Option<PathBuf> {
    dialogs::pick_file(folder).await
}

/// Asks where to save, suggesting `name` (a `.kdv` or `.py` name). The
/// first file type offered follows the name's extension.
pub async fn pick_save_path(name: String, folder: Option<PathBuf>) -> Option<PathBuf> {
    dialogs::pick_save_path(name, folder).await
}

/// Asks where to save an exported flowchart (`name` ends in the
/// extension of the format).
pub async fn pick_export_path(
    title: &'static str,
    name: String,
    folder: Option<PathBuf>,
    kind: &'static str,
    extension: &'static str,
) -> Option<PathBuf> {
    dialogs::pick_export_path(title, name, folder, kind, extension).await
}

/// Asks for a folder to show in the file panel.
pub async fn pick_folder(folder: Option<PathBuf>) -> Option<PathBuf> {
    dialogs::pick_folder(folder).await
}

/// True when this system can show file dialogs.
pub const HAS_DIALOGS: bool = cfg!(windows);

#[cfg(windows)]
mod dialogs {
    use std::path::PathBuf;

    use kodevi_i18n::t;
    use rfd::AsyncFileDialog;

    fn dialog(folder: Option<PathBuf>) -> AsyncFileDialog {
        let dialog = AsyncFileDialog::new()
            .add_filter(t!("dosya.programlar"), &[super::KDV, "py", "pyw"])
            .add_filter(t!("dosya.metin-dosyalari"), &["txt", "csv", "md"])
            .add_filter(t!("dosya.tum-dosyalar"), &["*"]);
        match folder {
            Some(folder) => dialog.set_directory(folder),
            None => dialog,
        }
    }

    pub async fn pick_file(folder: Option<PathBuf>) -> Option<PathBuf> {
        dialog(folder)
            .set_title(t!("dosya.ac-baslik"))
            .pick_file()
            .await
            .map(|handle| handle.path().to_path_buf())
    }

    pub async fn pick_folder(folder: Option<PathBuf>) -> Option<PathBuf> {
        let dialog = AsyncFileDialog::new().set_title(t!("dosya.klasor-baslik"));
        match folder {
            Some(folder) => dialog.set_directory(folder),
            None => dialog,
        }
        .pick_folder()
        .await
        .map(|handle| handle.path().to_path_buf())
    }

    pub async fn pick_export_path(
        title: &'static str,
        name: String,
        folder: Option<PathBuf>,
        kind: &'static str,
        extension: &'static str,
    ) -> Option<PathBuf> {
        let dialog = AsyncFileDialog::new()
            .add_filter(kind, &[extension])
            .set_title(title)
            .set_file_name(name);
        match folder {
            Some(folder) => dialog.set_directory(folder),
            None => dialog,
        }
        .save_file()
        .await
        .map(|handle| handle.path().to_path_buf())
    }

    pub async fn pick_save_path(name: String, folder: Option<PathBuf>) -> Option<PathBuf> {
        let kdv = (t!("dosya.kdv-dosyalari"), [super::KDV].as_slice());
        let python = (t!("dosya.python-dosyalari"), ["py", "pyw"].as_slice());
        let [first, second] = if super::is_python(std::path::Path::new(&name)) {
            [python, kdv]
        } else {
            [kdv, python]
        };
        let dialog = AsyncFileDialog::new()
            .add_filter(first.0, first.1)
            .add_filter(second.0, second.1);
        match folder {
            Some(folder) => dialog.set_directory(folder),
            None => dialog,
        }
        .set_title(t!("dosya.kaydet-baslik"))
        .set_file_name(name)
        .save_file()
        .await
        .map(|handle| handle.path().to_path_buf())
    }
}

#[cfg(not(windows))]
mod dialogs {
    use std::path::PathBuf;

    pub async fn pick_file(_folder: Option<PathBuf>) -> Option<PathBuf> {
        None
    }

    pub async fn pick_folder(_folder: Option<PathBuf>) -> Option<PathBuf> {
        None
    }

    pub async fn pick_save_path(_name: String, _folder: Option<PathBuf>) -> Option<PathBuf> {
        None
    }

    pub async fn pick_export_path(
        _title: &'static str,
        _name: String,
        _folder: Option<PathBuf>,
        _kind: &'static str,
        _extension: &'static str,
    ) -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_programs_are_offered_as_kdv_and_python_files_stay_python() {
        assert_eq!(save_name("adsız-1.kdv", false, false), "adsız-1.kdv");
        assert_eq!(save_name("adsız-1.kdv", true, false), "adsız-1.py");
        // An example or an old name without .kdv becomes a .kdv program.
        assert_eq!(save_name("asal-mi.py", false, false), "asal-mi.kdv");
        assert_eq!(save_name("notlar", false, false), "notlar.kdv");
        // A .py file that was opened stays .py unless asked otherwise.
        assert_eq!(save_name("oyun.py", false, true), "oyun.py");
        assert_eq!(save_name("oyun.pyw", false, true), "oyun.pyw");
        assert_eq!(save_name("oyun.py", true, true), "oyun.py");
        assert_eq!(save_name("hesap.kdv", true, false), "hesap.py");
        assert!(is_kdv(Path::new("A.KDV")) && !is_kdv(Path::new("a.py")));
        assert!(is_python(Path::new("a.PY")) && !is_python(Path::new("a.kdv")));
    }

    #[test]
    fn a_kdv_file_is_always_utf8_with_lf_and_no_bom() {
        let dir = std::env::temp_dir().join(format!("kodevi-ui-kdv-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let save_as = |name: &str, encoding, ending| {
            iced::futures::executor::block_on(save(
                dir.join(name),
                "ad = 'Çağrı'\nprint(ad)\n".to_string(),
                encoding,
                ending,
            ))
            .unwrap()
        };
        for encoding in [Encoding::Utf8Bom, Encoding::Windows1254, Encoding::Utf16Le] {
            let saved = save_as("program.kdv", encoding, LineEnding::CrLf);
            assert_eq!(saved.encoding, Encoding::Utf8);
            assert_eq!(saved.line_ending, LineEnding::Lf);
            assert!(!saved.switched_to_utf8);
            assert_eq!(
                std::fs::read(dir.join("program.kdv")).unwrap(),
                "ad = 'Çağrı'\nprint(ad)\n".as_bytes()
            );
        }
        // A .py file keeps what it had.
        let saved = save_as("program.py", Encoding::Utf8Bom, LineEnding::CrLf);
        assert_eq!(saved.encoding, Encoding::Utf8Bom);
        assert_eq!(saved.line_ending, LineEnding::CrLf);
        let bytes = std::fs::read(dir.join("program.py")).unwrap();
        assert!(bytes.starts_with(b"\xEF\xBB\xBF") && bytes.ends_with(b"\r\n"));
        // A .kdv file opens like any program.
        let loaded = iced::futures::executor::block_on(load(dir.join("program.kdv"))).unwrap();
        assert_eq!(loaded.decoded.text, "ad = 'Çağrı'\nprint(ad)\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_old_homework_package_gets_the_ordinary_note() {
        // Ödev paketi is gone (D-074): an old .kodevi-odev file (a ZIP) is
        // just a file that is not text, like any other.
        let dir = std::env::temp_dir().join(format!("kodevi-ui-odev-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("selam.kodevi-odev");
        let mut zip = b"PK\x03\x04\x14\x00\x00\x00\x00\x00".to_vec();
        zip.extend_from_slice(b"\x00\x00\x00\x00paket.toml\x00\x00bicim = 1\n");
        std::fs::write(&path, &zip).unwrap();
        let result = iced::futures::executor::block_on(load(path));
        assert!(matches!(result, Err(OpenError::NotText)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_keeps_or_switches_the_encoding() {
        let dir = std::env::temp_dir().join(format!("kodevi-ui-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ödev.py");
        let run = |text: &str, encoding| {
            iced::futures::executor::block_on(save(
                path.clone(),
                text.to_string(),
                encoding,
                LineEnding::CrLf,
            ))
            .unwrap()
        };
        let saved = run("ağaç\n", Encoding::Windows1254);
        assert_eq!(saved.encoding, Encoding::Windows1254);
        assert!(!saved.switched_to_utf8);
        assert_eq!(std::fs::read(&path).unwrap(), b"a\xF0a\xE7\r\n");
        let saved = run("😀\n", Encoding::Windows1254);
        assert_eq!(saved.encoding, Encoding::Utf8);
        assert!(saved.switched_to_utf8);
        let loaded = iced::futures::executor::block_on(load(path.clone())).unwrap();
        assert_eq!(loaded.decoded.text, "😀\n");
        assert_eq!(display_name(&path), "ödev.py");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
