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
            drop(iced_renderer::graphics::text::font_system().read());
            crate::acilis::mark("yazitipleri-hazir");
        });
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
