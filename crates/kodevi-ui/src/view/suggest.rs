//! Kod önerileri on screen: the small list under the word being typed, the
//! line that says how the call being typed is written, and the suggestions
//! under a flowchart field.

use iced::widget::{Space, button, column, container, row, text};
use iced::{Alignment, Element, Fill, Length, Padding};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::document::{CodeMetrics, Document};
use crate::flow::FlowMessage;
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, color, metrics};
use crate::suggest::{Item, Kind};
use crate::suggesting::{InField, Open};

const WIDTH: f32 = 360.0;
const ROW: f32 = 32.0;
/// The part under the rows: what the selected one does, and the keys.
const FOOT: f32 = 92.0;

fn glyph(kind: Kind) -> Icon {
    match kind {
        Kind::Keyword => Icon::Braces,
        Kind::Function | Kind::Method | Kind::OwnFunction => Icon::Code,
        Kind::Module => Icon::BookOpen,
        Kind::Error => Icon::CircleAlert,
        Kind::OwnVariable => Icon::Variable,
    }
}

/// The hint and the list as layers over the code.
pub fn layers<'a>(app: &'a Kodevi, doc: &'a Document) -> Vec<Element<'a, Message>> {
    let mut layers = Vec::new();
    if !app.suggestions_shown() {
        return layers;
    }
    let m = CodeMetrics::new(app.code_size);
    let s = metrics();
    let editor = &doc.editor;
    // The top of a place's line and its left edge, in the code view.
    let place = |at: usize| {
        let top = m.padding + editor.line_of(at) as f32 * m.line_height - doc.scroll.y;
        let left =
            m.gutter(editor.len_lines()) + m.padding + editor.visual_column(at) as f32 * m.advance
                - doc.scroll.x;
        (top, left.max(s.space(2)))
    };
    let (width, height) = if doc.viewport.height > 0.0 {
        (doc.viewport.width, doc.viewport.height)
    } else {
        (f32::INFINITY, f32::INFINITY)
    };
    let head = editor.selections().primary().head;
    let (line_top, _) = place(head);
    let line_bottom = line_top + m.line_height;
    if line_bottom < 0.0 || line_top > height {
        return layers;
    }
    // A card with its left edge at `left`, under or over the line.
    let card = |body: Element<'a, Message>, left: f32, wide: f32, below: bool| {
        let left = left.min(width - wide - s.space(4)).max(s.space(2));
        let padding = Padding::ZERO.left(left);
        let placed = container(body).width(Fill).height(Fill);
        if below {
            placed.padding(padding.top(line_bottom + 3.0))
        } else {
            placed
                .padding(padding.bottom((height - line_top + 3.0).max(0.0)))
                .align_bottom(Fill)
        }
        .into()
    };

    let open = app.suggesting.open.as_ref().filter(|o| o.fits(doc));
    let list_below = open.is_none_or(|open| {
        let tall = open.window().len() as f32 * ROW + FOOT;
        line_bottom + tall < height || line_top < tall
    });
    if let Some(hint) = app.suggesting.hint.as_ref().filter(|h| h.fits(doc)) {
        // Over the line, away from the list; on the first lines there is
        // room only under it.
        let over = line_top > 40.0;
        let below = if open.is_some() { !list_below } else { !over };
        if open.is_none() || below || over {
            let (_, left) = place(hint.open);
            layers.push(card(call(app, hint), left, WIDTH, below));
        }
    }
    if let Some(open) = open {
        let (_, left) = place(open.start());
        layers.push(card(list(app, open), left, WIDTH, list_below));
    }
    layers
}

/// `range(başlangıç, bitiş)` on one line, with what it does under it.
fn call<'a>(app: &'a Kodevi, hint: &'a crate::suggesting::Hint) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        text(hint.call.usage.as_str())
            .size(m.ui_font_size)
            .font(fonts::CODE)
            .style(style::text_color(color(p.muted_text)))
            .wrapping(text::Wrapping::None),
    )
    .padding([m.space(1), m.space(2)])
    .style(style::floating(app.theme))
    .into()
}

fn list<'a>(app: &'a Kodevi, open: &'a Open) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let window = open.window();
    let mut rows = column![];
    for (index, item) in open.found.items[window.clone()].iter().enumerate() {
        let index = window.start + index;
        rows = rows.push(entry(app, item, index, index == open.selected));
    }
    let selected = &open.found.items[open.selected];
    let count = open.found.items.len();
    let mut keys = row![small(app, t!("oneri.tuslar"))].push(Space::new().width(Fill));
    if count > window.len() {
        keys = keys.push(small(app, format!("{} / {count}", open.selected + 1)));
    }
    let line = container(Space::new())
        .height(Length::Fixed(m.border))
        .width(Fill)
        .style(style::surface(color(p.border), None, 0.0));
    let about = column![
        text(selected.usage.as_str())
            .size(m.ui_font_size - 1.0)
            .font(fonts::CODE)
            .wrapping(text::Wrapping::WordOrGlyph),
        text(selected.about.as_str())
            .size(m.ui_font_size)
            .line_height(m.ui_line_height),
        keys,
    ]
    .spacing(m.space(1))
    .padding([m.space(2), m.space(3)]);
    container(column![container(rows).padding(m.space(1)), line, about])
        .width(WIDTH)
        .style(style::floating(app.theme))
        .into()
}

fn small<'a>(app: &Kodevi, words: impl text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    let m = metrics();
    let p = style::palette(app.theme);
    text(words)
        .size(m.ui_font_size - 2.0)
        .style(style::text_color(color(p.muted_text)))
}

fn entry<'a>(app: &'a Kodevi, item: &'a Item, index: usize, on: bool) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut content = row![
        icon(
            glyph(item.kind),
            m.icon_small,
            color(if on { p.accent_text } else { p.muted_text })
        ),
        text(item.name.as_str())
            .size(m.ui_font_size + 1.0)
            .font(fonts::CODE)
            .style(style::text_color(color(p.text)))
            .wrapping(text::Wrapping::None),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);
    if let Some(turkish) = &item.turkish {
        content = content
            .push(Space::new().width(Fill))
            .push(small(app, turkish.as_str()));
    }
    button(container(content).height(Fill).align_y(Alignment::Center))
        .width(Fill)
        .height(Length::Fixed(ROW))
        .padding([0.0, m.space(2)])
        .style(style::row_button(app.theme, on))
        .on_press(Message::SuggestPick(index))
        .into()
}

/// The suggestions under a flowchart field, in one row.
pub fn field_row<'a>(app: &'a Kodevi, open: &'a InField) -> Element<'a, Message> {
    let m = metrics();
    let mut chips = row![].spacing(m.space(1)).align_y(Alignment::Center);
    for (index, item) in open.items.iter().enumerate() {
        let on = index == open.selected;
        chips = chips.push(
            button(
                text(item.name.as_str())
                    .size(m.ui_font_size - 1.0)
                    .font(fonts::CODE)
                    .wrapping(text::Wrapping::None),
            )
            .padding([m.space(1), m.space(2)])
            .style(style::card_button(app.theme, on))
            .on_press(Message::Flow(FlowMessage::FieldPick(index))),
        );
    }
    row![
        container(chips).width(Fill).clip(true),
        small(app, t!("oneri.tab"))
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .into()
}
