//! Drawing the app: the workbench frame and its parts.
//!
//! ```text
//! +----+-----------+------------------------------------+
//! |rail| side panel| file pills          Kaydet Çalıştır|
//! |    |           | ( editor card                    ) |
//! |    |           | ( bottom card (code tabs only)   ) |
//! +----+-----------+------------------------------------+
//! | status line                                         |
//! +-----------------------------------------------------+
//! ```
//!
//! Everything sits on the window background without dividing lines; the
//! code and its output are rounded cards on it (D-035).

mod chrome;
mod code;
mod dialogs;
pub(crate) mod error_card;
mod exercises;
pub(crate) mod flow;
pub(crate) mod guide;
mod mini_chart;
mod notebook;
mod output;
mod panels;
mod quick;
mod teacher;
mod trace;
mod update;
mod welcome;

use iced::widget::{Space, column, container, row, stack};
use iced::{Color, Element, Fill, Length};

use crate::app::{Kodevi, Message, Tab};
use crate::style::{self, color, metrics};

pub(crate) use output::input_id as output_input_id;
pub(crate) use quick::input_id as quick_input_id;

/// The whole window.
pub fn workbench(app: &Kodevi) -> Element<'_, Message> {
    let p = style::palette(app.theme);

    let editor_area: Element<'_, Message> = match app.active() {
        Tab::Welcome => welcome::view(app),
        Tab::Document(id) => match app.document(id) {
            Some(doc) if app.mode == crate::flow::Mode::Akis => flow::view(app, doc),
            Some(doc) => code::view(app, doc),
            None => welcome::view(app),
        },
    };
    let m = metrics();
    let show_bottom = app.active_document().is_some();
    // The content paints square corners; this inset keeps them inside the
    // card's rounded border (at 4 px down a radius-8 corner is ~1 px in).
    let card = container(editor_area)
        .width(Fill)
        .height(Fill)
        .padding([m.radius_panel / 2.0, m.border])
        .clip(true)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_panel,
        ));
    let mut main = column![chrome::tab_bar(app), card].spacing(m.space(2));
    if show_bottom {
        main = main.push(chrome::bottom_panel(app));
    }

    // Sunum modu leaves only the code and its output, larger.
    let presenting = app.presenting.is_some();
    let mut body = row![];
    if !presenting {
        body = body.push(chrome::activity_bar(app));
    }
    if let Some(panel) = app.panel {
        body = body.push(panels::view(app, panel));
    }
    body = body.push(
        container(main)
            .width(Fill)
            .height(Fill)
            .padding(if presenting {
                iced::Padding::from(m.space(2))
            } else {
                iced::Padding::ZERO.right(m.space(2))
            }),
    );

    let mut window = column![body.height(Fill)];
    if !presenting {
        window = window.push(chrome::status_bar(app));
    }
    let window = container(window)
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.background), None, 0.0));
    let mut layers = stack![window];
    for layer in [
        guide::hover_card(app),
        update::prompt(app),
        dialogs::notice(app),
        crate::palette::view(app),
        dialogs::confirm(app),
    ]
    .into_iter()
    .flatten()
    {
        layers = layers.push(layer);
    }
    layers.into()
}

/// A 1 px horizontal hairline.
pub(crate) fn horizontal_line<'a>(c: Color) -> Element<'a, Message> {
    container(Space::new())
        .height(Length::Fixed(metrics().border))
        .width(Fill)
        .style(style::surface(c, None, 0.0))
        .into()
}
