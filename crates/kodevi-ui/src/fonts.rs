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
