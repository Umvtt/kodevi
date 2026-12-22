//! Drawing the app: one bar on top, the program under it, and its output
//! only when there is some (docs/SADE-TASARIM.md).
//!
//! ```text
//! +-----------------------------------------------------------+
//! | logo  Programım 3   [Akış diyagramı | Kod]  Adım  Çalıştır ☰ |
//! |  ( side card: Rehber,  ( the program: flowchart or code   ) |
//! |    Ayarlar, …, if open) ( output card, only when needed    ) |
//! +-----------------------------------------------------------+
//! ```
//!
//! Everything sits on the window background without dividing lines; the
//! program and its output are rounded cards on it (D-035).

pub(crate) mod chrome;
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
mod suggest;
mod trace;
mod update;
mod welcome;

use iced::widget::{Space, column, container, row, stack};
use iced::{Color, Element, Fill, Length};

use crate::app::{Kodevi, Message, Tab};
use crate::style::{self, color, metrics};

pub(crate) use chrome::rename_id;
pub(crate) use output::input_id as output_input_id;
pub(crate) use quick::input_id as quick_input_id;
pub(crate) use welcome::home_rename_id;

/// The whole window.
pub fn workbench(app: &Kodevi) -> Element<'_, Message> {
    let p = style::palette(app.theme);
    let m = metrics();

    let editor_area: Element<'_, Message> = match app.active() {
        Tab::Welcome => welcome::view(app),
        Tab::Document(id) => match app.document(id) {
            Some(doc) if app.mode == crate::flow::Mode::Akis => flow::view(app, doc),
            Some(doc) => code::view(app, doc),
            None => welcome::view(app),
        },
    };
    // The content paints square corners; this inset keeps them inside the
    // card's rounded border (at 4 px down a radius-8 corner is ~1 px in).
    let card = container(editor_area)
        .width(Fill)
        .height(Length::FillPortion(chrome::portions(app).0))
        .padding([m.radius_panel / 2.0, m.border])
        .clip(true)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_panel,
        ));
    let mut main = column![card].spacing(m.space(2));
    if let Some(output) = chrome::output_card(app) {
        main = main.push(output);
    }

    let mut body = row![].spacing(m.space(2));
    if let Some(panel) = app.panel {
        body = body.push(panels::view(app, panel));
    }
    body = body.push(container(main).width(Fill).height(Fill));

    let window = column![
        chrome::top_bar(app),
        container(body.height(Fill))
            .padding(iced::Padding::from([0.0, m.space(3)]).bottom(m.space(3))),
    ];
    let window = container(window)
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.background), None, 0.0));
    let mut layers = stack![window];
    for layer in [
        guide::hover_card(app),
        chrome::menu(app),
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
