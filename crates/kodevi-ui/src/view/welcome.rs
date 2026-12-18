//! Başlangıç, the home page (D-078): a new program, the student's own
//! programs with small pictures of their flowcharts, the exercises and the
//! examples. Nothing else. At 1366×768 every heading shows without
//! scrolling (D-083).

use iced::widget::{
    Space, button, column, container, responsive, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message, Panel};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

/// The page never grows wider than this, so lines stay easy to read.
const MAX_WIDTH: f32 = 1000.0;
/// A program card: the picture on top, the name under it.
const PROGRAM_HEIGHT: f32 = 136.0;
/// Example tiles show a small picture of the flowchart on the right.
const EXAMPLE_HEIGHT: f32 = 96.0;
const THUMBNAIL_WIDTH: f32 = 72.0;
/// The Alıştırmalar and Hatalarım cards.
const EXERCISE_HEIGHT: f32 = 76.0;

/// The id of the name field while a program is renamed here.
pub fn home_rename_id() -> iced::widget::Id {
    iced::widget::Id::new("kodevi-baslangic-ad")
}

pub fn view(app: &Kodevi) -> Element<'_, Message> {
    let p = style::palette(app.theme);
    container(responsive(move |size| page(app, size.width)))
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.editor), None, 0.0))
        .into()
}

fn page(app: &Kodevi, available: f32) -> Element<'_, Message> {
    let m = metrics();
    let side = if available >= 720.0 {
        m.space(10)
    } else {
        m.space(5)
    };
    let width = (available - 2.0 * side).clamp(240.0, MAX_WIDTH);
    // Programlarım and Örnekler share one grid, so their cards line up.
    let columns = if width >= 720.0 {
        3
    } else if width >= 440.0 {
        2
    } else {
        1
    };

    let content = column![
        start(app, width >= 660.0),
        section(app, t!("baslangic.programlarim"), programs(app, columns)),
        section(app, t!("baslangic.alistirmalar"), exercises(app)),
        section(app, t!("baslangic.ornekler"), examples(app, columns)),
    ]
    .spacing(m.space(6))
    .width(Length::Fixed(width));

    scrollable(container(content).center_x(Fill).padding([m.space(6), 0.0]))
        .height(Fill)
        .into()
}

/// The greeting and the two ways in: a new program (the one strong
/// button) and opening a file from elsewhere. On a wide page the buttons
/// sit beside the greeting, so the lists below start higher.
fn start(app: &Kodevi, wide: bool) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let greeting = column![
        text(t!("baslangic.baslik"))
            .size(m.title_font_size + 6.0)
            .font(fonts::UI_SEMIBOLD),
        text(if app.home.is_empty() {
            t!("baslangic.alt-baslik-ilk")
        } else {
            t!("baslangic.alt-baslik")
        })
        .size(m.ui_font_size + 2.0)
        .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(m.space(1))
    .width(Fill);
    let buttons = row![
        super::chrome::bar_button(
            app,
            Icon::Plus,
            t!("baslangic.yeni"),
            ButtonKind::Primary,
            Message::NewFile,
        ),
        super::chrome::bar_button(
            app,
            Icon::FolderOpen,
            t!("baslangic.ac"),
            ButtonKind::Secondary,
            Message::OpenFile,
        ),
    ]
    .spacing(m.space(3));
    if wide {
        row![greeting, buttons]
            .spacing(m.space(4))
            .align_y(Alignment::Center)
            .into()
    } else {
        column![greeting, buttons].spacing(m.space(4)).into()
    }
}

/// A heading above a group.
fn section<'a>(app: &Kodevi, title: &'a str, body: Element<'a, Message>) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    column![
        text(title)
            .size(m.ui_font_size + 4.0)
            .font(fonts::UI_SEMIBOLD)
            .style(style::text_color(color(p.text))),
        body
    ]
    .spacing(m.space(3))
    .into()
}

/// Lays out equal cells in rows of `columns`. A short last row is filled
/// with empty cells, so every cell has the same width.
fn grid<'a>(
    items: Vec<Element<'a, Message>>,
    columns: usize,
    row_height: Length,
) -> Element<'a, Message> {
    let gap = metrics().space(3);
    let mut rows = column![].spacing(gap);
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        let mut line = row![].spacing(gap).height(row_height);
        for _ in 0..columns.max(1) {
            line = match items.next() {
                Some(item) => line.push(item),
                None => line.push(Space::new().width(Fill)),
            };
        }
        rows = rows.push(line);
    }
    rows.into()
}

/// The icon in a soft square, used by every tile so they line up.
fn tile_icon<'a>(app: &Kodevi, glyph: Icon) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(icon(glyph, m.icon_large, color(p.accent_text)))
        .padding(m.space(2))
        .style(style::surface(color(p.hover), None, m.radius_small))
        .into()
}

/// Programlarım: one card per program, newest first. The picture and the
/// name open it; the pencil renames it and the bin deletes it (programs in
/// Programlarım only).
fn programs(app: &Kodevi, columns: usize) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    if app.home.is_empty() {
        return text(t!("baslangic.bos"))
            .size(m.ui_font_size + 1.0)
            .style(style::text_color(color(p.muted_text)))
            .into();
    }
    let cards = app
        .home
        .iter()
        .map(|program| {
            let picture: Element<'_, Message> = match &program.picture {
                Some(chart) => super::mini_chart::MiniChart::new(&chart.0, &chart.1, app.theme)
                    .view(Fill, Fill),
                None => container(icon(
                    Icon::FileCode,
                    m.icon_large * 2.0,
                    color(p.muted_text),
                ))
                .center(Fill)
                .into(),
            };
            let open = button(
                container(picture)
                    .padding(m.space(2))
                    .width(Fill)
                    .height(Fill),
            )
            .width(Fill)
            .height(Fill)
            .padding(0)
            .style(style::row_button(app.theme, false))
            .on_press(Message::OpenRecent(program.path.clone()));

            let renaming = app
                .home_rename
                .as_ref()
                .filter(|(path, _)| *path == program.path);
            let name: Element<'_, Message> = match renaming {
                Some((_, typed)) => text_input(t!("ust.ad-yer-tutucu"), typed)
                    .id(home_rename_id())
                    .on_input(Message::HomeRenameInput)
                    .on_submit(Message::HomeRenameDone)
                    .size(m.ui_font_size + 1.0)
                    .padding(m.space(2))
                    .width(Fill)
                    // Like every other text field: a clear ring while typing.
                    .style(style::search_field(app.theme))
                    .into(),
                None => button(
                    text(program.name.as_str())
                        .size(m.ui_font_size + 1.0)
                        .font(fonts::UI_MEDIUM)
                        .wrapping(text::Wrapping::None),
                )
                .width(Fill)
                .clip(true)
                .padding([m.space(2), m.space(2)])
                .style(style::row_button(app.theme, false))
                .on_press(Message::OpenRecent(program.path.clone()))
                .into(),
            };
            let mut line = row![name].spacing(m.space(1)).align_y(Alignment::Center);
            if program.own && renaming.is_none() {
                line = line
                    .push(small_button(
                        app,
                        Icon::Pencil,
                        t!("baslangic.yeniden-adlandir"),
                        Message::HomeRename(program.path.clone()),
                    ))
                    .push(small_button(
                        app,
                        Icon::Trash,
                        t!("baslangic.sil"),
                        Message::HomeDelete(program.path.clone()),
                    ));
            }
            container(column![open, line].spacing(m.space(1)))
                .padding(m.space(2))
                .width(Fill)
                .height(Fill)
                .style(style::surface(
                    color(p.panel),
                    Some(color(p.border)),
                    m.radius_panel,
                ))
                .into()
        })
        .collect();
    grid(cards, columns, Length::Fixed(PROGRAM_HEIGHT))
}

/// A square icon button; its tip says what it does.
fn small_button<'a>(
    app: &'a Kodevi,
    glyph: Icon,
    label: &'a str,
    message: Message,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let target = super::chrome::TARGET;
    let picture: Element<'a, Message> = icon(glyph, m.icon_small + 2.0, color(p.muted_text)).into();
    super::chrome::floating_tip(
        app,
        button(container(picture).center(Fill))
            .width(Length::Fixed(target))
            .height(Length::Fixed(target))
            .padding(0)
            .style(style::button(app.theme, ButtonKind::Ghost))
            .on_press(message),
        label,
        iced::widget::tooltip::Position::Top,
    )
}

fn examples(app: &Kodevi, columns: usize) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let items = crate::examples::all()
        .into_iter()
        .enumerate()
        .map(|(index, example)| {
            button(
                container(
                    row![
                        tile_icon(app, Icon::FileCode),
                        column![
                            text(example.title)
                                .size(m.ui_font_size + 1.0)
                                .font(fonts::UI_MEDIUM),
                            text(example.description)
                                .size(m.ui_font_size)
                                .style(style::text_color(color(p.muted_text))),
                        ]
                        .spacing(2)
                        .width(Fill),
                        thumbnail(app, index),
                    ]
                    .spacing(m.space(3))
                    .align_y(Alignment::Center),
                )
                .height(Fill)
                .align_y(Alignment::Center),
            )
            .width(Fill)
            .height(Fill)
            .padding([0.0, m.space(3)])
            .style(style::card_button(app.theme, false))
            .on_press(Message::OpenExample(index))
            .into()
        })
        .collect();
    grid(items, columns, Length::Fixed(EXAMPLE_HEIGHT))
}

/// A small picture of an example's flowchart (the main program).
fn thumbnail(app: &Kodevi, index: usize) -> Element<'_, Message> {
    let m = metrics();
    let picture: Element<'_, Message> = match crate::examples::flowchart(index) {
        Some((diagram, layout)) => super::mini_chart::MiniChart::new(diagram, layout, app.theme)
            .view(Length::Fixed(THUMBNAIL_WIDTH), Fill),
        None => Space::new().width(THUMBNAIL_WIDTH).into(),
    };
    container(picture)
        .padding([m.space(2), 0.0])
        .height(Fill)
        .into()
}

/// A wide card with an icon, a title and one line under it.
fn wide_card<'a>(
    app: &Kodevi,
    glyph: Icon,
    title: &'a str,
    line: String,
    message: Message,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    button(
        container(
            row![
                tile_icon(app, glyph),
                column![
                    text(title)
                        .size(m.ui_font_size + 1.0)
                        .font(fonts::UI_MEDIUM),
                    text(line)
                        .size(m.ui_font_size)
                        .style(style::text_color(color(p.muted_text))),
                ]
                .spacing(2)
                .width(Fill),
            ]
            .spacing(m.space(3))
            .align_y(Alignment::Center),
        )
        .height(Fill)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Length::Fixed(EXERCISE_HEIGHT))
    .padding([0.0, m.space(3)])
    .style(style::card_button(app.theme, false))
    .on_press(message)
    .into()
}

/// The exercises with how many are solved, and the student's own errors.
fn exercises(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let all = crate::exercise::built_in();
    let solved = all.iter().filter(|e| app.solved.contains(&e.id)).count();
    row![
        wide_card(
            app,
            Icon::GraduationCap,
            t!("baslangic.alistirmalar-ac"),
            // "0 tanesini çözdün" reads like a mark on the first day (D-119).
            if solved == 0 {
                t!("baslangic.cozulen-yok", toplam = all.len().to_string())
            } else {
                t!(
                    "baslangic.cozulen",
                    cozulen = solved.to_string(),
                    toplam = all.len().to_string()
                )
            },
            Message::OpenPanel(Panel::Alistirmalar),
        ),
        wide_card(
            app,
            Icon::CircleAlert,
            t!("baslangic.hatalarim"),
            if app.notebook.is_empty() {
                t!("baslangic.hatalarim-bos").to_string()
            } else {
                t!("baslangic.hatalarim-aciklama").to_string()
            },
            Message::OpenPanel(Panel::Hatalar),
        ),
    ]
    .spacing(m.space(3))
    .into()
}
