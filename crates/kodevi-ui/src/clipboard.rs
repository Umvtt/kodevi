//! Copying a flowchart picture to the clipboard, to paste into Word or
//! Google Docs (master prompt, section 9, "Export").
//!
//! Two forms go on the clipboard together: `CF_DIB` (a device-independent
//! bitmap, which every Windows program reads) and the registered "PNG"
//! format (which browsers and Docs prefer). Through `clipboard-win`, which
//! iced already uses on Windows, so no `unsafe` here.

use crate::snapshot::Picture;

/// The picture as a `CF_DIB`: a `BITMAPINFOHEADER` and 32-bit BGRA rows,
/// bottom row first.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn dib(picture: &Picture) -> Vec<u8> {
    const HEADER: u32 = 40;
    // The picture is drawn at 2× for 96 dpi screens: 192 dpi.
    const PIXELS_PER_METER: i32 = 7559;
    let (width, height) = (picture.width, picture.height);
    let size = width * height * 4;
    let mut out = Vec::with_capacity((HEADER + size) as usize);
    out.extend_from_slice(&HEADER.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&PIXELS_PER_METER.to_le_bytes());
    out.extend_from_slice(&PIXELS_PER_METER.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // colors used
    out.extend_from_slice(&0u32.to_le_bytes()); // important colors
    for row in picture.rgba.chunks_exact(width as usize * 4).rev() {
        for &[r, g, b, a] in row.as_chunks::<4>().0 {
            out.extend_from_slice(&[b, g, r, a]);
        }
    }
    out
}

/// Only one thread of Kodevi uses the clipboard at a time: Windows ties
/// an open clipboard to the process, so two threads could close it under
/// each other.
#[cfg(windows)]
pub(crate) static IN_USE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Puts the picture on the clipboard, replacing what was there.
#[cfg(windows)]
pub fn copy(picture: &Picture, png: &[u8]) -> Result<(), String> {
    let _one = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    copy_now(picture, png)
}

/// [`copy`], with [`IN_USE`] already held.
#[cfg(windows)]
fn copy_now(picture: &Picture, png: &[u8]) -> Result<(), String> {
    use clipboard_win::{Clipboard, empty, raw, register_format};
    const CF_DIB: u32 = 8;
    let dib = dib(picture);
    let once = || -> Result<(), String> {
        // Another program may hold the clipboard for a moment.
        let _open = Clipboard::new_attempts(10).map_err(|_| crate::reason::clipboard())?;
        empty().map_err(|_| crate::reason::clipboard())?;
        raw::set_without_clear(CF_DIB, &dib).map_err(|_| crate::reason::clipboard())?;
        if let Some(format) = register_format("PNG") {
            raw::set_without_clear(format.get(), png).map_err(|_| crate::reason::clipboard())?;
        }
        Ok(())
    };
    // A clipboard tool in another program can take the clipboard between
    // two steps; trying again a moment later almost always works.
    let mut result = once();
    for _ in 0..3 {
        if result.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        result = once();
    }
    result
}

/// Kodevi is for Windows; elsewhere (development, CI) there is no picture
/// clipboard.
#[cfg(not(windows))]
pub fn copy(_picture: &Picture, _png: &[u8]) -> Result<(), String> {
    Err(kodevi_i18n::t!("disa-aktar.pano-yok").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Picture {
        // 2 × 2: red, green on top; blue, white below.
        Picture {
            width: 2,
            height: 2,
            rgba: vec![
                255, 0, 0, 255, 0, 255, 0, 255, //
                0, 0, 255, 255, 255, 255, 255, 255,
            ],
        }
    }

    #[test]
    fn a_dib_is_a_header_and_bgra_rows_from_the_bottom() {
        let dib = dib(&picture());
        assert_eq!(dib.len(), 40 + 16);
        assert_eq!(&dib[0..4], &40u32.to_le_bytes());
        assert_eq!(&dib[4..8], &2i32.to_le_bytes());
        assert_eq!(&dib[8..12], &2i32.to_le_bytes());
        assert_eq!(&dib[14..16], &32u16.to_le_bytes());
        assert_eq!(&dib[20..24], &16u32.to_le_bytes());
        // Bottom row first: blue, white; then red, green, each as BGRA.
        assert_eq!(
            &dib[40..],
            &[
                255, 0, 0, 255, 255, 255, 255, 255, //
                0, 0, 255, 255, 0, 255, 0, 255
            ]
        );
    }

    /// On Windows the picture really goes on the clipboard and reads back.
    #[cfg(windows)]
    #[test]
    fn the_picture_reaches_the_clipboard() {
        let picture = picture();
        let png = picture.png(false).unwrap();
        // Held until the picture is read back, so no other test copies in
        // between.
        let _one = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
        copy_now(&picture, &png).unwrap();
        let _open = clipboard_win::Clipboard::new_attempts(10).unwrap();
        let mut back = Vec::new();
        clipboard_win::raw::get_vec(8, &mut back).unwrap();
        assert_eq!(back, dib(&picture));
        let format = clipboard_win::register_format("PNG").unwrap();
        let mut back = Vec::new();
        clipboard_win::raw::get_vec(format.get(), &mut back).unwrap();
        assert_eq!(back, png);
    }
}
