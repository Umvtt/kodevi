//! The editor area for an open file: a breadcrumb line and the code view.

use iced::widget::{Space, button, column, container, row, stack, text, tooltip};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::code_view::CodeView;
use crate::document::Document;
use crate::icons::{Icon, icon};
use crate::style::{self, color, metrics};

pub fn view<'a>(app: &'a Kodevi, doc: &'a Document) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let muted = |label: String| {
        text(label)
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text)))
    };

    let folder = match (&doc.path, doc.example) {
        (_, Some(_)) => t!("dosyalar.ornekler-klasoru").to_string(),
        (Some(path), None) => path
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        (None, None) => t!("dosyalar.kaydedilmedi").to_string(),
    };
    let note = if doc.example.is_some() {
        t!("sekme.ornek")
    } else {
        ""
    };
    let breadcrumb = row![
        muted(folder),
        icon(Icon::ChevronRight, m.icon_small - 2.0, color(p.muted_text)),
        icon(Icon::FileCode, m.icon_small - 2.0, color(p.accent_text)),
        text(doc.name.as_str()).size(m.ui_font_size),
        Space::new().width(Fill),
        muted(note.to_string()),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .padding([m.space(2), m.space(4)]);

    let id = doc.id;
    let matches: &[std::ops::Range<usize>] = match &app.bar {
        Some(crate::find::Bar::Find(find)) => &find.matches,
        _ => &[],
    };
    let editor = CodeView::new(doc, p, app.code_size, move |action| {
        Message::Editor(id, action)
    })
    .enabled(app.confirm.is_none() && app.palette.is_none())
    .matches(matches)
    .error(app.crash_range(doc));
    let mut parts = column![breadcrumb];
    let bar = crate::find::view(app);
    let has_bar = bar.is_some();
    if let Some(bar) = bar {
        parts = parts.push(bar);
    }
    let code = container(parts.push(editor))
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.editor), None, 0.0));
    // The error card floats over the code, next to its line. With the find
    // bar open the line positions shift; the card waits until it closes.
    let above = (m.ui_font_size * m.ui_line_height).round() + m.space(2) * 2.0;
    let code: Element<'a, Message> =
        match super::error_card::floating(app, doc, above).filter(|_| !has_bar) {
            Some(card) => stack![code, card].into(),
            None => code.into(),
        };
    match preview(app, doc) {
        Some(preview) => {
            let rule = container(Space::new())
                .width(Length::Fixed(m.border))
                .height(Fill)
                .style(style::surface(color(p.border), None, 0.0));
            row![code, rule, preview].height(Fill).into()
        }
        None => code,
    }
}

/// Width of the flowchart preview beside the code.
pub const PREVIEW_WIDTH: f32 = 260.0;

/// The small flowchart beside the code: the diagram the cursor is in, with
/// the cursor's symbol outlined. A click on a symbol moves the cursor there.
fn preview<'a>(app: &'a Kodevi, doc: &'a Document) -> Option<Element<'a, Message>> {
    if !app.preview_shown() {
        return None;
    }
    let m = metrics();
    let p = style::palette(app.theme);
    if doc.editor.len_lines() > crate::app::PREVIEW_MAX_LINES {
        let note = text(t!("onizleme.cok-uzun"))
            .size(m.ui_font_size - 1.0)
            .style(style::text_color(color(p.muted_text)));
        return Some(panel(
            app,
            column![
                preview_header(app, t!("onizleme.ana-program").to_string()),
                container(note).padding([0.0, m.space(2)]),
            ]
            .height(Fill)
            .into(),
        ));
    }
    let chart = doc.flow.chart.as_ref()?;
    let line = doc.editor.line_of(doc.editor.selections().primary().head);
    let (diagram_index, node) = match chart.node_at_line(line) {
        Some((d, n)) => (d, Some(n)),
        None => (0, None),
    };
    let diagram = chart.diagrams.get(diagram_index)?;
    let layout = doc.flow.layouts.get(diagram_index)?;
    let title = match &diagram.function {
        Some(name) => format!("{name}()"),
        None => t!("onizleme.ana-program").to_string(),
    };
    let header = preview_header(app, title);

    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (doc.id, doc.editor.revision(), diagram_index, node).hash(&mut h);
        h.finish()
    };
    let picture = super::mini_chart::MiniChart::new(diagram, layout, app.theme)
        .following(node, key)
        .on_click(Message::PreviewGoTo)
        .view(Fill, Fill);
    // A diagram wider than the panel is cut at its edges, not drawn over
    // the window's border.
    let picture = container(picture).width(Fill).height(Fill).clip(true);
    let mut c = column![header].height(Fill);
    if doc.flow.stale {
        c = c.push(
            container(
                text(t!("onizleme.eski"))
                    .size(m.ui_font_size - 1.0)
                    .style(style::text_color(color(p.muted_text))),
            )
            .padding([0.0, m.space(2)]),
        );
    }
    Some(panel(app, c.push(picture).into()))
}

/// The preview's frame: a fixed width beside the code.
fn panel<'a>(app: &'a Kodevi, content: Element<'a, Message>) -> Element<'a, Message> {
    let p = style::palette(app.theme);
    container(content)
        .width(Length::Fixed(PREVIEW_WIDTH))
        .height(Fill)
        .style(style::surface(color(p.editor), None, 0.0))
        .into()
}

/// The preview's top line: the diagram's name and the × that hides it.
fn preview_header(app: &Kodevi, title: String) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let close = tooltip(
        button(icon(Icon::Close, m.icon_small - 2.0, color(p.muted_text)))
            .padding(m.space(1))
            .style(style::icon_button(app.theme))
            .on_press(Message::PreviewToggle),
        container(text(t!("onizleme.gizle")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        tooltip::Position::Bottom,
    );
    row![
        icon(Icon::Workflow, m.icon_small - 2.0, color(p.accent_text)),
        text(title)
            .size(m.ui_font_size)
            .wrapping(text::Wrapping::None),
        Space::new().width(Fill),
        close,
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .padding([m.space(1), m.space(2)])
    .into()
}
