//! The Çıktı tab: what the program printed, a line to answer `input()`,
//! and how the run went.

use iced::widget::{
    Id, Space, button, column, container, keyed_column, rich_text, row, scrollable, span, text,
    text_input,
};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message, RiskTip};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::run::{Kind, Status, seconds};
use crate::style::{self, ButtonKind, color, metrics};

/// The keys of the two lines that are not the program's: "En eski
/// satırlar silindi." above and the calm last line below.
const DROPPED_KEY: u64 = u64::MAX - 1;
const END_KEY: u64 = u64::MAX;

pub fn input_id() -> Id {
    Id::new("kodevi-cikti-girdi")
}

/// "Çalışıyor…", "Program bitti • 0,42 sn" and so on, for the panel header.
pub fn status(app: &Kodevi) -> Option<Element<'static, Message>> {
    let m = metrics();
    let p = style::palette(app.theme);
    if app.risk_tip.is_some() {
        return None;
    }
    let (label, tint) = match app.output.status {
        Status::Idle => return None,
        Status::Running if app.output.waiting => match app.output.asking {
            Some(line) => (
                t!("calistir.girdi-bekliyor-satir", satir = line + 1).to_string(),
                p.accent_text,
            ),
            None => (t!("calistir.girdi-bekliyor").to_string(), p.accent_text),
        },
        Status::Running => (t!("calistir.calisiyor").to_string(), p.muted_text),
        Status::Finished(time) => (t!("calistir.bitti", sure = seconds(time)), p.success),
        Status::Failed(time) => (t!("calistir.hata", sure = seconds(time)), p.error),
        Status::Stopped => (t!("calistir.durduruldu").to_string(), p.muted_text),
        Status::OutOfMemory => (t!("calistir.bellek").to_string(), p.error),
    };
    let label = text(label)
        .size(m.ui_font_size)
        .font(fonts::UI_MEDIUM)
        .style(style::text_color(color(tint)));
    // A failed run of a file that once worked: going back is one click.
    if matches!(app.output.status, Status::Failed(_))
        && app.crash.as_ref().is_some_and(|c| c.last_working)
    {
        let back = super::chrome::tall_button(
            app,
            row![
                icon(Icon::Undo, m.icon_small, color(p.text)),
                text(t!("hata-karti.son-calisan")).size(m.ui_font_size),
            ]
            .spacing(m.space(1))
            .align_y(Alignment::Center),
            ButtonKind::Secondary,
        )
        .on_press(Message::LastWorkingPreview);
        return Some(
            row![back, label]
                .spacing(m.space(3))
                .align_y(Alignment::Center)
                .into(),
        );
    }
    Some(label.into())
}

/// The tab's content, or `None` while nothing has run yet.
pub fn view(app: &Kodevi) -> Option<Element<'_, Message>> {
    let m = metrics();
    let p = style::palette(app.theme);
    let output = &app.output;
    if let Some(tip) = &app.risk_tip {
        return Some(risk_tip(app, tip));
    }
    if let Some(problem) = &output.problem {
        return Some(
            container(
                text(problem.as_str())
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.error))),
            )
            .padding([m.space(3), m.space(4)])
            .into(),
        );
    }
    if output.status == Status::Idle {
        return None;
    }

    let size = if app.presenting.is_some() {
        PRESENTING_SIZE
    } else {
        m.ui_font_size + 1.0
    };
    // One paragraph per line, each kept by its number in the run: when the
    // program prints more, only the new lines are laid out again, not the
    // whole panel (round 40).
    let paragraph = |spans: Vec<iced::advanced::text::Span<'static, (), iced::Font>>| {
        Element::from(
            rich_text(spans)
                .size(size)
                .font(fonts::CODE)
                // A very long line breaks anywhere instead of running past
                // the panel.
                .wrapping(text::Wrapping::WordOrGlyph)
                .width(Fill),
        )
    };
    let mut printed_lines: Vec<(u64, Element<'_, Message>)> = Vec::new();
    if output.dropped {
        printed_lines.push((
            DROPPED_KEY,
            paragraph(vec![
                span(t!("calistir.eski-silindi").to_string())
                    .color(color(p.muted_text))
                    .font(fonts::UI),
            ]),
        ));
    }
    // After a crash, Python's own error text gives way to the error's row,
    // which opens its card (the raw text is in the card).
    let crash_row = output
        .error
        .as_ref()
        .and(super::error_card::crash_entry(app));
    let hidden = if crash_row.is_some() {
        output.error_lines
    } else {
        0
    };
    let shown = output.all_lines().count().saturating_sub(hidden);
    for (key, line) in output.numbered_lines().take(shown) {
        let mut spans: Vec<_> = line
            .pieces
            .iter()
            .map(|(kind, piece)| {
                let (tint, font) = match kind {
                    Kind::Out => (p.text, fonts::CODE),
                    Kind::Err => (p.error, fonts::CODE),
                    Kind::Typed => (p.accent_text, fonts::CODE_BOLD),
                };
                span(piece.clone()).color(color(tint)).font(font)
            })
            .collect();
        if spans.is_empty() {
            // An empty line still takes a line's height.
            spans.push(span(" "));
        }
        printed_lines.push((key, paragraph(spans)));
    }
    // A calm last line once the program is over, so it is clear nothing
    // more will come.
    let end = match output.status {
        Status::Finished(_) => Some(t!("calistir.bitti-satir")),
        Status::Stopped => Some(t!("calistir.durduruldu-satir")),
        _ => None,
    };
    if let Some(end) = end {
        printed_lines.push((
            END_KEY,
            paragraph(vec![
                span(end.to_string())
                    .color(color(p.muted_text))
                    .font(fonts::UI),
            ]),
        ));
    }
    // When the program asks a question, the answer box sits right under it,
    // big and outlined, with a Gönder button for those who don't think of
    // Enter.
    let mut lines = column![].spacing(m.space(2));
    if !printed_lines.is_empty() {
        lines = lines.push(container(keyed_column(printed_lines).width(Fill)).width(Fill));
    }
    if let Some(row) = crash_row {
        lines = lines.push(row);
    }
    if output.waiting {
        let answer = text_input(t!("calistir.girdi-yer-tutucu-bekliyor"), &output.input)
            .id(input_id())
            .on_input(Message::RunInput)
            .on_submit(Message::RunInputSubmit)
            .font(fonts::CODE)
            .size(size + 3.0)
            .padding([m.space(3), m.space(3)])
            .style(style::answer_field(app.theme));
        let send = button(
            container(
                row![
                    icon(Icon::Send, m.icon_small + 2.0, color(p.text)),
                    text(t!("calistir.gonder")).size(m.ui_font_size + 1.0),
                ]
                .spacing(m.space(2))
                .align_y(Alignment::Center),
            )
            .height(Fill)
            .align_y(Alignment::Center),
        )
        .height(Length::Fixed(super::chrome::TARGET + m.space(2)))
        .padding([0.0, m.space(4)])
        .style(style::button(app.theme, ButtonKind::Secondary))
        .on_press(Message::RunInputSubmit);
        lines = lines.push(
            row![answer, send]
                .spacing(m.space(2))
                .align_y(Alignment::Center),
        );
    }
    let printed = scrollable(lines.padding([m.space(2), m.space(4)]).width(Fill))
        .anchor_bottom()
        .height(Fill);

    let mut content = column![printed];
    if output.long_running {
        content = content.push(long_running(app, t!("calistir.uzun-suredir")));
    } else if output.dropped && output.status == Status::Running && !output.waiting {
        // An endless loop that prints never goes quiet, so say it here
        // once the lines pass the panel's limit (D-141).
        content = content.push(long_running(app, t!("calistir.cok-satir")));
    }
    if app.running.is_some() && !output.waiting {
        // Typing ahead, before the program asks.
        let field = text_input(t!("calistir.girdi-yer-tutucu"), &output.input)
            .id(input_id())
            .on_input(Message::RunInput)
            .on_submit(Message::RunInputSubmit)
            .font(fonts::CODE)
            .size(size)
            .padding(super::chrome::field_padding())
            .style(style::search_field(app.theme));
        // Ends the input (end of file) for a program that reads until there
        // is nothing more; the hint says so in a student's words (D-111).
        let end = super::chrome::floating_tip(
            app,
            super::chrome::text_button(app, t!("calistir.girisi-bitir"), ButtonKind::Ghost)
                .on_press(Message::RunInputEnd),
            t!("calistir.girisi-bitir-ipucu"),
            iced::widget::tooltip::Position::Top,
        );
        content = content.push(
            row![field, end]
                .spacing(m.space(2))
                .align_y(Alignment::Center)
                .padding([m.space(2), m.space(3)]),
        );
    } else {
        content = content.push(Space::new().height(Length::Fixed(m.space(1))));
    }
    Some(content.into())
}

/// "Program uzun süredir çalışıyor…" (or the many-lines note) with a
/// Durdur button, above the input line.
fn long_running<'a>(app: &'a Kodevi, words: &'static str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let stop = button(
        row![
            icon(Icon::Square, m.icon_small, color(p.text)),
            text(t!("ust.durdur")).size(m.ui_font_size),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center),
    )
    .padding([m.space(1) + 2.0, m.space(3)])
    .style(style::button(app.theme, ButtonKind::Secondary))
    .on_press(Message::Stop);
    container(
        row![
            icon(Icon::CircleAlert, m.icon_small + 2.0, color(p.warning)),
            text(words).size(m.ui_font_size).width(Fill),
            stop,
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Center),
    )
    .padding([m.space(2), m.space(4)])
    .width(Fill)
    .into()
}

/// The İpucu shown before running code that deletes files or runs other
/// programs. It never blocks: "Yine de çalıştır" (or F5 again) runs it.
fn risk_tip<'a>(app: &'a Kodevi, tip: &'a RiskTip) -> Element<'a, Message> {
    use kodevi_python::risky::RiskKind;
    let m = metrics();
    let p = style::palette(app.theme);
    let line = tip.risk.line.to_string();
    let what = match tip.risk.kind {
        RiskKind::Deletes => t!("ipucu.siliyor", satir = line, ad = tip.risk.name),
        RiskKind::RunsCommands => t!("ipucu.komut", satir = line, ad = tip.risk.name),
    };
    let run = button(
        row![
            icon(Icon::Play, m.icon_small, color(p.on_accent)),
            text(t!("ipucu.yine-de-calistir")).size(m.ui_font_size),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center),
    )
    .padding([m.space(1) + 2.0, m.space(3)])
    .style(style::button(app.theme, ButtonKind::Primary))
    .on_press(Message::RiskRunAnyway);
    let cancel = button(text(t!("ipucu.vazgec")).size(m.ui_font_size))
        .padding([m.space(1) + 2.0, m.space(3)])
        .style(style::button(app.theme, ButtonKind::Secondary))
        .on_press(Message::RiskCancel);
    let never = button(text(t!("ipucu.bir-daha-gosterme")).size(m.ui_font_size))
        .padding([m.space(1) + 2.0, m.space(3)])
        .style(style::button(app.theme, ButtonKind::Ghost))
        .on_press(Message::RiskNeverShow);
    container(
        row![
            icon(Icon::Lightbulb, m.icon_small + 4.0, color(p.warning)),
            column![
                text(t!("ipucu.baslik"))
                    .size(m.ui_font_size + 1.0)
                    .font(fonts::UI_MEDIUM),
                text(what)
                    .size(m.ui_font_size)
                    .line_height(m.ui_line_height),
                text(t!("ipucu.anladiysan"))
                    .size(m.ui_font_size)
                    .line_height(m.ui_line_height)
                    .style(style::text_color(color(p.muted_text))),
                row![run, cancel, Space::new().width(Fill), never]
                    .spacing(m.space(2))
                    .align_y(Alignment::Center),
            ]
            .spacing(m.space(2))
            .width(Fill),
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Start),
    )
    .padding([m.space(3), m.space(4)])
    .width(Fill)
    .into()
}

/// Program output in Sunum modu: readable on a projector.
const PRESENTING_SIZE: f32 = 20.0;
