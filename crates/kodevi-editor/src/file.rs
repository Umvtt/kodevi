//! Loading and saving files safely.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::encoding::{self, DecodeError, Decoded};

/// Files larger than this open only after the student agrees: the editor
/// stays fast up to here on a weak PC.
pub const LARGE_FILE: u64 = 10 * 1024 * 1024;

/// Files larger than this never open: a text editor is the wrong tool for
/// them, and reading one could use up a school PC's memory.
pub const HUGE_FILE: u64 = 64 * 1024 * 1024;

/// What a file looked like on disk when it was read or written. A different
/// stamp later means another program changed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    pub len: u64,
    pub modified: Option<SystemTime>,
}

impl FileStamp {
    pub fn of(path: &Path) -> io::Result<Self> {
        let meta = fs::metadata(path)?;
        Ok(Self {
            len: meta.len(),
            modified: meta.modified().ok(),
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error(transparent)]
    Io(#[from] io::Error),
    /// Over [`LARGE_FILE`]: may open if the student agrees.
    #[error("file is {size} bytes")]
    TooLarge { size: u64 },
    /// Over [`HUGE_FILE`]: never opens.
    #[error("file is {size} bytes, over the limit")]
    Huge { size: u64 },
    #[error(transparent)]
    Decode(#[from] DecodeError),
}

/// Reads and decodes a file. Files over [`LARGE_FILE`] are refused unless
/// `allow_large` is set, files over [`HUGE_FILE`] always.
pub fn load(path: &Path, allow_large: bool) -> Result<(Decoded, FileStamp), LoadError> {
    let stamp = FileStamp::of(path)?;
    if stamp.len > HUGE_FILE {
        return Err(LoadError::Huge { size: stamp.len });
    }
    if stamp.len > LARGE_FILE && !allow_large {
        return Err(LoadError::TooLarge { size: stamp.len });
    }
    let bytes = fs::read(path)?;
    Ok((encoding::decode(&bytes)?, stamp))
}

/// Writes `bytes` so that a crash or power cut leaves either the old file or
/// the new one, never half of each: the bytes go to a temporary file next to
/// the target, are flushed to disk, and then replace the target.
pub fn save(path: &Path, bytes: &[u8]) -> io::Result<FileStamp> {
    let temp = temp_path(path);
    let result = (|| {
        let mut file = fs::File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result?;
    FileStamp::of(path)
}

fn temp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!(".{name}.kodevi-kayit"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding::{Encoding, LineEnding};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kodevi-editor-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn save_and_load_with_turkish_path() {
        let dir = temp_dir("kayit");
        let path = dir.join("ödev çalışması.py");
        let bytes = encoding::encode("yaş = 15\n", Encoding::Utf8, LineEnding::CrLf).unwrap();
        let stamp = save(&path, &bytes).unwrap();
        assert_eq!(stamp.len, 11);
        let (decoded, loaded) = load(&path, false).unwrap();
        assert_eq!(decoded.text, "yaş = 15\n");
        assert_eq!(decoded.line_ending, Some(LineEnding::CrLf));
        assert_eq!(loaded, stamp);
        // Saving again replaces the file and leaves no temporary file.
        save(&path, b"x").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"x");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn failed_save_leaves_no_temp_file() {
        let dir = temp_dir("hata");
        let path = dir.join("yok").join("a.py");
        assert!(save(&path, b"x").is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn large_and_binary_files() {
        let dir = temp_dir("buyuk");
        let path = dir.join("resim.png");
        fs::write(&path, b"\x89PNG\r\n\x1a\n\0\0").unwrap();
        assert!(matches!(
            load(&path, false),
            Err(LoadError::Decode(DecodeError::Binary))
        ));
        let big = dir.join("buyuk.txt");
        let file = fs::File::create(&big).unwrap();
        file.set_len(LARGE_FILE + 1).unwrap();
        assert!(matches!(load(&big, false), Err(LoadError::TooLarge { .. })));
        // With permission the size passes; this sparse file is all NUL
        // bytes, so decoding is what refuses it.
        assert!(matches!(
            load(&big, true),
            Err(LoadError::Decode(DecodeError::Binary))
        ));
        let huge = dir.join("dev.txt");
        let file = fs::File::create(&huge).unwrap();
        file.set_len(HUGE_FILE + 1).unwrap();
        assert!(matches!(load(&huge, true), Err(LoadError::Huge { .. })));
        fs::remove_dir_all(&dir).unwrap();
    }
}
