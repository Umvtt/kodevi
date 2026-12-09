//! WCAG 2.1 contrast check for every text and background pair.

use std::fmt;

use crate::{Color, Palette, ThemeKind, Tokens};

/// WCAG AA for normal-size text.
pub const MIN_TEXT_CONTRAST: f64 = 4.5;
/// WCAG AA for non-text parts that carry meaning (focus ring, icons).
pub const MIN_UI_CONTRAST: f64 = 3.0;

/// The contrast ratio between two colors, from 1 (same) to 21 (black on white).
pub fn contrast_ratio(a: Color, b: Color) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (light, dark) = if la > lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

fn relative_luminance(c: Color) -> f64 {
    let channel = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.040_45 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
}

/// A color pair that is too hard to read.
#[derive(Debug)]
pub struct ContrastProblem {
    pub theme: &'static str,
    pub foreground: &'static str,
    pub background: &'static str,
    pub ratio: f64,
    pub required: f64,
}

impl fmt::Display for ContrastProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} on {} is {:.2}:1, needs {:.1}:1",
            self.theme, self.foreground, self.background, self.ratio, self.required
        )
    }
}

/// Checks every pair of colors that the app draws on top of each other.
pub fn check_contrast(tokens: &Tokens) -> Vec<ContrastProblem> {
    let mut problems = Vec::new();
    for kind in ThemeKind::ALL {
        let p = tokens.palette(kind);
        let mut check = |fg_name, fg, bg_name, bg, required| {
            let ratio = contrast_ratio(fg, bg);
            if ratio < required {
                problems.push(ContrastProblem {
                    theme: kind.key(),
                    foreground: fg_name,
                    background: bg_name,
                    ratio,
                    required,
                });
            }
        };

        // Interface text can sit on any surface.
        for (bg_name, bg) in surfaces(p) {
            for (fg_name, fg) in [
                ("text", p.text),
                ("muted_text", p.muted_text),
                ("accent_text", p.accent_text),
                ("error", p.error),
                ("warning", p.warning),
                ("success", p.success),
                ("info", p.info),
            ] {
                check(fg_name, fg, bg_name, bg, MIN_TEXT_CONTRAST);
            }
            // The focus ring and strong borders must be visible on every surface.
            check(
                "accent (focus ring)",
                p.accent,
                bg_name,
                bg,
                MIN_UI_CONTRAST,
            );
        }

        // Labels on primary buttons.
        check(
            "on_accent",
            p.on_accent,
            "accent",
            p.accent,
            MIN_TEXT_CONTRAST,
        );

        // Code is drawn on the editor, on the current line and on selections.
        let s = &p.syntax;
        for (bg_name, bg) in [
            ("editor", p.editor),
            ("current_line", p.current_line),
            ("selection", p.selection),
        ] {
            for (fg_name, fg) in [
                ("text", p.text),
                ("syntax.keyword", s.keyword),
                ("syntax.string", s.string),
                ("syntax.number", s.number),
                ("syntax.function", s.function),
                ("syntax.builtin", s.builtin),
                ("syntax.comment", s.comment),
            ] {
                check(fg_name, fg, bg_name, bg, MIN_TEXT_CONTRAST);
            }
        }
    }
    problems
}

fn surfaces(p: &Palette) -> [(&'static str, Color); 5] {
    [
        ("background", p.background),
        ("panel", p.panel),
        ("editor", p.editor),
        ("raised", p.raised),
        ("hover", p.hover),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_ratios() {
        let black = Color { r: 0, g: 0, b: 0 };
        let white = Color {
            r: 255,
            g: 255,
            b: 255,
        };
        assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(white, white) - 1.0).abs() < 1e-9);
        // #767676 on white is the classic "just passes AA" gray (4.54:1).
        let gray = Color::from_hex("#767676").unwrap();
        assert!((contrast_ratio(gray, white) - 4.54).abs() < 0.01);
    }
}
