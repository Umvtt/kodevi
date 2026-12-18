//! The bundled fonts. Both contain every Turkish letter (checked when they
//! were added, see docs/DECISIONS.md).

use iced::Font;
use iced::font::Weight;

/// Interface font files: IBM Plex Sans Regular, Medium and SemiBold.
pub const UI_FILES: [&[u8]; 3] = [
    include_bytes!("../../../assets/fonts/IBMPlexSans-Regular.ttf"),
    include_bytes!("../../../assets/fonts/IBMPlexSans-Medium.ttf"),
    include_bytes!("../../../assets/fonts/IBMPlexSans-SemiBold.ttf"),
];

/// Code font files: JetBrains Mono (no ligatures) Regular and Bold.
pub const CODE_FILES: [&[u8]; 2] = [
    include_bytes!("../../../assets/fonts/JetBrainsMonoNL-Regular.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMonoNL-Bold.ttf"),
];

pub const UI: Font = Font::with_name("IBM Plex Sans");
pub const UI_MEDIUM: Font = Font {
    weight: Weight::Medium,
    ..UI
};
pub const UI_SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..UI
};
pub const CODE: Font = Font::with_name("JetBrains Mono NL");
pub const CODE_BOLD: Font = Font {
    weight: Weight::Bold,
    ..CODE
};

/// Every bundled font file.
pub fn all_files() -> impl Iterator<Item = &'static [u8]> {
    UI_FILES.into_iter().chain(CODE_FILES)
}

/// Starts the window library's font list on a background thread, so the
/// computer's own fonts are read while the window and the graphics card are
/// set up. The window would read them anyway, later and in the way of the
/// first picture; if it gets there first, it simply waits for this thread
/// (D-090).
pub fn warm_up_in_background() {
    let _ = std::thread::Builder::new()
        .name("kodevi-yazitipleri".into())
        .spawn(|| {
            crate::acilis::mark("yazitipleri-basladi");
            // Off for one installer-job run, to time a cold start without it.
            if cfg!(windows) && false {
                prefetch::system_fonts();
                crate::acilis::mark("yazitipleri-onceden-okundu");
            }
            drop(iced_renderer::graphics::text::font_system().read());
            crate::acilis::mark("yazitipleri-hazir");
        });
}

/// Reading the computer's fonts ahead, several files at a time (round 42,
/// D-097).
///
/// After Windows starts, the font list reads every font file one after
/// another, and each small read waits for the disk; on the GitHub runner
/// that took 2.5–4.6 s before the first picture. This reads the same small
/// parts of each file (the table list and the `name`, `OS/2` and `post`
/// tables that the font list looks at) on several threads first, so the
/// font list then finds them in Windows' memory. Only reading: a file that
/// cannot be read or looks wrong is skipped, and the font list decides as
/// before.
mod prefetch {
    use std::fs::File;
    use std::io::{self, Read, Seek, SeekFrom};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const THREADS: usize = 8;
    /// The tables the font list reads from each font.
    const TABLES: [&[u8; 4]; 3] = [b"name", b"OS/2", b"post"];
    /// Limits, so a damaged file cannot make this read much.
    const MAX_FACES: u32 = 64;
    const MAX_TABLES: u16 = 128;
    const MAX_TABLE: u32 = 1 << 20;

    /// The folders fontdb looks in on Windows, in its order.
    fn folders() -> Vec<PathBuf> {
        let mut folders = vec![
            std::env::var_os("SYSTEMROOT")
                .map(|root| PathBuf::from(root).join("Fonts"))
                .unwrap_or_else(|| PathBuf::from("C:\\Windows\\Fonts\\")),
        ];
        if let Some(home) = std::env::var_os("USERPROFILE") {
            let home = PathBuf::from(home);
            folders.push(home.join("AppData\\Local\\Microsoft\\Windows\\Fonts"));
            folders.push(home.join("AppData\\Roaming\\Microsoft\\Windows\\Fonts"));
        }
        folders
    }

    pub(super) fn is_font(path: &Path) -> bool {
        path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            ["ttf", "ttc", "otf", "otc"].contains(&e.to_ascii_lowercase().as_str())
        })
    }

    fn files_in(folder: &Path, found: &mut Vec<PathBuf>, depth: u8) {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(kind) if kind.is_file() && is_font(&path) => found.push(path),
                Ok(kind) if kind.is_dir() && depth < 4 => files_in(&path, found, depth + 1),
                _ => {}
            }
        }
    }

    pub fn system_fonts() {
        let mut files = Vec::new();
        for folder in folders() {
            files_in(&folder, &mut files, 0);
        }
        read_ahead(&files);
    }

    pub(super) fn read_ahead(files: &[PathBuf]) {
        let next = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| {
                    while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let _ = read_parts(path);
                    }
                });
            }
        });
    }

    fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
        Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
    }

    fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
        Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
    }

    fn read_at(file: &mut File, offset: u64, length: usize) -> io::Result<Vec<u8>> {
        file.seek(SeekFrom::Start(offset))?;
        let mut bytes = Vec::with_capacity(length);
        file.by_ref().take(length as u64).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    /// Where each face starts: one face at 0, or a collection's list.
    pub(super) fn face_offsets(start: &[u8], list: impl FnOnce(u32) -> Vec<u8>) -> Vec<u64> {
        if start.get(..4) != Some(b"ttcf") {
            return vec![0];
        }
        let count = be_u32(start, 8).unwrap_or(0).min(MAX_FACES);
        let bytes = list(count);
        (0..count as usize)
            .filter_map(|i| be_u32(&bytes, i * 4).map(u64::from))
            .collect()
    }

    /// The (offset, length) of the wanted tables in a face's table list,
    /// which starts with the 12-byte header.
    pub(super) fn wanted_tables(directory: &[u8]) -> Vec<(u64, u32)> {
        let count = be_u16(directory, 4).unwrap_or(0).min(MAX_TABLES);
        (0..count as usize)
            .filter_map(|i| {
                let record = directory.get(12 + i * 16..12 + i * 16 + 16)?;
                let wanted = TABLES.iter().any(|tag| &record[..4] == *tag);
                wanted.then(|| {
                    let offset = be_u32(record, 8)?;
                    let length = be_u32(record, 12)?.min(MAX_TABLE);
                    Some((u64::from(offset), length))
                })?
            })
            .collect()
    }

    fn read_parts(path: &Path) -> io::Result<()> {
        let mut file = File::open(path)?;
        let start = read_at(&mut file, 0, 12)?;
        let faces = face_offsets(&start, |count| {
            read_at(&mut file, 12, count as usize * 4).unwrap_or_default()
        });
        for face in faces {
            let header = read_at(&mut file, face, 12)?;
            let count = be_u16(&header, 4).unwrap_or(0).min(MAX_TABLES);
            let directory = read_at(&mut file, face, 12 + usize::from(count) * 16)?;
            for (offset, length) in wanted_tables(&directory) {
                read_at(&mut file, offset, length as usize)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod prefetch_tests {
    use super::prefetch::*;

    #[test]
    fn the_wanted_tables_of_a_bundled_font_are_found() {
        let font = super::UI_FILES[0];
        assert_eq!(face_offsets(&font[..12], |_| unreachable!()), vec![0]);
        let tables = wanted_tables(font);
        assert_eq!(tables.len(), 3);
        for (offset, length) in tables {
            assert!(offset as usize + length as usize <= font.len());
            assert!(length > 0);
        }
    }

    #[test]
    fn a_collection_lists_each_face() {
        let mut start = b"ttcf".to_vec();
        start.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 2]);
        let offsets = face_offsets(&start, |count| {
            assert_eq!(count, 2);
            vec![0, 0, 0, 20, 0, 0, 1, 0]
        });
        assert_eq!(offsets, vec![20, 256]);
    }

    #[test]
    fn damaged_or_short_files_ask_for_nothing_odd() {
        assert!(wanted_tables(&[]).is_empty());
        assert!(wanted_tables(&[0, 1, 0, 0, 0, 200, 0, 0, 0, 0, 0, 0]).is_empty());
        let mut start = b"ttcf".to_vec();
        start.extend_from_slice(&[0, 1, 0, 0, 0xff, 0xff, 0xff, 0xff]);
        let offsets = face_offsets(&start, |count| {
            assert!(count <= 64);
            Vec::new()
        });
        assert!(offsets.is_empty());
    }

    #[test]
    fn only_font_files_are_read_ahead() {
        assert!(is_font(std::path::Path::new("arial.TTF")));
        assert!(is_font(std::path::Path::new("msgothic.ttc")));
        assert!(!is_font(std::path::Path::new("vgaoem.fon")));
        assert!(!is_font(std::path::Path::new("desktop.ini")));
    }

    #[test]
    fn reading_ahead_the_bundled_fonts_does_not_fail() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let files: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| is_font(p))
            .collect();
        assert_eq!(files.len(), 5);
        read_ahead(&files);
    }
}

#[cfg(test)]
mod warm_up_tests {
    #[test]
    fn warming_up_fills_the_font_list() {
        super::warm_up_in_background();
        let mut system = iced_renderer::graphics::text::font_system()
            .write()
            .expect("the font system lock is never poisoned");
        assert!(!system.raw().db().is_empty());
    }
}
