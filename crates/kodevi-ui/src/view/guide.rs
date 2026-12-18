//! The Rehber panel: Python's words explained in Turkish, with a small
//! example for each (see [`crate::guide`]).

use iced::widget::{
    Space, button, column, container, rich_text, row, scrollable, span, text, text_input,
};
use iced::{Alignment, Element, Fill};
use kodevi_i18n::t;
use kodevi_python::highlight::{TokenKind, highlight};

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::guide::{Entry, entries, search};
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

pub fn view(app: &Kodevi) -> Element<'_, Message> {
    match app.guide_entry.and_then(|i| entries().get(i)) {
        Some(entry) => detail(app, entry),
        None => list(app),
    }
}

/// The search field and the matching entries.
fn list(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let found = search(&app.guide_query);
    // Enter opens the first match, so the guide works from the keyboard.
    let field = text_input(t!("rehber.yer-tutucu"), &app.guide_query)
        .id(input_id())
        .on_input(Message::GuideQuery)
        .on_submit_maybe(found.first().map(|&first| Message::GuideShow(first)))
        .size(m.ui_font_size)
        .padding([m.space(1) + 2.0, m.space(2)])
        .style(style::search_field(app.theme));
    let mut rows = column![].spacing(2.0);
    if found.is_empty() {
        // Lined up with the entries' text, which sits inside their padding.
        rows = rows.push(
            container(
                text(t!("rehber.sonuc-yok", aranan = app.guide_query.trim()))
                    .size(m.ui_font_size)
                    .line_height(m.ui_line_height)
                    .style(style::text_color(color(p.muted_text))),
            )
            .padding([0.0, m.space(2)]),
        );
    }
    for index in found {
        let e = &entries()[index];
        let item = column![
            row![
                text(e.ad.as_str())
                    .size(m.ui_font_size)
                    .font(fonts::CODE)
                    .style(style::text_color(color(p.accent_text))),
                Space::new().width(Fill),
                text(e.tur.as_str())
                    .size(m.ui_font_size - 2.0)
                    .style(style::text_color(color(p.muted_text))),
            ]
            .align_y(Alignment::Center),
            text(e.ozet.as_str())
                .size(m.ui_font_size - 1.0)
                .line_height(m.ui_line_height)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(2.0);
        rows = rows.push(
            button(item)
                .width(Fill)
                .padding([m.space(1) + 2.0, m.space(2)])
                .style(style::button(app.theme, ButtonKind::Ghost))
                .on_press(Message::GuideShow(index)),
        );
    }
    column![
        container(field).padding([0.0, m.space(4)]),
        scrollable(container(rows).padding([0.0, m.space(2)]))
            .height(Fill)
            .spacing(2.0),
    ]
    .spacing(m.space(3))
    .height(Fill)
    .into()
}

/// One entry: what it does, how it is written, an example and its output.
fn detail<'a>(app: &'a Kodevi, e: &'a Entry) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let back = super::chrome::tall_button(
        app,
        row![
            icon(Icon::ChevronLeft, m.icon_small, color(p.muted_text)),
            text(t!("rehber.tum-maddeler")).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
        ButtonKind::Ghost,
    )
    .on_press(Message::GuideBack);
    let title = column![
        text(e.ad.as_str())
            .size(m.ui_font_size + 6.0)
            .font(fonts::CODE)
            .style(style::text_color(color(p.accent_text))),
        text(e.tur.as_str())
            .size(m.ui_font_size - 1.0)
            .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(2.0);
    let body = |s: &'a str| {
        text(s)
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .style(style::text_color(color(p.text)))
    };
    let mut content = column![
        title,
        code(app, &e.kullanim),
        body(&e.ozet),
        body(&e.aciklama),
        heading(app, t!("rehber.ornek")),
        code(app, &e.ornek),
    ]
    .spacing(m.space(3));
    if let Some(input) = &e.girdi {
        content = content.push(
            text(t!("rehber.girdi", girdi = input.trim_end()))
                .size(m.ui_font_size - 1.0)
                .style(style::text_color(color(p.muted_text))),
        );
    }
    content = match &e.cikti {
        Some(output) => content
            .push(heading(app, t!("rehber.cikti")))
            .push(output_box(app, output)),
        None => content.push(
            text(t!("rehber.pencere"))
                .size(m.ui_font_size - 1.0)
                .style(style::text_color(color(p.muted_text))),
        ),
    };
    content = content.push(
        super::chrome::tall_button(
            app,
            row![
                icon(Icon::Files, m.icon_small, color(p.text)),
                text(t!("rehber.kopyala")).size(m.ui_font_size),
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
            ButtonKind::Secondary,
        )
        .on_press(Message::GuideCopy(e.ornek.clone())),
    );
    let related: Vec<usize> = e
        .ilgili
        .iter()
        .filter_map(|name| crate::guide::find(name))
        .collect();
    if !related.is_empty() {
        let mut chips = row![].spacing(m.space(1));
        for index in related {
            chips = chips.push(
                super::chrome::tall_button(
                    app,
                    text(entries()[index].ad.as_str())
                        .size(m.ui_font_size - 1.0)
                        .font(fonts::CODE),
                    ButtonKind::Secondary,
                )
                .on_press(Message::GuideShow(index)),
            );
        }
        content = content
            .push(heading(app, t!("rehber.ilgili")))
            .push(chips.wrap());
    }
    column![
        container(back).padding([0.0, m.space(2)]),
        scrollable(container(content).padding([m.space(2), m.space(4)])).height(Fill),
    ]
    .height(Fill)
    .into()
}

pub fn input_id() -> iced::widget::Id {
    iced::widget::Id::new("kodevi-rehber")
}

fn heading<'a>(app: &Kodevi, label: &'static str) -> Element<'a, Message> {
    let p = style::palette(app.theme);
    text(label)
        .size(metrics().ui_font_size)
        .font(fonts::UI_SEMIBOLD)
        .style(style::text_color(color(p.muted_text)))
        .into()
}

/// Code in a box, colored like the editor.
fn code<'a>(app: &Kodevi, source: &'a str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let s = &p.syntax;
    let source = source.trim_end_matches('\n');
    let mut spans: Vec<iced::widget::text::Span<'a, Message>> = Vec::new();
    for (number, (line, tokens)) in source.lines().zip(highlight(source)).enumerate() {
        if number > 0 {
            spans.push(span("\n"));
        }
        for token in tokens {
            let tint = match token.kind {
                TokenKind::Keyword => s.keyword,
                TokenKind::Builtin => s.builtin,
                TokenKind::Function => s.function,
                TokenKind::String => s.string,
                TokenKind::Number => s.number,
                TokenKind::Comment => s.comment,
                TokenKind::Plain => p.text,
            };
            spans.push(span(&line[token.start..token.end]).color(color(tint)));
        }
    }
    // A line of code never breaks in two, because a broken line reads as
    // two lines of Python; a long one scrolls sideways instead.
    framed(
        app,
        scrollable(
            rich_text(spans)
                .font(fonts::CODE)
                .size(m.ui_font_size - 1.0)
                .line_height(m.ui_line_height)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new()
                .width(m.space(1))
                .scroller_width(m.space(1))
                .spacing(m.space(1)),
        ))
        .width(Fill)
        .into(),
    )
}

fn output_box<'a>(app: &Kodevi, output: &'a str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    framed(
        app,
        text(output.trim_end_matches('\n'))
            .font(fonts::CODE)
            .size(m.ui_font_size - 1.0)
            .line_height(m.ui_line_height)
            .style(style::text_color(color(p.text)))
            .into(),
    )
}

fn framed<'a>(app: &Kodevi, inner: Element<'a, Message>) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(inner)
        .width(Fill)
        .padding([m.space(2), m.space(3)])
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_small,
        ))
        .into()
}

/// Width of the card over a word.
const HOVER_WIDTH: f32 = 340.0;

/// The small Rehber card over the word the mouse rests on.
pub fn hover_card(app: &Kodevi) -> Option<Element<'_, Message>> {
    let hover = app.hover?;
    if app.active_document().map(|d| d.id) != Some(hover.doc) || app.confirm.is_some() {
        return None;
    }
    let e = entries().get(hover.entry)?;
    let m = metrics();
    let below = m.code_font_size * 1.2;
    Some(
        iced::widget::responsive(move |size| {
            let left = hover
                .point
                .x
                .min(size.width - HOVER_WIDTH - m.space(2))
                .max(0.0);
            // Above the word when there is no room below it.
            let top = if hover.point.y + below + 160.0 > size.height {
                (hover.point.y - 160.0 - m.space(2)).max(0.0)
            } else {
                hover.point.y + below
            };
            container(hover_body(app, e))
                .padding(iced::Padding::ZERO.top(top).left(left))
                .into()
        })
        .into(),
    )
}

fn hover_body<'a>(app: &'a Kodevi, e: &'a Entry) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        column![
            row![
                text(e.ad.as_str())
                    .size(m.ui_font_size + 1.0)
                    .font(fonts::CODE)
                    .style(style::text_color(color(p.accent_text))),
                Space::new().width(Fill),
                text(e.tur.as_str())
                    .size(m.ui_font_size - 2.0)
                    .style(style::text_color(color(p.muted_text))),
            ]
            .align_y(Alignment::Center),
            text(e.ozet.as_str())
                .size(m.ui_font_size)
                .line_height(m.ui_line_height),
            code(app, &e.kullanim),
            text(t!("rehber.daha-fazla"))
                .size(m.ui_font_size - 2.0)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(2)),
    )
    .padding(m.space(3))
    .width(HOVER_WIDTH)
    .style(style::floating(app.theme))
    .into()
}
