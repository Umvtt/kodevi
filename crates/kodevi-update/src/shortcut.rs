//! The "Kodevi'yi kaldır" entry in the Start menu.
//!
//! Velopack makes the Kodevi shortcut itself, but has no way to add a
//! second one, so Kodevi writes this one in its install and update hooks
//! and removes it in its uninstall hook. The `.lnk` file is written by hand
//! ([MS-SHLLINK]): a header, the target's path and the arguments. That
//! needs no COM calls (no `unsafe` code) and no extra dependency.
//!
//! [MS-SHLLINK]: https://learn.microsoft.com/openspecs/windows_protocols/ms-shllink/

use std::path::{Path, PathBuf};

/// The file name of the entry, as the student sees it in the Start menu.
pub const FILE_NAME: &str = "Kodevi'yi kaldır.lnk";

/// The argument the entry starts Kodevi with.
pub const ARGUMENT: &str = "--kaldir";

/// What to point a shortcut at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// A full path, for example `C:\Users\Ayşe\AppData\Local\Kodevi\current\kodevi.exe`.
    pub target: String,
    pub arguments: String,
    pub working_dir: String,
    /// Shown as the tooltip.
    pub description: String,
}

const HAS_LINK_INFO: u32 = 0x02;
const HAS_NAME: u32 = 0x04;
const HAS_WORKING_DIR: u32 = 0x10;
const HAS_ARGUMENTS: u32 = 0x20;
const HAS_ICON_LOCATION: u32 = 0x40;
const IS_UNICODE: u32 = 0x80;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const SW_SHOWNORMAL: u32 = 1;
const DRIVE_FIXED: u32 = 3;
/// The class id every shell link starts with.
const LINK_CLSID: [u8; 16] = [
    0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];

impl Link {
    /// The bytes of a `.lnk` file. The target is stored as a local path in
    /// both an ANSI and a UTF-16 copy; Windows uses the UTF-16 one, so
    /// Turkish letters in a user name work. Characters the ANSI copy
    /// cannot hold become `?` there.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        // ShellLinkHeader, 76 bytes.
        put_u32(&mut out, 0x4C);
        out.extend_from_slice(&LINK_CLSID);
        put_u32(
            &mut out,
            HAS_LINK_INFO
                | HAS_NAME
                | HAS_WORKING_DIR
                | HAS_ARGUMENTS
                | HAS_ICON_LOCATION
                | IS_UNICODE,
        );
        put_u32(&mut out, FILE_ATTRIBUTE_NORMAL);
        out.extend_from_slice(&[0; 24]); // creation, access and write times
        put_u32(&mut out, 0); // file size
        put_u32(&mut out, 0); // icon index
        put_u32(&mut out, SW_SHOWNORMAL);
        out.extend_from_slice(&[0; 2]); // hot key
        out.extend_from_slice(&[0; 10]); // reserved
        debug_assert_eq!(out.len(), 0x4C);

        out.extend_from_slice(&link_info(&self.target));

        // StringData: counted UTF-16 strings, in the order of their flags.
        for value in [
            &self.description,
            &self.working_dir,
            &self.arguments,
            &self.target,
        ] {
            let units: Vec<u16> = value.encode_utf16().collect();
            put_u16(&mut out, u16::try_from(units.len()).unwrap_or(u16::MAX));
            for unit in units.iter().take(usize::from(u16::MAX)) {
                put_u16(&mut out, *unit);
            }
        }
        // TerminalBlock: no extra data blocks.
        put_u32(&mut out, 0);
        out
    }
}

/// LinkInfo with a VolumeID (a fixed drive) and the local base path.
fn link_info(target: &str) -> Vec<u8> {
    const HEADER: u32 = 0x24;
    let mut volume = Vec::new();
    put_u32(&mut volume, 17); // VolumeIDSize
    put_u32(&mut volume, DRIVE_FIXED);
    put_u32(&mut volume, 0); // serial number
    put_u32(&mut volume, 0x10); // the label follows
    volume.push(0); // empty label

    let ansi: Vec<u8> = target
        .chars()
        .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
        .chain([0])
        .collect();
    let mut unicode = Vec::new();
    for unit in target.encode_utf16().chain([0]) {
        put_u16(&mut unicode, unit);
    }

    let volume_at = HEADER;
    let path_at = volume_at + len(&volume);
    let suffix_at = path_at + len(&ansi);
    let unicode_at = suffix_at + 1;
    let unicode_suffix_at = unicode_at + len(&unicode);
    let size = unicode_suffix_at + 2;

    let mut out = Vec::new();
    put_u32(&mut out, size);
    put_u32(&mut out, HEADER);
    put_u32(&mut out, 0x01); // VolumeIDAndLocalBasePath
    put_u32(&mut out, volume_at);
    put_u32(&mut out, path_at);
    put_u32(&mut out, 0); // no network path
    put_u32(&mut out, suffix_at);
    put_u32(&mut out, unicode_at);
    put_u32(&mut out, unicode_suffix_at);
    out.extend_from_slice(&volume);
    out.extend_from_slice(&ansi);
    out.push(0); // empty common path suffix
    out.extend_from_slice(&unicode);
    out.extend_from_slice(&[0, 0]); // empty common path suffix, UTF-16
    debug_assert_eq!(len(&out), size);
    out
}

fn len(bytes: &[u8]) -> u32 {
    u32::try_from(bytes.len()).unwrap_or(u32::MAX)
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// The user's Start menu programs folder, where Velopack also puts the
/// Kodevi shortcut.
fn start_menu() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"))
}

/// Where the entry goes.
pub fn path() -> Option<PathBuf> {
    start_menu().map(|folder| folder.join(FILE_NAME))
}

/// The entry for the Kodevi installed in `root` (the folder that holds
/// `Update.exe` and `current`). The `current` folder keeps its name across
/// updates, so the entry never needs to change.
pub fn link_for(root: &Path) -> Link {
    let current = root.join("current");
    let target = current.join("kodevi.exe");
    Link {
        target: target.to_string_lossy().into_owned(),
        arguments: ARGUMENT.to_string(),
        working_dir: current.to_string_lossy().into_owned(),
        description: "Kodevi'yi bu bilgisayardan kaldırır.".to_string(),
    }
}

/// Writes the entry. Called by the install and update hooks; a failure
/// only means there is no entry (Kodevi is still removable from Windows'
/// app list), so it is ignored.
pub fn add(root: &Path) {
    if root.join(".portable").exists() {
        return;
    }
    if let Some(path) = path() {
        let _ = std::fs::write(path, link_for(root).to_bytes());
    }
}

/// Removes the entry. Called by the uninstall hook.
pub fn remove() {
    if let Some(path) = path() {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    fn utf16(bytes: &[u8]) -> String {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16(&units).unwrap()
    }

    #[test]
    fn a_link_has_the_header_paths_and_arguments() {
        let link = link_for(Path::new(r"C:\Users\Ayşe\AppData\Local\Kodevi"));
        assert!(link.target.contains("Ayşe") && link.target.ends_with("kodevi.exe"));
        let bytes = link.to_bytes();

        assert_eq!(u32_at(&bytes, 0), 0x4C);
        assert_eq!(&bytes[4..20], &LINK_CLSID);
        assert_eq!(u32_at(&bytes, 20), 0xF6);

        // LinkInfo follows the header and points at its parts.
        let info = &bytes[0x4C..];
        let size = u32_at(info, 0) as usize;
        assert_eq!(u32_at(info, 4), 0x24);
        let volume = u32_at(info, 12) as usize;
        assert_eq!(u32_at(info, volume + 4), DRIVE_FIXED);
        let ansi_at = u32_at(info, 16) as usize;
        let ansi_end = ansi_at + info[ansi_at..].iter().position(|b| *b == 0).unwrap();
        assert_eq!(
            std::str::from_utf8(&info[ansi_at..ansi_end]).unwrap(),
            link.target.replace('ş', "?")
        );
        let unicode_at = u32_at(info, 28) as usize;
        let unicode_suffix_at = u32_at(info, 32) as usize;
        assert_eq!(
            utf16(&info[unicode_at..unicode_suffix_at - 2]),
            link.target,
            "the UTF-16 path keeps the Turkish letter"
        );
        assert_eq!(unicode_suffix_at + 2, size);

        // Then the counted strings, and the terminal block.
        let mut at = 0x4C + size;
        let mut strings = Vec::new();
        for _ in 0..4 {
            let count = usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
            strings.push(utf16(&bytes[at + 2..at + 2 + count * 2]));
            at += 2 + count * 2;
        }
        assert_eq!(
            strings,
            [
                link.description.clone(),
                link.working_dir.clone(),
                "--kaldir".to_string(),
                link.target.clone()
            ]
        );
        assert_eq!(&bytes[at..], &[0, 0, 0, 0]);
    }
}
