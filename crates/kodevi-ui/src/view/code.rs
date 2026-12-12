//! The editor area for an open file: a breadcrumb line and the code view.

use iced::widget::{Space, column, container, row, stack, text};
use iced::{Alignment, Element, Fill};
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
    match super::error_card::floating(app, doc, above).filter(|_| !has_bar) {
        Some(card) => stack![code, card].into(),
        None => code.into(),
    }
}
