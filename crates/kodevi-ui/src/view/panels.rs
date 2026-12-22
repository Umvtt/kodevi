//! The side cards: Python Rehberi, Ayarlar, Alıştırmalar and Hatalarım,
//! opened from ☰, Başlangıç or their keys. Each has its own ×.

use iced::widget::{Space, button, checkbox, column, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, Length};
use kodevi_akis::layout::Words;
use kodevi_i18n::t;
use kodevi_theme::ThemeKind;

use crate::app::{Kodevi, Message, Panel, SizeChange};
use crate::flow::FlowMessage;
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

/// Width of the side panel.
const WIDTH: f32 = 264.0;
/// Python Rehberi is wider, so every example's longest line (42
/// characters) shows without scrolling sideways.
const GUIDE_WIDTH: f32 = 368.0;

pub fn view(app: &Kodevi, panel: Panel) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let (title, body) = match panel {
        Panel::Hatalar => (t!("etkinlik.hatalar"), super::notebook::panel(app)),
        Panel::Ayarlar => (t!("etkinlik.ayarlar"), settings(app)),
        Panel::Rehber => (t!("etkinlik.rehber"), super::guide::view(app)),
        Panel::Alistirmalar => (t!("etkinlik.alistirmalar"), super::exercises::panel(app)),
    };
    let header = container(
        row![
            text(title)
                .size(m.ui_font_size + 3.0)
                .font(fonts::UI_SEMIBOLD)
                .style(style::text_color(color(p.text))),
            Space::new().width(Fill),
            // Its name shows on hover, like every icon-only button (D-088).
            super::chrome::floating_tip(
                app,
                super::chrome::square_button(icon(Icon::Close, m.icon_large, color(p.muted_text)))
                    .style(style::icon_button(app.theme))
                    .on_press(Message::TogglePanel(panel)),
                t!("etkinlik.kapat"),
                iced::widget::tooltip::Position::Left,
            ),
        ]
        .align_y(Alignment::Center),
    )
    .align_y(Alignment::Center)
    // The title starts where the panel's content starts below it.
    .padding(
        iced::Padding::ZERO
            .vertical(m.space(2))
            .left(m.space(4))
            .right(m.space(2)),
    );

    let width = if panel == Panel::Rehber {
        GUIDE_WIDTH
    } else {
        WIDTH
    };
    container(column![header, body])
        .width(Length::Fixed(width))
        .height(Fill)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_panel,
        ))
        .into()
}

/// Ayarlar: one short page with seven choices (D-081, D-166).
fn settings(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let group_title = |label: &str| {
        text(label.to_string())
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD)
    };
    let target = Length::Fixed(super::chrome::TARGET);

    let themes = row(ThemeKind::ALL
        .into_iter()
        .map(|kind| theme_choice(app, kind)))
    .spacing(m.space(1));

    // At the smallest and the largest size the button is off, so a press
    // that changes nothing does not look broken (D-143).
    let size_button = |glyph: &'static str, change: SizeChange, can: bool| {
        button(container(text(glyph).size(m.ui_font_size + 3.0).font(fonts::CODE)).center(Fill))
            .width(target)
            .height(target)
            .padding(0)
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press_maybe(can.then_some(Message::CodeSize(change)))
    };
    // Between − and + sits a short line of code at the chosen size, so the
    // buttons show their effect here even when no program is open (D-108).
    let size_sample = container(text("x = 5").size(app.code_size).font(fonts::CODE))
        .center_x(Fill)
        .padding([m.space(2), m.space(2)])
        .style(style::surface(
            color(p.background),
            Some(color(p.border)),
            m.radius_small,
        ));
    let size_row = row![
        size_button("−", SizeChange::Smaller, app.code_size > m.code_font_min),
        size_sample,
        size_button("+", SizeChange::Larger, app.code_size < m.code_font_max),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);
    // A way back to the first size, only once it was changed (D-143).
    let size_reset = (app.code_size != m.code_font_size).then(|| {
        button(
            text(t!("ayarlar.yazi-boyutu-ilk"))
                .size(m.ui_font_size - 1.0)
                .style(style::text_color(color(p.accent_text))),
        )
        .padding([0.0, 0.0])
        .style(style::button(app.theme, ButtonKind::Ghost))
        .on_press(Message::CodeSize(SizeChange::Reset))
    });
    let mut size_group =
        column![group_title(t!("ayarlar.yazi-boyutu")), size_row].spacing(m.space(2));
    if let Some(reset) = size_reset {
        size_group = size_group.push(reset);
    }

    // The chosen one gets the same accent edge as the chosen theme, so the
    // page has no filled button of its own (D-083).
    let words_button = |label: &'static str, which: Words| {
        button(container(text(label).size(m.ui_font_size)).center(Fill))
            .width(Fill)
            .height(target)
            .padding([0.0, m.space(2)])
            .style(style::card_button(app.theme, app.words == which))
            .on_press(Message::Flow(FlowMessage::SetWords(which)))
    };
    let words_row = row![
        words_button(t!("akis.turkce"), Words::Turkish),
        words_button(t!("akis.python"), Words::Python),
    ]
    .spacing(m.space(2));
    // How one step reads with the chosen words, taken from a real chart so
    // it always matches the diagram (D-108).
    let words_sample = text(t!("ayarlar.akis-ornek", kutu = words_example(app.words)))
        .size(m.ui_font_size - 1.0)
        .style(style::text_color(color(p.muted_text)));

    let small_chart = checkbox(app.preview)
        .label(t!("ayarlar.kucuk-akis"))
        .size(m.ui_font_size + 4.0)
        .text_size(m.ui_font_size)
        .style(style::checkbox(app.theme))
        .on_toggle(|_| Message::PreviewToggle);

    let suggestions = checkbox(app.suggesting.on)
        .label(t!("ayarlar.kod-onerileri"))
        .size(m.ui_font_size + 4.0)
        .text_size(m.ui_font_size)
        .style(style::checkbox(app.theme))
        .on_toggle(Message::SetSuggestions);

    // Short gaps, so the whole page fits at 1366×768 even at 125 % (D-083).
    scrollable(
        column![
            column![group_title(t!("ayarlar.tema")), themes].spacing(m.space(2)),
            size_group,
            column![group_title(t!("ayarlar.akis")), words_row, words_sample].spacing(m.space(2)),
            // The label says what the picture is, without a line under it, so
            // the page still fits at 125 % (D-120, D-166).
            column![suggestions, small_chart].spacing(m.space(2)),
            // On an installed Kodevi, "Kodevi'yi kaldır…" is a quiet button
            // under the update button; its question says the programs stay
            // (D-084).
            column![super::update::settings_group(app)]
                .extend(app.can_uninstall.then(|| {
                    button(
                        container(
                            row![
                                icon(Icon::Trash, m.icon_small, color(p.muted_text)),
                                text(t!("kaldir.dugme"))
                                    .size(m.ui_font_size)
                                    .style(style::text_color(color(p.muted_text))),
                            ]
                            .spacing(m.space(2))
                            .align_y(Alignment::Center),
                        )
                        .height(Fill)
                        .align_y(Alignment::Center),
                    )
                    .height(target)
                    .padding([0.0, m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Ghost))
                    .on_press(Message::UninstallAsk)
                    .into()
                }))
                .spacing(m.space(1)),
        ]
        .spacing(m.space(4))
        // A little room under the panel title and after the last group.
        .padding(
            iced::Padding::ZERO
                .horizontal(m.space(4))
                .top(m.space(1))
                .bottom(m.space(2)),
        ),
    )
    // Same background as the other side panels and the panel title above.
    .height(Fill)
    .into()
}

/// The words one `print` step shows in the diagram with `words`.
pub(crate) fn words_example(words: Words) -> String {
    let chart = kodevi_akis::chart::chart("print(x)\n");
    chart.diagrams[0]
        .nodes
        .iter()
        .find(|node| node.target.is_some())
        .map(|node| match words {
            Words::Turkish => node.turkish.clone(),
            Words::Python => node.python.clone(),
        })
        .unwrap_or_default()
}

/// One theme as a small picture with its name under it.
fn theme_choice(app: &Kodevi, kind: ThemeKind) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let selected = app.theme == kind;
    button(
        column![
            theme_picture(kind, color(p.strong_border), 64.0, 36.0),
            text(crate::theme_name(kind))
                .size(m.ui_font_size - 1.0)
                .font(if selected {
                    fonts::UI_MEDIUM
                } else {
                    fonts::UI
                })
                .center(),
        ]
        .spacing(m.space(1))
        .align_x(Alignment::Center),
    )
    .width(Fill)
    .padding(m.space(1))
    .style(style::card_button(app.theme, selected))
    .on_press(Message::ThemeSelected(kind))
    .into()
}

pub(crate) fn empty_state<'a>(
    app: &Kodevi,
    glyph: Icon,
    title: &'a str,
    body: &'a str,
    good: bool,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let tint = if good {
        color(p.success)
    } else {
        color(p.accent_text)
    };
    container(
        column![
            container(icon(glyph, m.icon_large + m.space(2), tint))
                .padding(m.space(3))
                .style(style::surface(color(p.hover), None, m.radius_panel)),
            text(title)
                .size(m.ui_font_size + 1.0)
                .font(fonts::UI_SEMIBOLD),
            text(body)
                .size(m.ui_font_size)
                .line_height(m.ui_line_height)
                .align_x(Alignment::Center)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(3))
        .align_x(Alignment::Center),
    )
    .padding([m.space(10), m.space(5)])
    .width(Fill)
    .into()
}

/// A tiny picture of a theme: its panel, editor and four lines of colored
/// code, `width` × `height` pixels.
/// `frame` is the current theme's border colour, so the picture stands out
/// from its card even when it shows a theme as dark as the card itself.
fn theme_picture<'a>(
    kind: ThemeKind,
    frame: iced::Color,
    width: f32,
    height: f32,
) -> Element<'a, Message> {
    let m = metrics();
    let tp = style::palette(kind);
    // Bar lengths are fractions of the editor part, so the picture scales.
    let unit = (width - 10.0) / 48.0;
    let bar = |c: iced::Color, length: f32| {
        container(Space::new())
            .width(Length::Fixed((length * unit).max(2.0)))
            .height(Length::Fixed((height / 13.0).clamp(2.0, 4.0)))
            .style(style::surface(c, None, 2.0))
    };
    let gap = (height / 17.0).clamp(1.0, 4.0);
    let code = column![
        row![
            bar(color(tp.syntax.keyword), 7.0),
            bar(color(tp.syntax.function), 15.0)
        ]
        .spacing(gap),
        row![
            Space::new().width(4.0 * unit),
            bar(color(tp.text), 8.0),
            bar(color(tp.syntax.string), 11.0)
        ]
        .spacing(gap),
        row![
            Space::new().width(4.0 * unit),
            bar(color(tp.syntax.builtin), 9.0),
            bar(color(tp.syntax.number), 4.0)
        ]
        .spacing(gap),
        row![bar(color(tp.syntax.comment), 20.0)],
    ]
    .spacing(gap);
    let picture = row![
        container(Space::new())
            .width(Length::Fixed((width / 8.0).round()))
            .height(Fill)
            .style(style::surface(color(tp.panel), None, 0.0)),
        container(code)
            .padding((height / 8.0).round())
            .width(Fill)
            .height(Fill)
            .style(style::surface(color(tp.editor), None, 0.0)),
    ];
    // The padding keeps the frame visible around the two filled parts.
    container(picture)
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .padding(m.border)
        .style(style::surface(
            color(tp.background),
            Some(frame),
            m.radius_small,
        ))
        .clip(true)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_example_follows_the_chosen_words() {
        assert_eq!(words_example(Words::Turkish), "Yaz: x");
        assert_eq!(words_example(Words::Python), "print(x)");
    }
}
