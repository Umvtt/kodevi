//! Drawing the app: the workbench frame and its parts.
//!
//! ```text
//! +--+-----------+-------------------------------+
//! |A | side panel| tabs                          |
//! |c |           | editor area                   |
//! |t |           +-------------------------------+
//! |  |           | bottom panel (code tabs only) |
//! +--+-----------+-------------------------------+
//! | status bar                                   |
//! +----------------------------------------------+
//! ```

mod chrome;
mod code;
mod dialogs;
mod panels;
mod update;
mod welcome;

use iced::widget::{Space, column, container, row, stack};
use iced::{Color, Element, Fill, Length};

use crate::app::{Kodevi, Message, Tab};
use crate::style::{self, color, metrics};

/// The whole window.
pub fn workbench(app: &Kodevi) -> Element<'_, Message> {
    let p = style::palette(app.theme);

    let editor_area: Element<'_, Message> = match app.active() {
        Tab::Welcome => welcome::view(app),
        Tab::Document(id) => match app.document(id) {
            Some(doc) => code::view(app, doc),
            None => welcome::view(app),
        },
    };
    let show_bottom = app.active_document().is_some();
    let mut main = column![
        chrome::tab_bar(app),
        container(editor_area).width(Fill).height(Fill)
    ];
    if show_bottom {
        main = main.push(chrome::bottom_panel(app));
    }

    let mut body = row![chrome::activity_bar(app), vertical_line(color(p.border))];
    if let Some(panel) = app.panel {
        body = body.push(panels::view(app, panel));
        body = body.push(vertical_line(color(p.border)));
    }
    body = body.push(container(main).width(Fill).height(Fill));

    let window = container(column![body.height(Fill), chrome::status_bar(app)])
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.background), None, 0.0));
    let mut layers = stack![window];
    for layer in [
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

/// A 1 px vertical hairline.
pub(crate) fn vertical_line<'a>(c: Color) -> Element<'a, Message> {
    container(Space::new())
        .width(Length::Fixed(metrics().border))
        .height(Fill)
        .style(style::surface(c, None, 0.0))
        .into()
}

/// A 1 px horizontal hairline.
pub(crate) fn horizontal_line<'a>(c: Color) -> Element<'a, Message> {
    container(Space::new())
        .height(Length::Fixed(metrics().border))
        .width(Fill)
        .style(style::surface(c, None, 0.0))
        .into()
}
