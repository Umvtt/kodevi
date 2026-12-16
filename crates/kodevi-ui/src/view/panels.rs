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
            button(container(icon(Icon::Close, m.icon_large, color(p.muted_text))).center(Fill))
                .width(Length::Fixed(super::chrome::TARGET))
                .height(Length::Fixed(super::chrome::TARGET))
                .padding(0)
                .style(style::icon_button(app.theme))
                .on_press(Message::TogglePanel(panel)),
        ]
        .align_y(Alignment::Center),
    )
    .align_y(Alignment::Center)
    .padding([m.space(2), m.space(2)]);

    container(column![header, body])
        .width(Length::Fixed(WIDTH))
        .height(Fill)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_panel,
        ))
        .into()
}

fn settings(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let group_title = |label: &str| {
        text(label.to_string())
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD)
    };

    let themes = column(
        ThemeKind::ALL
            .into_iter()
            .map(|kind| theme_preview(app, kind)),
    )
    .spacing(m.space(2));

    let size_button = |glyph: &'static str, change: SizeChange| {
        button(container(text(glyph).size(m.ui_font_size + 3.0).font(fonts::CODE)).center(Fill))
            .width(Length::Fixed(m.row_height + m.space(1)))
            .height(Length::Fixed(m.row_height + m.space(1)))
            .padding(0)
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::CodeSize(change))
    };
    let size_row = row![
        size_button("−", SizeChange::Smaller),
        container(
            text(t!("ayarlar.piksel", boyut = app.code_size as u32))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM)
        )
        .center_x(Fill),
        size_button("+", SizeChange::Larger),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);

    let words_button = |label: &'static str, which: Words| {
        let kind = if app.words == which {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        button(container(text(label).size(m.ui_font_size)).center_x(Fill))
            .width(Fill)
            .padding([m.space(1), m.space(2)])
            .style(style::button(app.theme, kind))
            .on_press(Message::Flow(FlowMessage::SetWords(which)))
    };
    let words_row = row![
        words_button(t!("akis.turkce"), Words::Turkish),
        words_button(t!("akis.python"), Words::Python),
    ]
    .spacing(m.space(2));

    let indent_button = |label: &'static str, indent: kodevi_editor::Indent| {
        let kind = if app.editor_config.indent == indent {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        button(container(text(label).size(m.ui_font_size)).center_x(Fill))
            .width(Fill)
            .padding([m.space(1), m.space(2)])
            .style(style::button(app.theme, kind))
            .on_press(Message::SetIndent(indent))
    };
    let indent_row = row![
        indent_button(t!("ayarlar.girinti-4"), kodevi_editor::Indent::Spaces(4)),
        indent_button(t!("ayarlar.girinti-2"), kodevi_editor::Indent::Spaces(2)),
        indent_button(t!("ayarlar.girinti-sekme"), kodevi_editor::Indent::Tab),
    ]
    .spacing(m.space(2));
    let auto_close = checkbox(app.editor_config.auto_close)
        .label(t!("ayarlar.otomatik-kapat"))
        .size(m.ui_font_size + 2.0)
        .text_size(m.ui_font_size)
        .on_toggle(Message::SetAutoClose);
    let risk_tips = checkbox(app.risk_tips)
        .label(t!("ayarlar.riskli-kod"))
        .size(m.ui_font_size + 2.0)
        .text_size(m.ui_font_size)
        .on_toggle(Message::SetRiskTips);

    scrollable(
        column![
            group_title(t!("ayarlar.gorunum")),
            muted(app, t!("ayarlar.tema-aciklama").to_string()),
            themes,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.akis")),
            muted(app, t!("akis.yazi-ipucu").to_string()),
            words_row,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.kod-boyutu")),
            muted(app, t!("ayarlar.kod-boyutu-aciklama").to_string()),
            size_row,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.yazarken")),
            muted(app, t!("ayarlar.girinti-aciklama").to_string()),
            indent_row,
            auto_close,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.calistirma")),
            muted(app, t!("ayarlar.riskli-kod-aciklama").to_string()),
            risk_tips,
            Space::new().height(m.space(3)),
            super::update::settings_group(app),
            button(text(t!("hakkinda.dugme")).size(m.ui_font_size))
                .padding([m.space(2), m.space(3)])
                .style(style::button(app.theme, ButtonKind::Secondary))
                .on_press(Message::AboutOpen),
        ]
        .extend(app.can_uninstall.then(|| {
            column![
                Space::new().height(m.space(3)),
                group_title(t!("kaldir.baslik")),
                muted(app, t!("kaldir.aciklama").to_string()),
                button(text(t!("kaldir.dugme")).size(m.ui_font_size))
                    .padding([m.space(2), m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Secondary))
                    .on_press(Message::UninstallAsk),
            ]
            .spacing(m.space(3))
            .into()
        }))
        .spacing(m.space(3))
        // A little room under the panel title and after the last group.
        .padding(
            iced::Padding::ZERO
                .horizontal(m.space(4))
                .top(m.space(1))
                .bottom(m.space(4)),
        ),
    )
    // Same background as the other side panels and the panel title above.
    .height(Fill)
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

fn muted<'a>(app: &Kodevi, label: String) -> Element<'a, Message> {
    let p = style::palette(app.theme);
    text(label)
        .size(metrics().ui_font_size)
        .line_height(metrics().ui_line_height)
        .style(style::text_color(color(p.muted_text)))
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

/// A theme card for the settings panel: the picture and the name. Clicking
/// it switches the theme instantly.
pub(crate) fn theme_preview(app: &Kodevi, kind: ThemeKind) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let selected = app.theme == kind;
    button(
        row![
            theme_picture(kind, color(p.strong_border), 72.0, 44.0),
            text(crate::theme_name(kind))
                .size(m.ui_font_size)
                .font(if selected {
                    fonts::UI_MEDIUM
                } else {
                    fonts::UI
                }),
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(m.space(2))
    .style(style::card_button(app.theme, selected))
    .on_press(Message::ThemeSelected(kind))
    .into()
}
