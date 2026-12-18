//! The Hızlı dene tab of the bottom panel (see [`crate::quick`]).

use iced::widget::{Id, button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Fill};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::quick::Outcome;
use crate::style::{self, ButtonKind, color, metrics};

/// Lines of output shown for one entry; the rest is cut.
const SHOWN_LINES: usize = 6;
/// Characters of output shown for one entry.
const SHOWN_CHARS: usize = 600;

pub fn input_id() -> Id {
    Id::new("kodevi-hizli-dene")
}

/// The history, oldest first, and the one-line box under it.
pub fn quick_tab(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let quick = &app.quick;
    let size = m.ui_font_size + 1.0;
    let muted = |words: String| -> Element<'_, Message> {
        text(words)
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text)))
            .into()
    };
    let code_text = |words: String, tint: Color| -> Element<'_, Message> {
        text(words)
            .size(size)
            .font(fonts::CODE)
            .style(style::text_color(tint))
            .into()
    };

    let mut list = column![].spacing(m.space(1));
    if quick.history.is_empty() {
        list = list.push(muted(t!("hizli.bos").to_string()));
    }
    for (index, entry) in quick.history.iter().enumerate() {
        let line = button(
            row![
                code_text("›".into(), color(p.accent_text)),
                code_text(entry.code.clone(), color(p.text)),
            ]
            .spacing(m.space(2)),
        )
        .padding([0.0, m.space(1)])
        .style(style::row_button(app.theme, false));
        let line = if quick.running {
            line
        } else {
            line.on_press(Message::QuickReuse(index))
        };
        let mut item = column![line].spacing(2.0);
        match &entry.outcome {
            Outcome::Printed(output) if output.is_empty() => {
                item = item.push(indent(muted(t!("hizli.tamam").to_string())));
            }
            Outcome::Printed(output) => {
                item = item.push(indent(code_text(shown(output), color(p.text))));
            }
            Outcome::Error {
                output,
                title,
                kind,
                ..
            } => {
                if !output.is_empty() {
                    item = item.push(indent(code_text(shown(output), color(p.text))));
                }
                item = item.push(indent(
                    text(t!("hizli.hata", baslik = title, tur = kind))
                        .size(m.ui_font_size)
                        .style(style::text_color(color(p.error)))
                        .into(),
                ));
            }
            other => {
                let words = match other {
                    Outcome::Risky => t!("hizli.dosya").to_string(),
                    Outcome::TimedOut => t!("hizli.bitmedi").to_string(),
                    Outcome::TooMuchOutput => t!("hizli.cok-yazdi").to_string(),
                    Outcome::MemoryLimit => t!("hizli.bellek").to_string(),
                    Outcome::WantsInput => t!("hizli.girdi").to_string(),
                    Outcome::Failed(why) => t!("hizli.baslamadi", hata = why),
                    Outcome::Printed(_) | Outcome::Error { .. } => String::new(),
                };
                item = item.push(indent(
                    text(words)
                        .size(m.ui_font_size)
                        .style(style::text_color(color(p.warning)))
                        .into(),
                ));
            }
        }
        if let Some(tip) = crate::quick::tip(&quick.history, index) {
            let try_line = button(code_text(tip.line.clone(), color(p.text)))
                .padding(0.0)
                .style(style::row_button(app.theme, false));
            let try_line = if quick.running {
                try_line
            } else {
                try_line.on_press(Message::QuickInput(tip.line))
            };
            item = item.push(indent(
                column![muted(tip.words), try_line].spacing(2.0).into(),
            ));
        }
        list = list.push(item);
    }
    let history = scrollable(
        container(list)
            .padding([m.space(2), m.space(4)])
            .width(Fill),
    )
    .anchor_bottom()
    .height(Fill);

    let placeholder = if quick.running {
        t!("hizli.calisiyor")
    } else {
        t!("hizli.yer-tutucu")
    };
    let mut field = text_input(placeholder, &quick.input)
        .id(input_id())
        .font(fonts::CODE)
        .size(size)
        .padding(super::chrome::field_padding())
        .style(style::search_field(app.theme));
    if !quick.running {
        field = field
            .on_input(Message::QuickInput)
            .on_submit(Message::QuickRun);
    }
    let run = super::chrome::text_button(app, t!("hizli.dene"), ButtonKind::Secondary)
        .on_press_maybe(
            (!quick.running && !quick.input.trim().is_empty()).then_some(Message::QuickRun),
        );
    let clear = super::chrome::text_button(app, t!("hizli.temizle"), ButtonKind::Ghost)
        .on_press_maybe(
            (!quick.running && !quick.history.is_empty()).then_some(Message::QuickClear),
        );
    column![
        history,
        row![field, run, clear]
            .spacing(m.space(2))
            .align_y(Alignment::Center)
            .padding([m.space(2), m.space(3)]),
    ]
    .into()
}

/// Output under its line, a little to the right.
fn indent(child: Element<'_, Message>) -> Element<'_, Message> {
    container(child)
        .padding(iced::Padding {
            left: metrics().space(5),
            ..iced::Padding::ZERO
        })
        .into()
}

/// At most [`SHOWN_LINES`] lines and [`SHOWN_CHARS`] characters.
fn shown(output: &str) -> String {
    let mut lines: Vec<&str> = output.lines().collect();
    let cut = lines.len() > SHOWN_LINES;
    lines.truncate(SHOWN_LINES);
    let mut text: String = lines.join("\n").chars().take(SHOWN_CHARS).collect();
    if cut || text.chars().count() < output.trim_end().chars().count() {
        text.push_str("\n…");
    }
    text
}
