//! Why something with a file, a folder or the clipboard failed, in plain
//! Turkish. The operating system's own words (often English, with an
//! "os error" number) never reach the student (D-160).

use std::io::{Error, ErrorKind};

use kodevi_i18n::t;

/// The reason for an input/output error, in a few Turkish words.
pub(crate) fn io(error: &Error) -> String {
    // Windows: another program has the file open.
    if cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33)) {
        return t!("sebep.acik").to_string();
    }
    let words = match error.kind() {
        ErrorKind::NotFound => t!("sebep.bulunamadi"),
        ErrorKind::PermissionDenied => t!("sebep.izin"),
        ErrorKind::AlreadyExists => t!("sebep.var"),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => t!("sebep.yer"),
        ErrorKind::ReadOnlyFilesystem => t!("sebep.salt-okunur"),
        ErrorKind::ResourceBusy => t!("sebep.acik"),
        ErrorKind::InvalidFilename => t!("sebep.ad"),
        ErrorKind::InvalidData | ErrorKind::UnexpectedEof => t!("sebep.bozuk"),
        ErrorKind::OutOfMemory => t!("sebep.bellek"),
        ErrorKind::TimedOut => t!("sebep.zaman"),
        _ => match error.raw_os_error() {
            Some(code) => return t!("sebep.kodlu", kod = code),
            None => t!("sebep.bilinmeyen"),
        },
    };
    words.to_string()
}

/// The clipboard could not be used.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn clipboard() -> String {
    t!("sebep.pano").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reason_is_turkish_words() {
        let kinds = [
            ErrorKind::NotFound,
            ErrorKind::PermissionDenied,
            ErrorKind::AlreadyExists,
            ErrorKind::StorageFull,
            ErrorKind::ReadOnlyFilesystem,
            ErrorKind::InvalidData,
            ErrorKind::Other,
        ];
        for kind in kinds {
            let words = io(&Error::new(kind, "some English words"));
            assert!(
                !words.is_empty() && !words.contains("English"),
                "{kind:?}: {words}"
            );
            assert!(
                !words.contains("sebep."),
                "{kind:?}: a missing text key: {words}"
            );
        }
        let code = io(&Error::from_raw_os_error(1234));
        assert!(!code.contains("os error"), "{code}");
        assert!(!clipboard().contains("sebep."));
    }
}
