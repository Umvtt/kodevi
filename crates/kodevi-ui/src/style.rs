//! Turns the design tokens into iced styles.
//!
//! Widgets take their colors and sizes from here and from the palette, never
//! from raw values.

use iced::widget::{button as iced_button, checkbox as iced_checkbox, container, text, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};
use kodevi_theme::{Metrics, Palette, ThemeKind, tokens};

/// Converts a token color to an iced color.
pub fn color(c: kodevi_theme::Color) -> Color {
    Color::from_rgb8(c.r, c.g, c.b)
}

/// The palette of a theme.
pub fn palette(kind: ThemeKind) -> &'static Palette {
    tokens().palette(kind)
}

/// Sizes from the design tokens.
pub fn metrics() -> &'static Metrics {
    &tokens().metrics
}

/// The iced theme for one of Kodevi's themes. iced uses it for its built-in
/// widgets and to tell Windows whether the title bar should be dark or light.
pub fn iced_theme(kind: ThemeKind) -> Theme {
    let p = palette(kind);
    Theme::custom(
        crate::theme_name(kind),
        iced::theme::Palette {
            background: color(p.background),
            text: color(p.text),
            primary: color(p.accent),
            success: color(p.success),
            warning: color(p.warning),
            danger: color(p.error),
        },
    )
}

/// A plain surface: a background, an optional hairline border and a radius.
pub fn surface(
    background: Color,
    border: Option<Color>,
    radius: f32,
) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: border.unwrap_or(Color::TRANSPARENT),
            width: if border.is_some() {
                metrics().border
            } else {
                0.0
            },
            radius: radius.into(),
        },
        ..container::Style::default()
    }
}

/// A floating layer (tooltip, popup): raised surface with a small soft shadow.
pub fn floating(kind: ThemeKind) -> impl Fn(&Theme) -> container::Style {
    let p = palette(kind);
    move |_| container::Style {
        background: Some(Background::Color(color(p.raised))),
        text_color: Some(color(p.text)),
        border: Border {
            color: color(p.strong_border),
            width: metrics().border,
            radius: metrics().radius_small.into(),
        },
        shadow: Shadow {
            color: Color {
                a: 0.28,
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 2.0),
            blur_radius: 10.0,
        },
        ..container::Style::default()
    }
}

/// A tick box whose edge is easy to see in every theme, ticked or not.
pub fn checkbox(kind: ThemeKind) -> impl Fn(&Theme, iced_checkbox::Status) -> iced_checkbox::Style {
    move |_, status| {
        let p = palette(kind);
        let m = metrics();
        let (checked, hovered, disabled) = match status {
            iced_checkbox::Status::Active { is_checked } => (is_checked, false, false),
            iced_checkbox::Status::Hovered { is_checked } => (is_checked, true, false),
            iced_checkbox::Status::Disabled { is_checked } => (is_checked, false, true),
        };
        let edge = if checked || hovered {
            p.accent
        } else {
            // The quiet text color: a plain border color is too faint here.
            p.muted_text
        };
        iced_checkbox::Style {
            background: Background::Color(if checked {
                color(p.accent)
            } else {
                color(p.editor)
            }),
            icon_color: color(p.on_accent),
            border: Border {
                color: color(edge),
                width: (m.border * 1.5).max(1.5),
                radius: m.radius_small.min(4.0).into(),
            },
            text_color: Some(color(if disabled { p.muted_text } else { p.text })),
        }
    }
}

/// Text in one color.
pub fn text_color(c: Color) -> impl Fn(&Theme) -> text::Style {
    move |_| text::Style { color: Some(c) }
}

/// The three button kinds from the design system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// Filled with the accent color: the main action of a screen.
    Primary,
    /// Outlined.
    Secondary,
    /// No border or fill until hovered: toolbar and status bar items.
    Ghost,
}

/// Button style for a kind, with hover, press and disabled states.
pub fn button(
    kind: ThemeKind,
    which: ButtonKind,
) -> impl Fn(&Theme, iced_button::Status) -> iced_button::Style {
    let p = palette(kind);
    move |_, status| {
        let m = metrics();
        let (mut background, mut text_color, border_color) = match which {
            ButtonKind::Primary => (Some(color(p.accent)), color(p.on_accent), color(p.accent)),
            ButtonKind::Secondary => (None, color(p.text), color(p.strong_border)),
            ButtonKind::Ghost => (None, color(p.muted_text), Color::TRANSPARENT),
        };
        match status {
            iced_button::Status::Active => {}
            iced_button::Status::Hovered | iced_button::Status::Pressed => {
                if which == ButtonKind::Primary {
                    let shift = if kind.is_dark() { 0.08 } else { -0.08 };
                    background = Some(mix(color(p.accent), shift));
                } else {
                    background = Some(color(p.hover));
                    text_color = color(p.text);
                }
            }
            iced_button::Status::Disabled => {
                text_color = Color {
                    a: 0.5,
                    ..text_color
                }
            }
        }
        iced_button::Style {
            background: background.map(Background::Color),
            text_color,
            border: Border {
                color: border_color,
                width: m.border,
                radius: m.radius_small.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// A list row or tree row: flat, with a hover fill, and a stronger fill when selected.
pub fn row_button(
    kind: ThemeKind,
    selected: bool,
) -> impl Fn(&Theme, iced_button::Status) -> iced_button::Style {
    let p = palette(kind);
    move |_, status| {
        let background = match (selected, status) {
            (true, _) => Some(color(p.selection)),
            (false, iced_button::Status::Hovered | iced_button::Status::Pressed) => {
                Some(color(p.hover))
            }
            _ => None,
        };
        iced_button::Style {
            background: background.map(Background::Color),
            text_color: color(p.text),
            border: Border {
                radius: metrics().radius_small.into(),
                ..Border::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// An item of the labelled rail: a soft accent fill when its panel is open.
pub fn rail_button(
    kind: ThemeKind,
    active: bool,
) -> impl Fn(&Theme, iced_button::Status) -> iced_button::Style {
    let p = palette(kind);
    move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        let background = if active {
            Some(Color {
                a: if kind.is_dark() { 0.22 } else { 0.14 },
                ..color(p.accent)
            })
        } else if hovered {
            Some(color(p.hover))
        } else {
            None
        };
        iced_button::Style {
            background: background.map(Background::Color),
            text_color: color(p.text),
            border: Border {
                radius: metrics().radius_panel.into(),
                ..Border::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// An open file in the top row: a rounded pill, raised when in front.
pub fn tab_pill(
    kind: ThemeKind,
    active: bool,
) -> impl Fn(&Theme, iced_button::Status) -> iced_button::Style {
    let p = palette(kind);
    move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        let (background, border) = if active {
            (Some(color(p.editor)), color(p.border))
        } else if hovered {
            (Some(color(p.hover)), Color::TRANSPARENT)
        } else {
            (None, Color::TRANSPARENT)
        };
        iced_button::Style {
            background: background.map(Background::Color),
            text_color: color(p.text),
            border: Border {
                color: border,
                width: metrics().border,
                radius: metrics().radius_panel.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// A card that can be clicked (welcome screen actions, theme previews).
pub fn card_button(
    kind: ThemeKind,
    selected: bool,
) -> impl Fn(&Theme, iced_button::Status) -> iced_button::Style {
    let p = palette(kind);
    move |_, status| {
        let hovered = matches!(
            status,
            iced_button::Status::Hovered | iced_button::Status::Pressed
        );
        let border_color = if selected {
            color(p.accent)
        } else if hovered {
            color(p.strong_border)
        } else {
            color(p.border)
        };
        iced_button::Style {
            background: Some(Background::Color(if hovered {
                color(p.hover)
            } else {
                color(p.panel)
            })),
            text_color: color(p.text),
            border: Border {
                color: border_color,
                width: if selected {
                    metrics().focus_ring
                } else {
                    metrics().border
                },
                radius: metrics().radius_panel.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// A flat icon button whose icon color is chosen by the caller; it only
/// adds a hover fill.
pub fn icon_button(kind: ThemeKind) -> impl Fn(&Theme, iced_button::Status) -> iced_button::Style {
    let p = palette(kind);
    move |_, status| iced_button::Style {
        background: match status {
            iced_button::Status::Hovered | iced_button::Status::Pressed => {
                Some(Background::Color(color(p.hover)))
            }
            _ => None,
        },
        text_color: color(p.text),
        border: Border {
            radius: metrics().radius_small.into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// The search field.
pub fn search_field(kind: ThemeKind) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    let p = palette(kind);
    move |_, status| {
        let focused = matches!(status, text_input::Status::Focused { .. });
        text_input::Style {
            background: Background::Color(color(p.editor)),
            border: Border {
                color: if focused {
                    color(p.accent)
                } else {
                    color(p.border)
                },
                width: if focused {
                    metrics().focus_ring
                } else {
                    metrics().border
                },
                radius: metrics().radius_small.into(),
            },
            icon: color(p.muted_text),
            placeholder: color(p.muted_text),
            value: color(p.text),
            selection: color(p.selection),
        }
    }
}

/// The answer box while a program waits for `input()`: always outlined in
/// the accent colour, so it is easy to find.
pub fn answer_field(kind: ThemeKind) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    let p = palette(kind);
    move |_, _| text_input::Style {
        background: Background::Color(color(p.editor)),
        border: Border {
            color: color(p.accent),
            width: metrics().focus_ring,
            radius: metrics().radius_small.into(),
        },
        icon: color(p.muted_text),
        placeholder: color(p.muted_text),
        value: color(p.text),
        selection: color(p.selection),
    }
}

/// Moves a color towards white (positive amount) or black (negative).
pub fn mix(c: Color, amount: f32) -> Color {
    let target = if amount >= 0.0 { 1.0 } else { 0.0 };
    let t = amount.abs().clamp(0.0, 1.0);
    let channel = |v: f32| v + (target - v) * t;
    Color {
        r: channel(c.r),
        g: channel(c.g),
        b: channel(c.b),
        a: c.a,
    }
}
