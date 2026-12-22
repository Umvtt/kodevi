//! The flowchart mode: a toolbar, the diagram on a canvas, and a side card
//! that explains and changes the picked symbol.
//!
//! ```text
//! +----------------------------------------------------+-------------+
//! | [Ana program] [asal_mi(sayi)]   Türkçe|Python ↶ ↷ − + ⤢ |        |
//! |                                                    |  side card  |
//! |                  the diagram                       |  (help, a   |
//! |                                                    |   form...)  |
//! +----------------------------------------------------+-------------+
//! ```

use std::cell::Cell;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

use iced::widget::canvas::{self, Cache, Canvas, Frame, Geometry, LineDash, Path, Stroke, Text};
use iced::widget::{
    Space, button, checkbox, column, container, row, scrollable, stack, text, text_input, tooltip,
};
use iced::{
    Alignment, Color, Element, Fill, Length, Pixels, Point, Rectangle, Renderer, Size, Theme,
    Vector, alignment, mouse,
};
use kodevi_akis::chart::{Diagram, Node, Role, Shape};
use kodevi_akis::edit::{Field, Invalid};
use kodevi_akis::label::NumberKind;
use kodevi_akis::layout::{CONNECTOR_RADIUS, Layout, Outline, SUBPROGRAM_BAR, Words, outline};
use kodevi_i18n::t;
use kodevi_theme::{Palette, ThemeKind};

use crate::app::{BottomTab, Kodevi, Message, StepView};
use crate::document::Document;
use crate::export::Format;
use crate::flow::{
    ExportField, ExportForm, FlowMessage, Form, FormKind, LoopKind, Mode, Pick, ZOOM_MAX, ZOOM_MIN,
};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

/// Width of the side card.
pub(crate) const SIDE_WIDTH: f32 = 320.0;
/// Size of the text in symbols at 100 %, matching the layout's metrics.
pub(crate) const TEXT_SIZE: f32 = 13.0;
/// Radius of a "+" button, in diagram units.
const SLOT_RADIUS: f32 = 10.0;

fn msg(message: FlowMessage) -> Message {
    Message::Flow(message)
}

pub fn view<'a>(app: &'a Kodevi, doc: &'a Document) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let canvas: Element<'a, Message> = match doc.flow.current() {
        Some((diagram, layout)) => {
            let picked_node = match app.flow.pick {
                Pick::Node(r) => r.find(diagram),
                _ => None,
            };
            let picked_slot = match app.flow.pick {
                Pick::Slot(s) => Some(s),
                _ => None,
            };
            let (zoom, pan) = doc.flow.transform();
            let stepping = app.step_here(doc);
            let active = stepping
                .and_then(|step| step_node(doc, diagram, step))
                .or_else(|| app.asking_node(doc));
            let finished = stepping.is_some_and(|s| s.finished);
            let chart = ChartView {
                layout,
                diagram,
                zoom,
                pan,
                picked_node,
                picked_slot,
                crash: app.crash_node(doc),
                marks: doc.flow.findings(),
                active,
                editable: !doc.flow.stale && stepping.is_none(),
                theme: app.theme,
                key: {
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    (
                        doc.id,
                        doc.editor.revision(),
                        doc.flow.diagram,
                        crate::flow::words_key(app.words),
                        zoom.to_bits(),
                        pan.x.to_bits(),
                        pan.y.to_bits(),
                    )
                        .hash(&mut h);
                    (
                        picked_node,
                        picked_slot,
                        app.crash_node(doc),
                        doc.flow.stale,
                        active,
                        finished,
                    )
                        .hash(&mut h);
                    app.theme.key().hash(&mut h);
                    h.finish()
                },
            };
            Canvas::new(chart).width(Fill).height(Fill).into()
        }
        None => Space::new().width(Fill).height(Fill).into(),
    };
    let canvas = container(crate::clip::clipped(stack![canvas, first_step(app, doc)]))
        .width(Fill)
        .height(Fill)
        .clip(true)
        .style(style::surface(color(p.editor), None, 0.0));
    let side = container(
        scrollable(container(side(app, doc)).padding(iced::Padding::ZERO.right(m.space(3))))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .height(Fill),
    )
    .width(Length::Fixed(SIDE_WIDTH))
    .height(Fill)
    .padding(iced::Padding::new(m.space(3)).right(m.space(1)))
    .style(style::surface(color(p.panel), None, 0.0));
    let divider = container(Space::new())
        .width(Length::Fixed(m.border))
        .height(Fill)
        .style(style::surface(color(p.border), None, 0.0));
    let body = row![canvas, zoom_strip(app, doc), divider, side].height(Fill);
    match functions(app, doc) {
        Some(picker) => column![picker, super::horizontal_line(color(p.border)), body].into(),
        None => body.into(),
    }
}

/// The row above the diagram that picks the main program or a function.
/// It shows only when the program has functions.
fn functions<'a>(app: &'a Kodevi, doc: &'a Document) -> Option<Element<'a, Message>> {
    let m = metrics();
    let p = style::palette(app.theme);
    if doc
        .flow
        .chart
        .as_ref()
        .is_none_or(|chart| chart.diagrams.len() < 2)
    {
        return None;
    }
    let mut tabs = row![].spacing(m.space(1)).align_y(Alignment::Center);
    if let Some(chart) = &doc.flow.chart {
        for (index, diagram) in chart.diagrams.iter().enumerate() {
            let active = index == doc.flow.diagram;
            let glyph = if diagram.function.is_some() {
                Icon::Braces
            } else {
                Icon::Workflow
            };
            let label = row![
                icon(
                    glyph,
                    m.icon_small - 2.0,
                    color(if active { p.accent_text } else { p.muted_text })
                ),
                text(diagram.title.as_str())
                    .size(m.ui_font_size)
                    .font(if active { fonts::UI_MEDIUM } else { fonts::UI })
                    .wrapping(text::Wrapping::None),
            ]
            .spacing(m.space(1))
            .align_y(Alignment::Center);
            tabs = tabs.push(
                button(label)
                    .padding([m.space(1), m.space(2)])
                    .style(style::tab_pill(app.theme, active))
                    .on_press(msg(FlowMessage::ShowDiagram(index))),
            );
        }
    }
    let tabs = scrollable(tabs)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::hidden(),
        ))
        .width(Fill);

    Some(
        container(tabs)
            .width(Fill)
            .padding([m.space(1), m.space(3)])
            .into(),
    )
}

/// Under an empty program's Başla → Bitir: a big "+ İlk adımı ekle", the
/// same as the small + between them.
/// An empty program (only Başla and Bitir) gets a big "+ İlk adımı ekle"
/// under the diagram, so nobody has to find the small slot on the arrow.
pub(crate) fn offers_first_step(app: &Kodevi, doc: &Document) -> bool {
    let empty = doc
        .flow
        .chart
        .as_ref()
        .is_some_and(|chart| chart.diagrams.len() == 1 && chart.diagrams[0].nodes.len() <= 2);
    empty
        && !doc.flow.stale
        && app.step_here(doc).is_none()
        && matches!(app.flow.pick, Pick::None)
        && doc
            .flow
            .current()
            .is_some_and(|(_, layout)| !layout.slots.is_empty())
}

fn first_step<'a>(app: &'a Kodevi, doc: &'a Document) -> Element<'a, Message> {
    const WIDTH: f32 = 240.0;
    let m = metrics();
    let p = style::palette(app.theme);
    if !offers_first_step(app, doc) {
        return Space::new().into();
    }
    let Some((_, layout)) = doc.flow.current() else {
        return Space::new().into();
    };
    let (zoom, pan) = doc.flow.transform();
    let x = (pan.x + layout.width / 2.0 * zoom - WIDTH / 2.0).max(m.space(4));
    let y = pan.y + layout.height * zoom + m.space(4);
    container(
        button(
            container(
                row![
                    icon(Icon::Plus, m.icon_small + 4.0, color(p.accent_text)),
                    text(t!("akis.ilk-adim"))
                        .size(m.ui_font_size + 2.0)
                        .font(fonts::UI_MEDIUM),
                ]
                .spacing(m.space(2))
                .align_y(Alignment::Center),
            )
            .center(Fill),
        )
        .width(Length::Fixed(WIDTH))
        .height(Length::Fixed(super::chrome::TARGET + m.space(3)))
        .padding(0)
        .style(style::button(app.theme, ButtonKind::Secondary))
        .on_press(msg(FlowMessage::Click(None, Some(0)))),
    )
    .padding(iced::Padding::ZERO.top(y.max(0.0)).left(x.max(0.0)))
    .into()
}

/// The slim strip at the diagram's right edge: undo and zoom. It sits beside
/// the drawing, never on top of it, so it can't cover a step (D-083). The
/// mouse wheel zooms too.
fn zoom_strip<'a>(app: &'a Kodevi, doc: &'a Document) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let (zoom, _) = doc.flow.transform();
    let percent = text(format!("{} %", (zoom * 100.0).round()))
        .size(m.ui_font_size - 1.0)
        .width(Length::Fixed(44.0))
        .align_x(Alignment::Center)
        .style(style::text_color(color(p.muted_text)));
    container(
        column![
            tool(
                app,
                Icon::Undo,
                t!("akis.geri-al"),
                doc.editor.can_undo().then(|| msg(FlowMessage::Undo))
            ),
            Space::new().height(m.space(2)),
            tool(
                app,
                Icon::Plus,
                t!("akis.yakinlastir"),
                (zoom < ZOOM_MAX - 0.01).then(|| msg(FlowMessage::ZoomIn))
            ),
            percent,
            tool(
                app,
                Icon::Minus,
                t!("akis.uzaklastir"),
                (zoom > ZOOM_MIN + 0.01).then(|| msg(FlowMessage::ZoomOut))
            ),
            tool(
                app,
                Icon::Maximize,
                t!("akis.sigdir"),
                Some(msg(FlowMessage::Fit))
            ),
        ]
        .spacing(m.space(1))
        .align_x(Alignment::Center),
    )
    .height(Fill)
    .padding([m.space(3), m.space(1)])
    .style(style::surface(color(p.editor), None, 0.0))
    .into()
}

fn tool<'a>(
    app: &'a Kodevi,
    glyph: Icon,
    hint: &'static str,
    message: Option<Message>,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let enabled = message.is_some();
    // An unavailable tool is dimmed like every other unavailable button:
    // half way from the text color to the canvas, so it stays visible in
    // Gece and still looks off in Yüksek Kontrast. Mixed by hand because
    // an icon's tint ignores see-through colors.
    let shade = if enabled {
        color(p.text)
    } else {
        let (text, canvas) = (color(p.text), color(p.editor));
        iced::Color::from_rgb(
            (text.r + canvas.r) / 2.0,
            (text.g + canvas.g) / 2.0,
            (text.b + canvas.b) / 2.0,
        )
    };
    let b = button(icon(glyph, m.icon_small, shade))
        .width(Length::Fixed(super::chrome::TARGET))
        .height(Length::Fixed(super::chrome::TARGET))
        .padding((super::chrome::TARGET - m.icon_small) / 2.0)
        .style(style::icon_button(app.theme))
        .on_press_maybe(message);
    tip(app.theme, b, hint)
}

fn tip<'a>(
    theme: ThemeKind,
    content: impl Into<Element<'a, Message>>,
    hint: &'a str,
) -> Element<'a, Message> {
    let m = metrics();
    tooltip(
        content,
        container(text(hint).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(theme)),
        tooltip::Position::Bottom,
    )
    .into()
}

// ---- The side card ---------------------------------------------------------

fn side<'a>(app: &'a Kodevi, doc: &'a Document) -> Element<'a, Message> {
    let m = metrics();
    let mut parts = column![].spacing(m.space(4));
    if let Some(step) = app.step_here(doc) {
        // While stepping the card is all there is: one thing to look at.
        let card = step_card(app, doc, step);
        return match &app.flow.export {
            Some(form) => parts.push(export_view(app, form)).push(card).into(),
            None => card,
        };
    }
    if let Some(node) = app.crash_node(doc)
        && let Some(crash) = &app.crash
    {
        let _ = node;
        parts = parts.push(notice_box(
            app,
            Icon::CircleAlert,
            style::palette(app.theme).error,
            t!("akis.durdu").to_string(),
            crash.card.title.clone(),
            t!("akis.hatayi-ac"),
            msg(FlowMessage::ShowCrash),
        ));
    }
    if let Some(note) = check_note(app, doc) {
        parts = parts.push(note);
    }
    if let Some(line) = doc.flow.broken {
        parts = parts.push(notice_box(
            app,
            Icon::CircleAlert,
            style::palette(app.theme).warning,
            t!("akis.bozuk-baslik").to_string(),
            t!("akis.bozuk", satir = line + 1),
            t!("akis.koda-git"),
            msg(FlowMessage::ShowLine(line)),
        ));
    }
    let body: Element<'a, Message> = if let Some(form) = &app.flow.export {
        export_view(app, form)
    } else if app.flow.ask_delete {
        ask_delete(app)
    } else if let Some(form) = &app.flow.form {
        form_view(app, form)
    } else if let (Some(index), Pick::Slot(_)) = (app.flow.template, app.flow.pick) {
        template_view(app, index)
    } else {
        match app.flow.pick {
            Pick::Slot(_) => chooser(app),
            Pick::Node(_) => match app.picked_node() {
                Some(node) => node_info(app, node),
                None => help(app, doc),
            },
            Pick::None => help(app, doc),
        }
    };
    parts.push(body).into()
}

/// Adım adım çalıştır: where the program is, its variables, and the
/// buttons to go on.
pub(crate) fn step_card<'a>(
    app: &'a Kodevi,
    doc: &'a Document,
    step: &'a StepView,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let title = if step.crashed {
        t!("adim.hata")
    } else if step.finished {
        t!("adim.bitti")
    } else {
        t!("adim.baslik")
    };
    // A crash shows in the error colour, like the error card.
    let (glyph, tint) = if step.crashed {
        (Icon::CircleAlert, p.error)
    } else {
        (Icon::StepForward, p.success)
    };
    let mut c = column![
        row![
            icon(glyph, m.icon_small, color(tint)),
            text(title)
                .size(m.ui_font_size + 2.0)
                .font(fonts::UI_SEMIBOLD)
                .width(Fill),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center),
    ]
    // A little tighter than other cards, so at 125 % the values fit
    // under the buttons (D-159).
    .spacing(m.space(1) + 2.0);
    let button_with = |glyph: Icon, label: &'a str, kind: ButtonKind, message: Option<Message>| {
        // The card's main button is outlined with an accent icon, so
        // Çalıştır stays the one filled button on the screen (D-084).
        let tint = match kind {
            ButtonKind::Primary => p.accent_text,
            _ => p.text,
        };
        let kind = ButtonKind::Secondary;
        button(
            container(
                row![
                    icon(glyph, m.icon_small + 2.0, color(tint)),
                    text(label).size(m.ui_font_size + 1.0)
                ]
                .spacing(m.space(2))
                .align_y(Alignment::Center),
            )
            .height(Fill)
            .align_y(Alignment::Center),
        )
        .height(Length::Fixed(super::chrome::TARGET))
        .padding([0.0, m.space(3)])
        .style(style::button(app.theme, kind))
        .on_press_maybe(message)
    };
    // Değişkenler with the link to İz tablosu, and the values.
    let variables = |mut c: iced::widget::Column<'a, Message>| {
        c = c.push(
            row![
                text(t!("adim.degiskenler"))
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM),
                Space::new().width(Fill),
                // 40 px tall like every other button (D-088).
                crate::view::chrome::tall_button(
                    app,
                    text(t!("adim.iz-tablosu"))
                        .size(m.ui_font_size)
                        .style(style::text_color(color(p.accent_text))),
                    ButtonKind::Ghost,
                )
                .padding([0.0, m.space(1)])
                .on_press(Message::SelectBottomTab(BottomTab::IzTablosu)),
            ]
            .align_y(Alignment::Center),
        );
        if step.variables.is_empty() {
            c = c.push(muted(app, t!("adim.degisken-yok")).width(Fill));
        }
        for variable in &step.variables {
            let changed = step.changed.contains(&variable.name);
            c = c.push(super::error_card::variable_line(app, variable, changed));
        }
        c
    };
    let framed = |c: iced::widget::Column<'a, Message>, border| {
        container(c)
            .padding(m.space(3))
            .width(Fill)
            .style(style::surface(
                color(p.editor),
                Some(color(border)),
                m.radius_panel,
            ))
            .into()
    };
    if step.crashed {
        // Stopped with an error: the values just before the failing line,
        // which the error cards send the student to look at (D-100).
        // The error's own name first, so the card says what went wrong
        // without a press on Hatayı açıkla (D-159).
        if let Some(crash) = &app.crash {
            c = c.push(
                text(crash.card.title.as_str())
                    .size(m.ui_font_size + 1.0)
                    .font(fonts::UI_MEDIUM)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .width(Fill),
            );
        }
        c = c.push(muted(app, t!("adim.hata-aciklama", satir = step.line + 1)).width(Fill));
        c = variables(c);
        if app.mode == Mode::Akis && app.crash.is_some() {
            c = c.push(
                button_with(
                    Icon::CircleAlert,
                    t!("akis.hatayi-ac"),
                    ButtonKind::Primary,
                    Some(msg(FlowMessage::ShowCrash)),
                )
                .width(Fill),
            );
        }
        c = c.push(
            row![
                button_with(
                    Icon::StepForward,
                    t!("adim.bastan"),
                    ButtonKind::Secondary,
                    Some(Message::Step)
                ),
                button_with(
                    Icon::Close,
                    t!("adim.kapat"),
                    ButtonKind::Secondary,
                    Some(Message::StepClose)
                ),
            ]
            .spacing(m.space(2)),
        );
        return framed(c, p.error);
    }
    if step.finished {
        c = c.push(muted(app, t!("adim.bitti-aciklama", sayi = step.count)).width(Fill));
        c = c.push(
            row![
                button_with(
                    Icon::StepForward,
                    t!("adim.bastan"),
                    ButtonKind::Primary,
                    Some(Message::Step)
                ),
                button_with(
                    Icon::Close,
                    t!("adim.kapat"),
                    ButtonKind::Secondary,
                    Some(Message::StepClose)
                ),
            ]
            .spacing(m.space(2)),
        );
        return c.into();
    }
    // In a loop, which time this line comes round (D-156).
    let place = if step.visit() > 1 {
        t!(
            "adim.konum-kez",
            adim = step.count,
            satir = step.line + 1,
            kez = step.visit()
        )
    } else {
        t!("adim.konum", adim = step.count, satir = step.line + 1)
    };
    c = c.push(muted(app, place));
    if step.function != "<module>" {
        c = c.push(muted(app, t!("adim.fonksiyonda", ad = step.function.as_str())).width(Fill));
    }
    // What runs next, in the words of the symbols.
    let node = doc
        .flow
        .chart
        .as_ref()
        .and_then(|chart| chart.node_at_line(step.line))
        .and_then(|(d, n)| doc.flow.chart.as_ref()?.diagrams.get(d)?.nodes.get(n));
    let line = (step.line < doc.editor.len_lines())
        .then(|| String::from(doc.editor.line(step.line)).trim().to_string())
        .filter(|line| !line.is_empty());
    let next = node
        .map(|node| match app.words {
            Words::Turkish => node.turkish.clone(),
            Words::Python => node.python.clone(),
        })
        // Kod mode keeps no chart; the line itself says the same, so the
        // student need not guess whether the lit line ran already (D-123).
        .or_else(|| line.clone());
    if step.waiting {
        if let Some(next) = next {
            // A condition or a loop's head is looked at, not run: say what
            // happens after it (D-142).
            let first = line.as_deref().and_then(|l| l.split_whitespace().next());
            let (label, note) = match (node.map(|n| n.shape), first) {
                (Some(Shape::Decision), _) => {
                    (t!("adim.siradaki-kosul"), Some(t!("adim.kosul-akis")))
                }
                (None, Some("if" | "elif" | "while")) => {
                    (t!("adim.siradaki-kosul"), Some(t!("adim.kosul-kod")))
                }
                (Some(Shape::Loop), _) | (None, Some("for")) => {
                    (t!("adim.siradaki-dongu"), Some(t!("adim.dongu-basi")))
                }
                _ => (t!("adim.siradaki"), None),
            };
            c = c.push(text(label).size(m.ui_font_size).font(fonts::UI_MEDIUM));
            c = c.push(code_box(app, &next));
            if let Some(note) = note {
                c = c.push(muted(app, note).width(Fill));
            }
        }
    } else if app.output.waiting {
        c = c.push(muted(app, t!("adim.girdi-bekliyor")).width(Fill));
    } else {
        c = c.push(muted(app, t!("adim.calisiyor")).width(Fill));
    }
    // One row of buttons: the main one with its words, the other two as
    // 40 px icons with their names on hover, so on a short window (1366×768
    // at 125 %) the values below still show without scrolling (D-158).
    let small = |glyph: Icon, hint: &'a str, message: Option<Message>| {
        let glyph: Element<'a, Message> = icon(glyph, m.icon_small + 2.0, color(p.text)).into();
        let press: Element<'a, Message> = super::chrome::square_button(glyph)
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press_maybe(message)
            .into();
        super::chrome::floating_tip(app, press, hint, tooltip::Position::Top)
    };
    c = c.push(
        row![
            button_with(
                Icon::StepForward,
                t!("adim.sonraki"),
                ButtonKind::Primary,
                step.waiting.then_some(Message::Step),
            )
            .width(Fill),
            small(
                Icon::FastForward,
                t!("adim.sonuna-kadar"),
                step.waiting.then_some(Message::StepContinue)
            ),
            small(Icon::Square, t!("adim.durdur"), Some(Message::Stop)),
        ]
        .spacing(m.space(2)),
    );
    c = variables(c);
    framed(c, p.success)
}

fn heading<'a>(app: &'a Kodevi, shape: Option<Shape>, title: String) -> Element<'a, Message> {
    let m = metrics();
    let mut r = row![].spacing(m.space(2)).align_y(Alignment::Center);
    if let Some(shape) = shape {
        r = r.push(shape_icon(app.theme, shape));
    }
    r.push(
        text(title)
            .size(m.title_font_size - 2.0)
            .font(fonts::UI_SEMIBOLD),
    )
    .into()
}

/// A 40 px button in the side card. The card's main one (`main`) has its
/// words in the accent colour; both are outlined, so Çalıştır at the top
/// stays the one filled button on the screen (D-084).
fn card_action<'a>(
    app: &Kodevi,
    label: impl text::IntoFragment<'a>,
    main: bool,
) -> iced::widget::Button<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut words = text(label).size(m.ui_font_size);
    if main {
        words = words
            .font(fonts::UI_SEMIBOLD)
            .style(style::text_color(color(p.accent_text)));
    }
    button(container(words).height(Fill).align_y(Alignment::Center))
        .height(Length::Fixed(super::chrome::TARGET))
        .padding([0.0, m.space(4)])
        .style(style::button(app.theme, ButtonKind::Secondary))
}

fn muted<'a>(app: &Kodevi, words: impl text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    let m = metrics();
    let p = style::palette(app.theme);
    text(words)
        .size(m.ui_font_size)
        .style(style::text_color(color(p.muted_text)))
}

/// A colored box with a title, a line and one button.
fn notice_box<'a>(
    app: &'a Kodevi,
    glyph: Icon,
    tint: kodevi_theme::Color,
    title: String,
    body: String,
    action: &'static str,
    message: Message,
) -> Element<'a, Message> {
    let m = metrics();
    let tint = color(tint);
    container(
        column![
            row![
                icon(glyph, m.icon_small, tint),
                text(title).size(m.ui_font_size).font(fonts::UI_SEMIBOLD),
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
            text(body).size(m.ui_font_size),
            super::chrome::text_button(app, action, ButtonKind::Secondary).on_press(message),
        ]
        .spacing(m.space(2)),
    )
    .padding(m.space(3))
    .width(Fill)
    .style(style::surface(
        Color { a: 0.10, ..tint },
        Some(Color { a: 0.6, ..tint }),
        m.radius_panel,
    ))
    .into()
}

/// Kontroller: the note on the picked symbol, or else the first note of the
/// diagram with a button to show its symbol.
fn check_note<'a>(app: &'a Kodevi, doc: &'a Document) -> Option<Element<'a, Message>> {
    if doc.flow.stale {
        return None;
    }
    let findings = doc.flow.findings();
    let (diagram, _) = doc.flow.current()?;
    let picked = match app.flow.pick {
        Pick::Node(r) => r.find(diagram),
        _ => None,
    };
    let (finding, message, action) = match picked {
        Some(node) => {
            let finding = findings.iter().find(|f| f.node == node)?;
            let line = diagram.nodes[node].target.as_ref()?.first;
            (
                finding,
                FlowMessage::ShowLine(line),
                t!("kontrol.kodda-goster"),
            )
        }
        None => {
            let finding = findings.first()?;
            (
                finding,
                FlowMessage::Click(Some(finding.node), None),
                t!("kontrol.goster"),
            )
        }
    };
    let mut body = finding.explain(&diagram.nodes, app.words);
    if picked.is_none() && findings.len() > 1 {
        body = format!("{body}\n{}", t!("kontrol.daha", sayi = findings.len() - 1));
    }
    Some(notice_box(
        app,
        Icon::CircleAlert,
        style::palette(app.theme).warning,
        finding.title(),
        body,
        action,
        msg(message),
    ))
}

/// Nothing picked: what to do here, and what the shapes mean.
fn help<'a>(app: &'a Kodevi, doc: &'a Document) -> Element<'a, Message> {
    let m = metrics();
    let empty = doc
        .flow
        .current()
        .is_some_and(|(d, _)| d.function.is_none() && d.nodes.iter().all(|n| n.target.is_none()));
    let mut tips = column![].spacing(m.space(2));
    if empty {
        tips = tips.push(
            text(t!("akis.bos"))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM),
        );
    }
    for hint in [
        t!("akis.yardim-1"),
        t!("akis.yardim-2"),
        t!("akis.yardim-3"),
    ] {
        tips = tips.push(
            row![
                text("•").size(m.ui_font_size),
                text(hint).size(m.ui_font_size).width(Fill)
            ]
            .spacing(m.space(2)),
        );
    }
    let mut legend = column![
        text(t!("akis.sekiller"))
            .size(m.ui_font_size)
            .font(fonts::UI_SEMIBOLD)
    ]
    .spacing(m.space(3));
    for (shape, name, about) in [
        (
            Shape::Terminal,
            t!("akis.sekil.baslabitir"),
            t!("akis.sekil.baslabitir-aciklama"),
        ),
        (
            Shape::Io,
            t!("akis.sekil.girdicikti"),
            t!("akis.sekil.girdicikti-aciklama"),
        ),
        (
            Shape::Process,
            t!("akis.sekil.islem"),
            t!("akis.sekil.islem-aciklama"),
        ),
        (
            Shape::Decision,
            t!("akis.sekil.karar"),
            t!("akis.sekil.karar-aciklama"),
        ),
        (
            Shape::Loop,
            t!("akis.sekil.dongu"),
            t!("akis.sekil.dongu-aciklama"),
        ),
        (
            Shape::Subprogram,
            t!("akis.sekil.altprogram"),
            t!("akis.sekil.altprogram-aciklama"),
        ),
    ] {
        legend = legend.push(
            row![
                shape_icon(app.theme, shape),
                column![
                    text(name).size(m.ui_font_size).font(fonts::UI_MEDIUM),
                    muted(app, about).width(Fill),
                ]
                .spacing(2)
                .width(Fill),
            ]
            .spacing(m.space(3))
            .align_y(Alignment::Center),
        );
    }
    column![
        heading(app, None, t!("akis.yardim-baslik").to_string()),
        tips,
        legend
    ]
    .spacing(m.space(4))
    .into()
}

/// A "+" was clicked: what kind of step to add.
fn chooser(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let mut list = column![].spacing(m.space(2));
    // Solving an exercise with the flowchart only: no Python symbol.
    let kinds = FormKind::ALL
        .into_iter()
        .filter(|kind| !(app.drawing_locked() && *kind == FormKind::Kod));
    for kind in kinds {
        let (shape, name, about) = kind_words(kind);
        list = list.push(
            button(
                row![
                    shape_icon(app.theme, shape),
                    column![
                        text(name).size(m.ui_font_size + 1.0).font(fonts::UI_MEDIUM),
                        muted(app, about),
                    ]
                    .spacing(2),
                ]
                .spacing(m.space(3))
                .align_y(Alignment::Center),
            )
            .width(Fill)
            .padding([m.space(2), m.space(3)])
            .style(style::card_button(app.theme, false))
            .on_press(msg(FlowMessage::Choose(kind))),
        );
    }
    // Hazır kalıplar: whole little programs, after the single steps.
    let mut templates = column![
        text(t!("kalip.baslik"))
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD),
        muted(app, t!("kalip.aciklama")),
    ]
    .spacing(m.space(2));
    for (index, template) in crate::templates::all().into_iter().enumerate() {
        templates = templates.push(
            button(
                column![
                    text(template.name)
                        .size(m.ui_font_size)
                        .font(fonts::UI_MEDIUM),
                    muted(app, template.about),
                ]
                .spacing(2),
            )
            .width(Fill)
            .padding([m.space(2), m.space(3)])
            .style(style::card_button(app.theme, false))
            .on_press(msg(FlowMessage::Template(index))),
        );
    }
    column![
        heading(app, None, t!("akis.ne-eklensin").to_string()),
        list,
        templates,
        super::chrome::text_button(app, t!("akis.vazgec"), ButtonKind::Secondary)
            .on_press(msg(FlowMessage::Cancel)),
    ]
    .spacing(m.space(4))
    .into()
}

/// A Hazır kalıp before it is added: what it does and its code.
fn template_view(app: &Kodevi, index: usize) -> Element<'_, Message> {
    let m = metrics();
    let Some(template) = crate::templates::all().into_iter().nth(index) else {
        return Space::new().into();
    };
    column![
        heading(app, None, template.name.to_string()),
        muted(app, template.about),
        text(t!("kalip.adimlar"))
            .size(m.ui_font_size)
            .font(fonts::UI_MEDIUM),
        code_box(app, &template_steps(&template.code, app.words)),
        column![
            text(t!("kalip.degistir"))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM),
            muted(app, template.change),
        ]
        .spacing(2),
        row![
            card_action(app, t!("kalip.ekle"), true).on_press(msg(FlowMessage::TemplateAdd)),
            card_action(app, t!("akis.vazgec"), false).on_press(msg(FlowMessage::Cancel)),
        ]
        .spacing(m.space(2)),
    ]
    .spacing(m.space(3))
    .into()
}

/// A template's steps as the diagram will say them, one per line,
/// indented as they nest.
fn template_steps(code: &str, words: Words) -> String {
    let chart = kodevi_akis::chart::chart(code);
    let Some(diagram) = chart.diagrams.first() else {
        return code.to_string();
    };
    diagram
        .nodes
        .iter()
        .filter_map(|node| {
            let target = node.target.as_ref()?;
            let label = match words {
                Words::Turkish => &node.turkish,
                Words::Python => &node.python,
            };
            Some(format!("{}{label}", "  ".repeat(target.indent.len() / 4)))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn kind_words(kind: FormKind) -> (Shape, &'static str, &'static str) {
    match kind {
        FormKind::Girdi => (
            Shape::Io,
            t!("akis.sekil.girdi"),
            t!("akis.sekil.girdi-aciklama"),
        ),
        FormKind::Cikti => (
            Shape::Io,
            t!("akis.sekil.cikti"),
            t!("akis.sekil.cikti-aciklama"),
        ),
        FormKind::Islem => (
            Shape::Process,
            t!("akis.sekil.islem"),
            t!("akis.sekil.islem-aciklama"),
        ),
        FormKind::Karar => (
            Shape::Decision,
            t!("akis.sekil.karar"),
            t!("akis.sekil.karar-aciklama"),
        ),
        FormKind::Dongu => (
            Shape::Loop,
            t!("akis.sekil.dongu"),
            t!("akis.sekil.dongu-aciklama"),
        ),
        FormKind::Kod => (
            Shape::Process,
            t!("akis.sekil.kod"),
            t!("akis.sekil.kod-aciklama"),
        ),
    }
}

fn role_words(role: Role) -> (&'static str, &'static str) {
    match role {
        Role::Start | Role::End | Role::Return | Role::Raise => (
            t!("akis.sekil.baslabitir"),
            t!("akis.sekil.baslabitir-aciklama"),
        ),
        Role::Input => (t!("akis.sekil.girdi"), t!("akis.sekil.girdi-aciklama")),
        Role::Output => (t!("akis.sekil.cikti"), t!("akis.sekil.cikti-aciklama")),
        Role::Process | Role::With | Role::Try => {
            (t!("akis.sekil.islem"), t!("akis.sekil.islem-aciklama"))
        }
        Role::If | Role::Elif | Role::Except | Role::Case | Role::While => {
            (t!("akis.sekil.karar"), t!("akis.sekil.karar-aciklama"))
        }
        Role::For => (t!("akis.sekil.dongu"), t!("akis.sekil.dongu-aciklama")),
        Role::Call => (
            t!("akis.sekil.altprogram"),
            t!("akis.sekil.altprogram-aciklama"),
        ),
        Role::Break | Role::Continue => (t!("akis.sekil.atla"), t!("akis.sekil.atla-aciklama")),
    }
}

/// A picked symbol that cannot be changed here (Başla, Bitir, a line
/// shared with other code, or code with a syntax problem).
fn node_info<'a>(app: &'a Kodevi, node: &'a Node) -> Element<'a, Message> {
    let m = metrics();
    let (name, about) = role_words(node.role);
    let hidden = app.drawing_locked();
    let mut parts = column![
        heading(app, Some(node.shape), name.to_string()),
        muted(app, about),
    ]
    .spacing(m.space(3));
    if !hidden {
        parts = parts.push(code_box(app, &node.python));
    }
    if node.target.is_some() && !hidden {
        parts = parts.push(muted(app, t!("akis.kodda-degistir")));
        parts = parts.push(secondary(
            app,
            Icon::Code,
            t!("akis.kodda-goster"),
            msg(FlowMessage::ShowInCode),
        ));
    }
    if node.calls.is_some() {
        parts = parts.push(muted(app, t!("akis.alt-program-ac")));
    }
    parts.into()
}

/// In Sunum modu the step card's code and values are read from the back
/// of the class, so they grow like the output (D-148).
pub(crate) fn presenting_size(app: &Kodevi) -> f32 {
    if app.presenting.is_some() {
        PRESENTING_CARD_SIZE
    } else {
        metrics().ui_font_size
    }
}

const PRESENTING_CARD_SIZE: f32 = 18.0;

fn code_box<'a>(app: &Kodevi, code: &str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        text(code.to_string())
            .font(fonts::CODE)
            .size(presenting_size(app))
            .style(style::text_color(color(p.text))),
    )
    .width(Fill)
    .padding([m.space(2), m.space(3)])
    .style(style::surface(
        color(p.editor),
        Some(color(p.border)),
        m.radius_small,
    ))
    .into()
}

fn secondary<'a>(
    app: &Kodevi,
    glyph: Icon,
    label: &'a str,
    message: Message,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    button(
        container(
            row![
                icon(glyph, m.icon_small, color(p.text)),
                text(label).size(m.ui_font_size)
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
        )
        .height(Fill)
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed(super::chrome::TARGET))
    .padding([0.0, m.space(3)])
    .style(style::button(app.theme, ButtonKind::Secondary))
    .on_press(message)
    .into()
}

fn ask_delete(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    column![
        heading(app, None, t!("akis.sil-baslik").to_string()),
        text(t!("akis.sil-soru")).size(m.ui_font_size),
        row![
            card_action(app, t!("akis.sil"), true).on_press(msg(FlowMessage::DeleteConfirmed)),
            card_action(app, t!("akis.vazgec"), false).on_press(msg(FlowMessage::Cancel)),
        ]
        .spacing(m.space(2)),
    ]
    .spacing(m.space(3))
    .into()
}

/// The Dışa aktar card: format, the optional header, and Kaydet.
fn export_view<'a>(app: &'a Kodevi, form: &'a ExportForm) -> Element<'a, Message> {
    let m = metrics();
    let about = match form.format {
        Format::Png => t!("disa-aktar.png-aciklama"),
        Format::Pdf => t!("disa-aktar.pdf-aciklama"),
        Format::Svg => t!("disa-aktar.svg-aciklama"),
    };
    let mut c = column![
        heading(app, None, t!("disa-aktar.baslik").to_string()),
        muted(app, t!("disa-aktar.aciklama")).width(Fill),
        choices(
            app,
            vec![
                (t!("disa-aktar.png"), Format::Png),
                (t!("disa-aktar.pdf"), Format::Pdf),
                (t!("disa-aktar.svg"), Format::Svg),
            ],
            form.format,
            |f| msg(FlowMessage::ExportFormat(f)),
        ),
        muted(app, about).size(m.ui_font_size - 1.0).width(Fill),
    ]
    .spacing(m.space(2) + 2.0);
    if form.format == Format::Png {
        use crate::export::PngSize;
        c = c.push(
            row![
                text(t!("disa-aktar.boyut"))
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM),
                choices(
                    app,
                    vec![
                        (t!("disa-aktar.boyut-normal"), PngSize::Normal),
                        (t!("disa-aktar.boyut-buyuk"), PngSize::Buyuk),
                    ],
                    form.png.size,
                    |s| msg(FlowMessage::ExportPngSize(s)),
                ),
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
        );
        c = c.push(
            checkbox(form.png.transparent)
                .label(t!("disa-aktar.saydam"))
                .size(m.ui_font_size + 2.0)
                .text_size(m.ui_font_size)
                .style(style::checkbox(app.theme))
                .on_toggle(|on| msg(FlowMessage::ExportTransparent(on))),
        );
    }
    c = c.push(
        checkbox(form.with_header)
            .label(t!("disa-aktar.ust-bilgi"))
            .size(m.ui_font_size + 2.0)
            .text_size(m.ui_font_size)
            .style(style::checkbox(app.theme))
            .on_toggle(|on| msg(FlowMessage::ExportHeader(on))),
    );
    if form.with_header {
        let h = &form.header;
        c = c.push(export_field(
            app,
            t!("disa-aktar.alan-baslik"),
            ExportField::Title,
            &h.title,
        ));
        c = c.push(export_field(
            app,
            t!("disa-aktar.alan-ad"),
            ExportField::Name,
            &h.name,
        ));
        c = c.push(
            row![
                export_field(
                    app,
                    t!("disa-aktar.alan-sinif"),
                    ExportField::Class,
                    &h.class
                ),
                export_field(
                    app,
                    t!("disa-aktar.alan-no"),
                    ExportField::Number,
                    &h.number
                ),
                export_field(app, t!("disa-aktar.alan-tarih"), ExportField::Date, &h.date),
            ]
            .spacing(m.space(2)),
        );
        c = c.push(
            muted(app, t!("disa-aktar.gizlilik"))
                .size(m.ui_font_size - 1.0)
                .width(Fill),
        );
    }
    let save = card_action(
        app,
        if form.busy {
            t!("disa-aktar.kaydediliyor")
        } else {
            t!("disa-aktar.kaydet")
        },
        true,
    )
    .on_press_maybe((!form.busy).then(|| msg(FlowMessage::ExportSave)));
    let copy = card_action(app, t!("disa-aktar.kopyala"), false)
        .on_press_maybe((!form.busy).then(|| msg(FlowMessage::ExportCopy)));
    c.push(
        row![
            save,
            tooltip(
                copy,
                container(text(t!("disa-aktar.kopyala-ipucu")).size(m.ui_font_size))
                    .padding([m.space(1), m.space(2)])
                    .max_width(260)
                    .style(style::floating(app.theme)),
                tooltip::Position::Top,
            ),
            card_action(app, t!("akis.vazgec"), false).on_press(msg(FlowMessage::Cancel)),
        ]
        .spacing(m.space(2)),
    )
    .into()
}

/// A labelled text field of the Dışa aktar card.
fn export_field<'a>(
    app: &'a Kodevi,
    label: &'static str,
    which: ExportField,
    value: &'a str,
) -> Element<'a, Message> {
    let m = metrics();
    column![
        text(label).size(m.ui_font_size).font(fonts::UI_MEDIUM),
        text_input("", value)
            .on_input(move |v| msg(FlowMessage::ExportEdit(which, v)))
            .on_submit(msg(FlowMessage::ExportSave))
            .size(m.ui_font_size + 1.0)
            .padding([m.space(1) + 2.0, m.space(2)])
            .style(style::search_field(app.theme)),
    ]
    .spacing(m.space(1))
    .into()
}

/// The text field of a form, to put its cursor after a picked suggestion.
pub(crate) fn field_id(field: Field) -> iced::widget::Id {
    iced::widget::Id::from(format!("akis-alan-{field:?}"))
}

/// A labelled text field.
fn field<'a>(
    app: &'a Kodevi,
    label: &'static str,
    hint: Option<&'static str>,
    which: Field,
    value: &'a str,
    code: bool,
) -> Element<'a, Message> {
    let m = metrics();
    let input = text_input("", value)
        .id(field_id(which))
        .on_input(move |v| msg(FlowMessage::Edit(which, v)))
        .on_submit(msg(FlowMessage::Apply))
        .font(if code { fonts::CODE } else { fonts::UI })
        .size(m.ui_font_size + 1.0)
        .padding([m.space(1) + 2.0, m.space(2)])
        .style(style::search_field(app.theme));
    let mut c = column![
        text(label).size(m.ui_font_size).font(fonts::UI_MEDIUM),
        input
    ]
    .spacing(m.space(1));
    // Suggestions take the hint's place while there are some.
    if let Some(open) = app.suggesting.field.as_ref().filter(|o| o.field == which) {
        c = c.push(super::suggest::field_row(app, open));
    } else if let Some(hint) = hint {
        c = c.push(muted(app, hint).size(m.ui_font_size - 1.0));
    }
    c.into()
}

/// A row of choices, one of them active.
fn choices<'a, T: Copy + PartialEq + 'a>(
    app: &'a Kodevi,
    options: Vec<(&'static str, T)>,
    current: T,
    make: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut r = row![].spacing(2);
    for (label, value) in options {
        let active = value == current;
        r = r.push(
            button(
                text(label)
                    .size(m.ui_font_size)
                    .font(if active { fonts::UI_MEDIUM } else { fonts::UI })
                    .width(Fill)
                    .align_x(Alignment::Center),
            )
            .width(Fill)
            .padding([m.space(1), m.space(1)])
            .style(style::tab_pill(app.theme, active))
            .on_press(make(value)),
        );
    }
    container(r)
        .padding(2)
        .width(Fill)
        .style(style::surface(color(p.background), None, m.radius_panel))
        .into()
}

fn form_view<'a>(app: &'a Kodevi, form: &'a Form) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let (shape, name, about) = kind_words(form.kind);
    let node = app.picked_node();
    let shape = node.map_or(shape, |n| {
        if form.kind == FormKind::Kod {
            n.shape
        } else {
            shape
        }
    });
    let title = if form.editing {
        node.map_or(name, |n| role_words(n.role).0).to_string()
    } else {
        t!("akis.yeni", ad = name)
    };
    let mut parts =
        column![heading(app, Some(shape), title), muted(app, about)].spacing(m.space(3));

    match form.kind {
        FormKind::Girdi => {
            parts = parts
                .push(field(
                    app,
                    t!("akis.alan.degisken"),
                    Some(t!("akis.alan.degisken-ipucu")),
                    Field::Var,
                    &form.var,
                    true,
                ))
                .push(field(
                    app,
                    t!("akis.alan.soru"),
                    Some(t!("akis.alan.soru-ipucu")),
                    Field::Question,
                    &form.question,
                    false,
                ))
                .push(
                    text(t!("akis.alan.tur"))
                        .size(m.ui_font_size)
                        .font(fonts::UI_MEDIUM),
                )
                .push(choices(
                    app,
                    vec![
                        (t!("akis.alan.tur-yazi"), None),
                        (t!("akis.alan.tur-tam"), Some(NumberKind::Int)),
                        (t!("akis.alan.tur-ondalik"), Some(NumberKind::Float)),
                    ],
                    form.number,
                    |n| msg(FlowMessage::SetNumber(n)),
                ));
        }
        FormKind::Cikti => {
            parts = parts
                .push(field(
                    app,
                    t!("akis.alan.yazi"),
                    Some(t!("akis.alan.yazi-ipucu")),
                    Field::Words,
                    &form.words,
                    false,
                ))
                .push(field(
                    app,
                    t!("akis.alan.deger"),
                    Some(t!("akis.alan.deger-ipucu")),
                    Field::Value,
                    &form.value,
                    true,
                ));
        }
        FormKind::Islem => {
            parts = parts
                .push(field(
                    app,
                    t!("akis.alan.degisken"),
                    Some(t!("akis.alan.degisken-ipucu")),
                    Field::Var,
                    &form.var,
                    true,
                ))
                .push(field(
                    app,
                    t!("akis.alan.yeni-deger"),
                    Some(t!("akis.alan.yeni-deger-ipucu")),
                    Field::Value,
                    &form.value,
                    true,
                ));
        }
        FormKind::Karar => {
            parts = parts.push(field(
                app,
                t!("akis.alan.kosul"),
                Some(t!("akis.alan.kosul-ipucu-karar")),
                Field::Cond,
                &form.cond,
                true,
            ));
        }
        FormKind::Dongu => {
            // A `while` stays a `while` and a `for` a `for` when changed:
            // the other kind needs a different body.
            let editing_kind = node.map(|n| n.role);
            let mut options = vec![];
            if editing_kind != Some(Role::While) {
                options.push((t!("akis.alan.dongu-sayarak"), LoopKind::Sayarak));
            }
            if editing_kind != Some(Role::For) {
                options.push((t!("akis.alan.dongu-kosullu"), LoopKind::Kosullu));
            }
            if editing_kind != Some(Role::While) {
                options.push((t!("akis.alan.dongu-her"), LoopKind::Her));
            }
            if options.len() > 1 {
                parts = parts.push(choices(app, options, form.loop_kind, |k| {
                    msg(FlowMessage::SetLoop(k))
                }));
            }
            match form.loop_kind {
                LoopKind::Sayarak => {
                    parts = parts
                        .push(field(
                            app,
                            t!("akis.alan.sayac"),
                            None,
                            Field::Var,
                            &form.var,
                            true,
                        ))
                        .push(
                            row![
                                field(
                                    app,
                                    t!("akis.alan.baslangic"),
                                    None,
                                    Field::From,
                                    &form.from,
                                    true
                                ),
                                field(app, t!("akis.alan.bitis"), None, Field::To, &form.to, true),
                            ]
                            .spacing(m.space(2)),
                        )
                        .push(muted(app, t!("akis.alan.bitis-ipucu")).size(m.ui_font_size - 1.0));
                }
                LoopKind::Kosullu => {
                    parts = parts.push(field(
                        app,
                        t!("akis.alan.kosul"),
                        Some(t!("akis.alan.kosul-ipucu-dongu")),
                        Field::Cond,
                        &form.cond,
                        true,
                    ));
                }
                LoopKind::Her => {
                    parts = parts
                        .push(field(
                            app,
                            t!("akis.alan.degisken"),
                            None,
                            Field::Var,
                            &form.var,
                            true,
                        ))
                        .push(field(
                            app,
                            t!("akis.alan.liste"),
                            Some(t!("akis.alan.liste-ipucu")),
                            Field::Items,
                            &form.items,
                            true,
                        ));
                }
            }
        }
        FormKind::Kod => {
            parts = parts.push(field(
                app,
                t!("akis.alan.satir"),
                Some(t!("akis.alan.satir-ipucu")),
                Field::Line,
                &form.line,
                true,
            ));
        }
    }

    if let Some(invalid) = form.error {
        parts = parts.push(
            text(invalid_words(invalid))
                .size(m.ui_font_size)
                .style(style::text_color(color(p.error))),
        );
    }
    let hidden = app.drawing_locked();
    let apply = if form.editing {
        t!("akis.degistir")
    } else {
        t!("akis.ekle")
    };
    parts = parts.push(
        row![
            card_action(app, apply, true).on_press(msg(FlowMessage::Apply)),
            card_action(app, t!("akis.vazgec"), false).on_press(msg(FlowMessage::Cancel)),
        ]
        .spacing(m.space(2)),
    );
    if form.editing {
        let mut more = column![].spacing(m.space(2));
        let actions = row![secondary(
            app,
            Icon::Trash,
            t!("akis.sil"),
            msg(FlowMessage::Delete)
        )]
        .spacing(m.space(2));
        more = more.push(actions);
        if !hidden
            && form.kind != FormKind::Kod
            && !node.is_some_and(|n| n.target.as_ref().is_some_and(|t| t.kind.is_compound()))
        {
            more = more.push(
                button(text(t!("akis.python-duzenle")).size(m.ui_font_size))
                    .padding([m.space(1), 0.0])
                    .style(style::button(app.theme, ButtonKind::Ghost))
                    .on_press(msg(FlowMessage::Choose(FormKind::Kod))),
            );
        }
        parts = parts.push(Space::new().height(m.space(1))).push(more);
    }
    parts.into()
}

fn invalid_words(invalid: Invalid) -> String {
    let name = |field: Field| match field {
        Field::Var => t!("akis.alan.degisken"),
        Field::Question => t!("akis.alan.soru"),
        Field::Words => t!("akis.alan.yazi"),
        Field::Value => t!("akis.alan.deger"),
        Field::Cond => t!("akis.alan.kosul"),
        Field::From => t!("akis.alan.baslangic"),
        Field::To => t!("akis.alan.bitis"),
        Field::Items => t!("akis.alan.liste"),
        Field::Line => t!("akis.alan.satir"),
    };
    match invalid {
        Invalid::Name(f) => t!("akis.hata-ad", alan = name(f)),
        Invalid::Empty(f) => t!("akis.hata-bos", alan = name(f)),
        Invalid::Unbalanced(f) => t!("akis.hata-parantez", alan = name(f)),
        Invalid::SingleEquals(f) => t!("akis.hata-tek-esittir", alan = name(f)),
        Invalid::TurkishWord(f, turkish, python) => t!(
            "akis.hata-turkce-kelime",
            alan = name(f),
            kelime = turkish,
            python = python
        ),
    }
}

// ---- The canvas ------------------------------------------------------------

/// Colors of a symbol: its line and its soft fill.
pub(crate) fn shape_tint(p: &Palette, shape: Shape) -> Color {
    color(match shape {
        Shape::Terminal => p.success,
        Shape::Io => p.info,
        Shape::Decision => p.warning,
        Shape::Loop => p.accent,
        Shape::Subprogram => p.syntax.function,
        Shape::Process | Shape::Jump => p.muted_text,
    })
}

/// The outline of a symbol in a rectangle.
pub(crate) fn shape_path(shape: Shape, x: f32, y: f32, w: f32, h: f32, scale: f32) -> Path {
    match outline(shape, x, y, w, h, scale) {
        Outline::Rounded { radius } => {
            Path::rounded_rectangle(Point::new(x, y), Size::new(w, h), radius.into())
        }
        Outline::Polygon(points) => Path::new(|b| {
            b.move_to(Point::new(points[0].0, points[0].1));
            for &(px, py) in &points[1..] {
                b.line_to(Point::new(px, py));
            }
            b.close();
        }),
    }
}

/// Draws one symbol's outline and fill (and a subprogram's side bars).
pub(crate) fn paint_shape(
    frame: &mut Frame,
    p: &Palette,
    shape: Shape,
    r: Rectangle,
    scale: f32,
    outline: Option<(Color, f32)>,
) {
    let tint = shape_tint(p, shape);
    let path = shape_path(shape, r.x, r.y, r.width, r.height, scale);
    frame.fill(&path, color(p.editor));
    frame.fill(
        &path,
        Color {
            a: kodevi_theme::SHAPE_FILL_ALPHA,
            ..tint
        },
    );
    let (line, width) = outline.unwrap_or((tint, (1.5 * scale).max(1.0)));
    frame.stroke(&path, Stroke::default().with_color(line).with_width(width));
    if shape == Shape::Subprogram {
        let inset = SUBPROGRAM_BAR * scale;
        for bx in [r.x + inset, r.x + r.width - inset] {
            let bar = Path::line(Point::new(bx, r.y), Point::new(bx, r.y + r.height));
            frame.stroke(
                &bar,
                Stroke::default()
                    .with_color(tint)
                    .with_width((1.5 * scale).max(1.0)),
            );
        }
    }
}

/// A small picture of a shape, for the side card.
fn shape_icon<'a>(theme: ThemeKind, shape: Shape) -> Element<'a, Message> {
    Canvas::new(ShapeIcon { shape, theme })
        .width(Length::Fixed(34.0))
        .height(Length::Fixed(22.0))
        .into()
}

struct ShapeIcon {
    shape: Shape,
    theme: ThemeKind,
}

impl canvas::Program<Message> for ShapeIcon {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let p = style::palette(self.theme);
        let mut frame = Frame::new(renderer, bounds.size());
        let r = Rectangle::new(
            Point::new(1.5, 2.5),
            Size::new(bounds.width - 3.0, bounds.height - 5.0),
        );
        paint_shape(&mut frame, p, self.shape, r, 0.5, None);
        vec![frame.into_geometry()]
    }
}

/// What is under the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Hit {
    #[default]
    Nothing,
    Node(usize),
    Slot(usize),
}

#[derive(Default)]
struct CanvasState {
    cache: Cache,
    key: Cell<u64>,
    size: Size,
    hover: Hit,
    drag: Option<Drag>,
    last_click: Option<(Instant, usize)>,
    modifiers: iced::keyboard::Modifiers,
}

struct Drag {
    start: Point,
    pan: Vector,
    moved: bool,
    left: bool,
}

struct ChartView<'a> {
    layout: &'a Layout,
    diagram: &'a Diagram,
    zoom: f32,
    pan: Vector,
    picked_node: Option<usize>,
    picked_slot: Option<usize>,
    crash: Option<usize>,
    /// Kontroller: symbols with a note get a quiet badge.
    marks: &'a [kodevi_akis::check::Finding],
    /// Adım adım çalıştır: the symbol about to run, lit (Bitir once the
    /// program ended). Also the symbol whose `input()` the program waits on.
    active: Option<usize>,
    editable: bool,
    theme: ThemeKind,
    key: u64,
}

impl ChartView<'_> {
    fn to_screen(&self, x: f32, y: f32) -> Point {
        Point::new(self.pan.x + x * self.zoom, self.pan.y + y * self.zoom)
    }

    fn hit(&self, at: Point) -> Hit {
        let x = (at.x - self.pan.x) / self.zoom;
        let y = (at.y - self.pan.y) / self.zoom;
        if self.editable
            && let Some(slot) = self.layout.slot_at(x, y, SLOT_RADIUS + 2.0)
        {
            return Hit::Slot(slot);
        }
        match self.layout.node_at(x, y) {
            Some(n) => Hit::Node(n),
            None => Hit::Nothing,
        }
    }

    fn paint(&self, frame: &mut Frame, bounds: Size) {
        let p = style::palette(self.theme);
        let z = self.zoom;
        let line_width = (1.5 * z).max(1.0);
        let wire_color = color(p.muted_text);
        let visible = Rectangle::new(Point::ORIGIN, bounds).expand(40.0);

        for wire in &self.layout.wires {
            let points: Vec<Point> = wire
                .points
                .iter()
                .map(|&(x, y)| self.to_screen(x, y))
                .collect();
            if points.len() < 2 {
                continue;
            }
            let path = Path::new(|b| {
                b.move_to(points[0]);
                for point in &points[1..] {
                    b.line_to(*point);
                }
            });
            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(wire_color)
                    .with_width(line_width),
            );
            if wire.arrow {
                let tip = points[points.len() - 1];
                let from = points[points.len() - 2];
                let d = Vector::new(tip.x - from.x, tip.y - from.y);
                let len = (d.x * d.x + d.y * d.y).sqrt().max(0.001);
                let (ux, uy) = (d.x / len, d.y / len);
                let size = 7.0 * z.max(0.6);
                let back = Point::new(tip.x - ux * size, tip.y - uy * size);
                let head = Path::new(|b| {
                    b.move_to(tip);
                    b.line_to(Point::new(
                        back.x - uy * size * 0.55,
                        back.y + ux * size * 0.55,
                    ));
                    b.line_to(Point::new(
                        back.x + uy * size * 0.55,
                        back.y - ux * size * 0.55,
                    ));
                    b.close();
                });
                frame.fill(&head, wire_color);
            }
        }
        for &(x, y) in &self.layout.dots {
            frame.fill(
                &Path::circle(self.to_screen(x, y), (3.0 * z).max(2.0)),
                wire_color,
            );
        }
        for label in &self.layout.labels {
            let at = self.to_screen(label.x, label.y);
            if at.y < 0.0 || at.y + 14.0 * z > bounds.height {
                continue;
            }
            let tint = if label.text == t!("diyagram.evet") {
                color(p.success)
            } else if label.text == t!("diyagram.hayir") {
                color(p.error)
            } else {
                color(p.muted_text)
            };
            frame.fill_text(Text {
                content: label.text.to_string(),
                position: self.to_screen(label.x, label.y),
                color: tint,
                size: Pixels(12.0 * z),
                font: fonts::UI_MEDIUM,
                ..Text::default()
            });
        }

        // Açıklama notes: the `#` comment in an open bracket, joined to its
        // symbol by a dashed line.
        for note in &self.layout.notes {
            let r = Rectangle::new(
                self.to_screen(note.x, note.y),
                Size::new(note.w * z, note.h * z),
            );
            if !r.intersects(&visible) {
                continue;
            }
            let [a, b] = note.link;
            let (a, b) = (self.to_screen(a.0, a.1), self.to_screen(b.0, b.1));
            frame.stroke(
                &Path::line(a, b),
                Stroke {
                    line_dash: LineDash {
                        segments: &[4.0 * z, 3.0 * z],
                        offset: 0,
                    },
                    ..Stroke::default()
                        .with_color(wire_color)
                        .with_width(line_width * 0.8)
                },
            );
            let bracket = note.bracket().map(|(x, y)| self.to_screen(x, y));
            frame.stroke(
                &Path::new(|p| {
                    p.move_to(bracket[0]);
                    for point in &bracket[1..] {
                        p.line_to(*point);
                    }
                }),
                Stroke::default()
                    .with_color(wire_color)
                    .with_width(line_width),
            );
            for (line, x, y) in note.line_starts(18.0) {
                let at = self.to_screen(x, y);
                if at.y - 9.0 * z < 0.0 || at.y + 9.0 * z > bounds.height {
                    continue;
                }
                frame.fill_text(Text {
                    content: line.to_string(),
                    position: at,
                    color: color(p.muted_text),
                    size: Pixels(TEXT_SIZE * z),
                    font: fonts::CODE,
                    align_y: alignment::Vertical::Center,
                    shaping: iced::widget::text::Shaping::Advanced,
                    ..Text::default()
                });
            }
        }

        for b in &self.layout.boxes {
            let top_left = self.to_screen(b.x, b.y);
            let r = Rectangle::new(top_left, Size::new(b.w * z, b.h * z));
            if !r.intersects(&visible) {
                continue;
            }
            let node = &self.diagram.nodes[b.node];
            let picked = self.picked_node == Some(b.node);
            let crashed = self.crash == Some(b.node);
            if picked {
                let halo = shape_path(node.shape, r.x, r.y, r.width, r.height, z);
                frame.stroke(
                    &halo,
                    Stroke::default()
                        .with_color(Color {
                            a: 0.35,
                            ..color(p.accent)
                        })
                        .with_width(7.0 * z.max(0.6)),
                );
            }
            let active = self.active == Some(b.node);
            if active {
                let glow = shape_path(node.shape, r.x, r.y, r.width, r.height, z);
                frame.stroke(
                    &glow,
                    Stroke::default()
                        .with_color(Color {
                            a: 0.4,
                            ..color(p.success)
                        })
                        .with_width(9.0 * z.max(0.6)),
                );
            }
            let outline = if crashed {
                Some((color(p.error), 2.5 * z.max(0.6)))
            } else if active {
                Some((color(p.success), 3.0 * z.max(0.6)))
            } else if picked {
                Some((color(p.accent), 2.5 * z.max(0.6)))
            } else {
                None
            };
            paint_shape(frame, p, node.shape, r, z, outline);
            if active {
                let path = shape_path(node.shape, r.x, r.y, r.width, r.height, z);
                frame.fill(
                    &path,
                    Color {
                        a: kodevi_theme::STEP_FILL_ALPHA,
                        ..color(p.success)
                    },
                );
                // A ▶ on the left: "the program is here".
                let size = 9.0 * z.max(0.7);
                let tip = Point::new(r.x - 6.0 * z, r.y + r.height / 2.0);
                let marker = Path::new(|b| {
                    b.move_to(tip);
                    b.line_to(Point::new(tip.x - size * 1.3, tip.y - size));
                    b.line_to(Point::new(tip.x - size * 1.3, tip.y + size));
                    b.close();
                });
                frame.fill(&marker, color(p.success));
            }
            if !crashed && self.marks.iter().any(|f| f.node == b.node) {
                // A note, not an error: an amber "?" on the corner.
                let badge = Point::new(r.x + r.width - 2.0 * z, r.y + 2.0 * z);
                frame.fill(&Path::circle(badge, 9.0 * z), color(p.warning));
                frame.fill_text(Text {
                    content: "?".into(),
                    position: badge,
                    color: color(p.background),
                    size: Pixels(13.0 * z),
                    font: fonts::UI_SEMIBOLD,
                    align_x: text::Alignment::Center,
                    align_y: alignment::Vertical::Center,
                    ..Text::default()
                });
            }
            if crashed {
                let path = shape_path(node.shape, r.x, r.y, r.width, r.height, z);
                frame.fill(
                    &path,
                    Color {
                        a: kodevi_theme::CRASH_FILL_ALPHA,
                        ..color(p.error)
                    },
                );
                let badge = Point::new(r.x + r.width - 2.0 * z, r.y + 2.0 * z);
                frame.fill(&Path::circle(badge, 9.0 * z), color(p.error));
                frame.fill_text(Text {
                    content: "!".into(),
                    position: badge,
                    color: color(p.on_accent),
                    size: Pixels(13.0 * z),
                    font: fonts::UI_SEMIBOLD,
                    align_x: text::Alignment::Center,
                    align_y: alignment::Vertical::Center,
                    ..Text::default()
                });
            }
            // The text, centered, the note under it in a quieter color.
            let line_h = 18.0 * z;
            let total = (b.lines.len() + b.note.len()) as f32 * line_h;
            let mut y = r.y + r.height / 2.0 - total / 2.0 + line_h / 2.0;
            let cx = r.x + r.width / 2.0;
            for (i, line) in b.lines.iter().chain(&b.note).enumerate() {
                let is_note = i >= b.lines.len();
                // Text is not clipped to the canvas: leave out lines that
                // would spill over its edges.
                if y - line_h / 2.0 < 0.0 || y + line_h / 2.0 > bounds.height {
                    y += line_h;
                    continue;
                }
                frame.fill_text(Text {
                    content: line.clone(),
                    position: Point::new(cx, y),
                    // On a lit or marked symbol the quieter color is too
                    // faint (kodevi-theme's contrast check).
                    color: color(if is_note && !active && !crashed {
                        p.muted_text
                    } else {
                        p.text
                    }),
                    size: Pixels(TEXT_SIZE * z),
                    font: fonts::CODE,
                    align_x: text::Alignment::Center,
                    align_y: alignment::Vertical::Center,
                    shaping: iced::widget::text::Shaping::Advanced,
                    ..Text::default()
                });
                y += line_h;
            }
        }

        // Bağlantı circles where a diagram split over pages goes on.
        for c in &self.layout.connectors {
            let center = self.to_screen(c.x, c.y);
            let circle = Path::circle(center, CONNECTOR_RADIUS * z);
            frame.fill(&circle, color(p.editor));
            frame.stroke(
                &circle,
                Stroke::default()
                    .with_color(wire_color)
                    .with_width(line_width),
            );
            frame.fill_text(Text {
                content: c.number.to_string(),
                position: center,
                color: color(p.text),
                size: Pixels(13.0 * z),
                font: fonts::UI_SEMIBOLD,
                align_x: text::Alignment::Center,
                align_y: alignment::Vertical::Center,
                ..Text::default()
            });
        }

        if self.editable {
            for slot in &self.layout.slots {
                let picked = self.picked_slot == Some(slot.slot);
                self.paint_slot(frame, p, slot.x, slot.y, picked, false);
            }
        }
    }

    fn paint_slot(
        &self,
        frame: &mut Frame,
        p: &Palette,
        x: f32,
        y: f32,
        picked: bool,
        hover: bool,
    ) {
        let z = self.zoom;
        let center = self.to_screen(x, y);
        let radius = SLOT_RADIUS * z.max(0.7);
        let circle = Path::circle(center, radius);
        let (fill, line, plus) = if picked || hover {
            (color(p.accent), color(p.accent), color(p.on_accent))
        } else {
            (color(p.editor), color(p.strong_border), color(p.muted_text))
        };
        frame.fill(&circle, fill);
        frame.stroke(
            &circle,
            Stroke::default()
                .with_color(line)
                .with_width((1.5 * z).max(1.0)),
        );
        let arm = radius * 0.5;
        let stroke = Stroke::default()
            .with_color(plus)
            .with_width((2.0 * z).max(1.5));
        frame.stroke(
            &Path::line(
                Point::new(center.x - arm, center.y),
                Point::new(center.x + arm, center.y),
            ),
            stroke,
        );
        frame.stroke(
            &Path::line(
                Point::new(center.x, center.y - arm),
                Point::new(center.x, center.y + arm),
            ),
            stroke,
        );
    }
}

impl canvas::Program<Message> for ChartView<'_> {
    type State = CanvasState;

    fn update(
        &self,
        state: &mut CanvasState,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if bounds.size() != state.size {
            state.size = bounds.size();
            return Some(canvas::Action::publish(msg(FlowMessage::Resized(
                bounds.size(),
            ))));
        }
        match event {
            canvas::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) => {
                state.modifiers = *modifiers;
                None
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(drag) = &mut state.drag
                    && let Some(at) = cursor.position()
                {
                    let delta = at - drag.start;
                    if delta.x.abs() + delta.y.abs() > 4.0 {
                        drag.moved = true;
                    }
                    if drag.moved {
                        return Some(
                            canvas::Action::publish(msg(FlowMessage::View(
                                self.zoom,
                                drag.pan + delta,
                            )))
                            .and_capture(),
                        );
                    }
                    return None;
                }
                let hover = cursor
                    .position_in(bounds)
                    .map_or(Hit::Nothing, |at| self.hit(at));
                if hover != state.hover {
                    state.hover = hover;
                    return Some(canvas::Action::request_redraw());
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let at = cursor.position_in(bounds)?;
                let global = cursor.position()?;
                match (button, self.hit(at)) {
                    (mouse::Button::Left, Hit::Slot(slot)) => Some(
                        canvas::Action::publish(msg(FlowMessage::Click(None, Some(slot))))
                            .and_capture(),
                    ),
                    (mouse::Button::Left, Hit::Node(node)) => {
                        let now = Instant::now();
                        let double = state.last_click.is_some_and(|(when, n)| {
                            n == node && now.duration_since(when) < Duration::from_millis(450)
                        });
                        state.last_click = Some((now, node));
                        let message = if double {
                            FlowMessage::Open(node)
                        } else {
                            FlowMessage::Click(Some(node), None)
                        };
                        Some(canvas::Action::publish(msg(message)).and_capture())
                    }
                    (mouse::Button::Left | mouse::Button::Middle, _) => {
                        state.drag = Some(Drag {
                            start: global,
                            pan: self.pan,
                            moved: false,
                            left: *button == mouse::Button::Left,
                        });
                        Some(canvas::Action::capture())
                    }
                    _ => None,
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(_)) => {
                let drag = state.drag.take()?;
                if !drag.moved && drag.left {
                    return Some(canvas::Action::publish(msg(FlowMessage::Click(None, None))));
                }
                None
            }
            canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let at = cursor.position_in(bounds)?;
                let (dx, dy) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (x * 48.0, y * 48.0),
                    mouse::ScrollDelta::Pixels { x, y } => (x, y),
                };
                // The wheel zooms around the pointer; with Shift it moves the
                // diagram up and down instead. Dragging moves it too.
                if !state.modifiers.shift() {
                    let factor = if dy > 0.0 { 1.1 } else { 1.0 / 1.1 };
                    let zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
                    let ratio = zoom / self.zoom;
                    let pan = Vector::new(
                        at.x - (at.x - self.pan.x) * ratio,
                        at.y - (at.y - self.pan.y) * ratio,
                    );
                    return Some(
                        canvas::Action::publish(msg(FlowMessage::View(zoom, pan))).and_capture(),
                    );
                }
                Some(
                    canvas::Action::publish(msg(FlowMessage::View(
                        self.zoom,
                        self.pan + Vector::new(dx, dy),
                    )))
                    .and_capture(),
                )
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &CanvasState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if state.key.get() != self.key {
            state.cache.clear();
            state.key.set(self.key);
        }
        let base = state.cache.draw(renderer, bounds.size(), |frame| {
            self.paint(frame, bounds.size())
        });
        // After the shapes are painted, so a test can time the first chart.
        crate::acilis::first_flowchart(self.layout.boxes.len());
        let mut over = Frame::new(renderer, bounds.size());
        let p = style::palette(self.theme);
        match state.hover {
            Hit::Slot(s) => {
                if let Some(slot) = self.layout.slots.iter().find(|x| x.slot == s) {
                    self.paint_slot(&mut over, p, slot.x, slot.y, false, true);
                }
            }
            Hit::Node(n) if self.picked_node != Some(n) => {
                if let Some(b) = self.layout.boxes.iter().find(|b| b.node == n) {
                    let tl = self.to_screen(b.x, b.y);
                    let path = shape_path(
                        self.diagram.nodes[n].shape,
                        tl.x,
                        tl.y,
                        b.w * self.zoom,
                        b.h * self.zoom,
                        self.zoom,
                    );
                    over.stroke(
                        &path,
                        Stroke::default()
                            .with_color(Color {
                                a: 0.7,
                                ..color(p.accent)
                            })
                            .with_width((2.0 * self.zoom).max(1.5)),
                    );
                }
            }
            _ => {}
        }
        vec![base, over.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &CanvasState,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.drag.as_ref().is_some_and(|d| d.moved) {
            return mouse::Interaction::Grabbing;
        }
        match cursor.position_in(bounds).map(|at| self.hit(at)) {
            Some(Hit::Node(_) | Hit::Slot(_)) => mouse::Interaction::Pointer,
            Some(Hit::Nothing) => mouse::Interaction::Grab,
            None => mouse::Interaction::default(),
        }
    }
}

/// The symbol of `diagram` the stepped program is at: the line's symbol,
/// or Bitir once the program ended. After a crash none: the crash mark
/// shows where it stopped.
fn step_node(doc: &Document, diagram: &Diagram, step: &StepView) -> Option<usize> {
    if step.crashed {
        return None;
    }
    if step.finished {
        return diagram
            .function
            .is_none()
            .then(|| diagram.nodes.iter().position(|n| n.role == Role::End))
            .flatten();
    }
    let (index, node) = doc.flow.chart.as_ref()?.node_at_line(step.line)?;
    (index == doc.flow.diagram).then_some(node)
}

/// A diagram for export: no "+" points, nothing picked, at a fixed zoom,
/// its top centered in `size`.
pub(crate) fn printable<'a>(
    diagram: &'a Diagram,
    layout: &'a Layout,
    zoom: f32,
    size: Size,
) -> Element<'a, Message> {
    let pan = Vector::new(((size.width - layout.width * zoom) / 2.0).max(0.0), 0.0);
    Canvas::new(ChartView {
        layout,
        diagram,
        zoom,
        pan,
        picked_node: None,
        picked_slot: None,
        crash: None,
        marks: &[],
        active: None,
        editable: false,
        theme: crate::export::THEME,
        key: 0,
    })
    .width(Length::Fixed(size.width))
    .height(Length::Fixed(size.height))
    .into()
}

/// The Akış diyagramı | Kod switch above the program.
pub fn mode_switch(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let item = |mode: Mode, glyph: Icon, label: &'static str| {
        let active = app.mode == mode;
        let content = row![
            icon(
                glyph,
                m.icon_large,
                color(if active { p.accent_text } else { p.muted_text })
            ),
            text(label)
                .size(m.ui_font_size + 2.0)
                .font(if active {
                    fonts::UI_SEMIBOLD
                } else {
                    fonts::UI
                })
                .style(style::text_color(color(if active {
                    p.text
                } else {
                    p.muted_text
                })))
                .wrapping(text::Wrapping::None),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center);
        // As tall as the bar's buttons, with the 2 px frame around it.
        button(container(content).height(Fill).align_y(Alignment::Center))
            .padding([0.0, m.space(4)])
            .height(Length::Fixed(super::chrome::TARGET - 4.0))
            .style(style::tab_pill(app.theme, active))
            .on_press(msg(FlowMessage::SetMode(mode)))
    };
    let switch = container(
        row![
            item(Mode::Akis, Icon::Workflow, t!("akis.gorunum-akis")),
            item(Mode::Kod, Icon::Code, t!("akis.gorunum-kod")),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding(2)
    .style(style::surface(
        color(p.panel),
        Some(color(p.border)),
        m.radius_panel,
    ));
    tip(app.theme, switch, t!("akis.gorunum-ipucu"))
}
