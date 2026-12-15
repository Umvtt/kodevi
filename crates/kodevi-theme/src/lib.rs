//! Kodevi's design tokens: colors, sizes, radii and durations.
//!
//! The values live in `assets/theme.toml`; this crate parses them once and
//! checks them. It has no UI code, so the contrast check runs in plain
//! `cargo test` on any system.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

mod contrast;

pub use contrast::{
    CRASH_FILL_ALPHA, ContrastProblem, SHAPE_FILL_ALPHA, STEP_FILL_ALPHA, check_contrast,
    contrast_ratio, mix,
};

/// The three built-in themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeKind {
    /// Dark theme, the default when Windows uses dark mode.
    Gece,
    /// Light theme.
    Gunduz,
    /// Pure black background with strong borders, for projectors and low vision.
    YuksekKontrast,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 3] = [
        ThemeKind::Gece,
        ThemeKind::Gunduz,
        ThemeKind::YuksekKontrast,
    ];

    /// The key used in `theme.toml` and in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            ThemeKind::Gece => "gece",
            ThemeKind::Gunduz => "gunduz",
            ThemeKind::YuksekKontrast => "yuksek-kontrast",
        }
    }

    /// Whether the theme has a dark background (used for the window frame).
    pub fn is_dark(self) -> bool {
        !matches!(self, ThemeKind::Gunduz)
    }
}

/// An sRGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    /// Parses `#RRGGBB`.
    pub fn from_hex(text: &str) -> Result<Self, String> {
        let hex = text
            .strip_prefix('#')
            .filter(|h| h.len() == 6 && h.is_ascii())
            .ok_or_else(|| format!("`{text}` is not a #RRGGBB color"))?;
        let channel = |i: usize| {
            u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|_| format!("`{text}` is not a #RRGGBB color"))
        };
        Ok(Self {
            r: channel(0)?,
            g: channel(2)?,
            b: channel(4)?,
        })
    }

    /// The color as floats between 0 and 1, as most renderers want it.
    pub fn to_f32(self) -> [f32; 3] {
        [self.r, self.g, self.b].map(|c| f32::from(c) / 255.0)
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Color::from_hex(&text).map_err(serde::de::Error::custom)
    }
}

/// Colors of one theme.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub background: Color,
    pub panel: Color,
    pub editor: Color,
    pub raised: Color,
    pub hover: Color,
    pub border: Color,
    pub strong_border: Color,
    pub selection: Color,
    pub current_line: Color,
    pub text: Color,
    pub muted_text: Color,
    /// Fill of primary buttons, active markers and the focus ring.
    pub accent: Color,
    /// The accent color when it is used for text (links, active labels).
    pub accent_text: Color,
    /// Text drawn on an `accent` fill.
    pub on_accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
    pub syntax: SyntaxColors,
}

/// Colors for Python code.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntaxColors {
    pub keyword: Color,
    pub string: Color,
    pub number: Color,
    pub function: Color,
    pub builtin: Color,
    pub comment: Color,
}

/// Sizes in logical pixels (at 100 % scale).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metrics {
    pub spacing: f32,
    pub radius_small: f32,
    pub radius_panel: f32,
    pub border: f32,
    pub focus_ring: f32,
    pub row_height: f32,
    pub title_bar_height: f32,
    pub activity_bar_width: f32,
    pub status_bar_height: f32,
    pub ui_font_size: f32,
    pub ui_line_height: f32,
    pub title_font_size: f32,
    pub code_font_size: f32,
    pub code_font_min: f32,
    pub code_font_max: f32,
    pub code_line_height: f32,
    pub icon_small: f32,
    pub icon_large: f32,
    pub logo_size: f32,
    pub content_max_width: f32,
}

impl Metrics {
    /// A multiple of the 4 px grid: `space(2)` is 8 px.
    pub fn space(&self, steps: u16) -> f32 {
        self.spacing * f32::from(steps)
    }
}

/// Animation timings in milliseconds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    pub hover_ms: u32,
    pub panel_ms: u32,
    pub toast_ms: u32,
    pub toast_max: u32,
}

/// Everything in `theme.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tokens {
    pub metrics: Metrics,
    pub motion: Motion,
    themes: BTreeMap<String, Palette>,
}

impl Tokens {
    /// Parses a token file and checks that every theme exists.
    pub fn parse(source: &str) -> Result<Self, String> {
        let tokens: Tokens = toml::from_str(source).map_err(|e| e.to_string())?;
        for kind in ThemeKind::ALL {
            if !tokens.themes.contains_key(kind.key()) {
                return Err(format!("theme `{}` is missing", kind.key()));
            }
        }
        if tokens.themes.len() != ThemeKind::ALL.len() {
            return Err("theme.toml has a theme that the app does not know".to_string());
        }
        Ok(tokens)
    }

    /// The palette of a theme.
    pub fn palette(&self, kind: ThemeKind) -> &Palette {
        &self.themes[kind.key()]
    }
}

static TOKENS: LazyLock<Tokens> = LazyLock::new(|| {
    Tokens::parse(include_str!("../../../assets/theme.toml"))
        .expect("assets/theme.toml is checked by the tests and must parse")
});

/// The built-in design tokens.
pub fn tokens() -> &'static Tokens {
    &TOKENS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_tokens_parse() {
        let t = tokens();
        assert_eq!(
            t.palette(ThemeKind::Gece).background,
            Color::from_hex("#121417").unwrap()
        );
        assert_eq!(t.metrics.space(2), 8.0);
    }

    #[test]
    fn sizes_follow_the_grid() {
        let m = &tokens().metrics;
        for (name, value) in [
            ("spacing", m.spacing),
            ("radius_small", m.radius_small),
            ("radius_panel", m.radius_panel),
            ("row_height", m.row_height),
            ("title_bar_height", m.title_bar_height),
            ("activity_bar_width", m.activity_bar_width),
            ("status_bar_height", m.status_bar_height),
        ] {
            assert_eq!(value % 4.0, 0.0, "{name} = {value} is not on the 4 px grid");
        }
        assert!(m.row_height >= 28.0, "rows must be at least 28 px high");
        assert!(m.ui_font_size >= 12.0, "no text under 12 px");
        assert!(m.code_font_min >= 10.0 && m.code_font_max <= 32.0);
    }

    #[test]
    fn parses_hex_colors() {
        assert_eq!(
            Color::from_hex("#E0674A").unwrap(),
            Color {
                r: 0xE0,
                g: 0x67,
                b: 0x4A
            }
        );
        assert!(Color::from_hex("E0674A").is_err());
        assert!(Color::from_hex("#E0674").is_err());
        assert!(Color::from_hex("#GG674A").is_err());
    }

    #[test]
    fn every_theme_has_enough_contrast() {
        let problems = check_contrast(tokens());
        assert!(
            problems.is_empty(),
            "colors below WCAG AA contrast:\n{}",
            problems
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}
