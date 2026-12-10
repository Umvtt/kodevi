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
    TooLarge {
        megabytes: u64,
    },
    NotText,
    /// The system's message (shown under a Turkish sentence).
    Io(String),
}

pub async fn load(path: PathBuf) -> Result<Loaded, OpenError> {
    match file::load(&path, false) {
        Ok((decoded, stamp)) => Ok(Loaded {
            path,
            decoded,
            stamp,
        }),
        Err(LoadError::TooLarge { size }) => Err(OpenError::TooLarge {
            megabytes: size.div_ceil(1024 * 1024),
        }),
        Err(LoadError::Decode(_)) => Err(OpenError::NotText),
        Err(LoadError::Io(e)) => Err(OpenError::Io(e.to_string())),
    }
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
}

pub async fn save(
    path: PathBuf,
    text: String,
    encoding: Encoding,
    line_ending: LineEnding,
) -> Result<Saved, String> {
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

/// Asks where to save, suggesting `name` (a `.py` name).
pub async fn pick_save_path(name: String, folder: Option<PathBuf>) -> Option<PathBuf> {
    dialogs::pick_save_path(name, folder).await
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
            .add_filter(t!("dosya.python-dosyalari"), &["py", "pyw"])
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

    pub async fn pick_save_path(name: String, folder: Option<PathBuf>) -> Option<PathBuf> {
        dialog(folder)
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

    pub async fn pick_save_path(_name: String, _folder: Option<PathBuf>) -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
