//! The welcome tab: what Kodevi is, quick actions, example programs, a tip,
//! the theme choice and the roadmap.

use iced::widget::{Space, button, column, container, responsive, row, scrollable, svg, text};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::{t, tr_upper};
use kodevi_theme::ThemeKind;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, color, metrics};

const LOGO_SVG: &[u8] = include_bytes!("../../../../assets/logo/kodevi.svg");
/// The page never grows wider than this, so lines stay easy to read.
const MAX_WIDTH: f32 = 960.0;
/// Every action tile has this height, so the grid lines up in rows and
/// columns.
const TILE_HEIGHT: f32 = 76.0;
/// Example tiles are taller: they show a small picture of the example's
/// flowchart on the right.
const EXAMPLE_HEIGHT: f32 = 96.0;
/// The width of that picture.
const THUMBNAIL_WIDTH: f32 = 72.0;
/// The three cards at the bottom share one height: enough for the roadmap,
/// and more when the cards are narrow and the tip wraps onto more lines.
const INFO_HEIGHT: f32 = 212.0;
const INFO_HEIGHT_NARROW: f32 = 248.0;

/// The welcome page: one centered column whose grids adapt to the width of
/// the editor area (3, 2 or 1 columns).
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
        m.space(12)
    } else {
        m.space(5)
    };
    let width = (available - 2.0 * side).clamp(240.0, MAX_WIDTH);
    // An action tile needs about 260 px for its shortcut keys and badge.
    let action_columns = if width >= 1040.0 {
        4
    } else if width >= 520.0 {
        2
    } else {
        1
    };
    let example_columns = if width >= 720.0 {
        3
    } else if width >= 440.0 {
        2
    } else {
        1
    };

    let mut content = column![
        hero(app),
        section(
            app,
            t!("hosgeldin.basla"),
            None,
            actions(app, action_columns)
        ),
    ];
    if !app.recent.is_empty() {
        content = content.push(section(
            app,
            t!("hosgeldin.son-dosyalar"),
            None,
            recent(app),
        ));
    }
    let content = content
        .push(section(
            app,
            t!("hosgeldin.ornekler"),
            Some(t!("hosgeldin.ornekler-aciklama")),
            examples(app, example_columns),
        ))
        .push(info_cards(app, width))
        .spacing(m.space(8))
        .width(Length::Fixed(width));

    scrollable(
        container(content)
            .center_x(Fill)
            .padding([m.space(10), 0.0]),
    )
    .height(Fill)
    .into()
}

fn hero(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        column![
            svg(svg::Handle::from_memory(LOGO_SVG))
                .width(m.logo_size)
                .height(m.logo_size),
            Space::new().height(m.space(2)),
            text(t!("hosgeldin.baslik"))
                .size(m.title_font_size + 4.0)
                .font(fonts::UI_SEMIBOLD),
            text(t!("uygulama.slogan"))
                .size(m.ui_font_size + 3.0)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(1))
        .align_x(Alignment::Center),
    )
    .center_x(Fill)
    .into()
}

/// A titled group: small uppercase heading, an optional line under it, then
/// the content.
fn section<'a>(
    app: &Kodevi,
    title: &'a str,
    description: Option<&'a str>,
    body: Element<'a, Message>,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut header = column![section_title(app, title)].spacing(m.space(1));
    if let Some(line) = description {
        header = header.push(
            text(line)
                .size(m.ui_font_size)
                .style(style::text_color(color(p.muted_text))),
        );
    }
    column![header, body].spacing(m.space(3)).into()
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

/// A small uppercase heading above a group (Turkish-aware uppercase).
fn section_title(app: &Kodevi, label: &str) -> Element<'static, Message> {
    let p = style::palette(app.theme);
    text(tr_upper(label))
        .size(metrics().ui_font_size - 1.0)
        .font(fonts::UI_SEMIBOLD)
        .style(style::text_color(color(p.muted_text)))
        .into()
}

/// A keyboard shortcut drawn as key caps.
pub(crate) fn key_caps<'a>(app: &Kodevi, keys: &'a str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    row(keys.split_whitespace().map(|k| {
        container(
            text(k)
                .size(m.ui_font_size - 1.0)
                .font(fonts::CODE)
                .style(style::text_color(color(p.muted_text))),
        )
        .padding([1.0, m.space(1) + 2.0])
        .style(style::surface(
            color(p.raised),
            Some(color(p.strong_border)),
            m.radius_small,
        ))
        .into()
    }))
    .spacing(m.space(1))
    .into()
}

/// Quick actions. Actions that are not built yet are marked "Yakında"
/// instead of doing nothing silently.
fn actions(app: &Kodevi, columns: usize) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let action = |glyph: Icon,
                  label: &'static str,
                  keys: &'static str,
                  message: Option<Message>|
     -> Element<'_, Message> {
        let ready = message.is_some();
        let mut details =
            row![key_caps(app, keys), Space::new().width(Fill)].align_y(Alignment::Center);
        if !ready {
            details = details.push(
                container(
                    text(t!("hosgeldin.yakinda"))
                        .size(m.ui_font_size - 2.0)
                        .style(style::text_color(color(p.muted_text))),
                )
                .padding([1.0, m.space(2)])
                .style(style::surface(color(p.hover), None, m.radius_small)),
            );
        }
        let content = container(
            row![
                tile_icon(app, glyph),
                column![
                    text(label)
                        .size(m.ui_font_size + 1.0)
                        .font(fonts::UI_MEDIUM),
                    details,
                ]
                .spacing(m.space(2))
                .width(Fill),
            ]
            .spacing(m.space(3))
            .align_y(Alignment::Center),
        )
        .height(Fill)
        .align_y(Alignment::Center);
        match message {
            Some(message) => button(content)
                .width(Fill)
                .height(Fill)
                .padding([0.0, m.space(3)])
                .style(style::card_button(app.theme, false))
                .on_press(message)
                .into(),
            None => container(content)
                .padding([0.0, m.space(3)])
                .width(Fill)
                .height(Fill)
                .style(style::surface(
                    color(p.panel),
                    Some(color(p.border)),
                    m.radius_panel,
                ))
                .into(),
        }
    };
    grid(
        vec![
            action(
                Icon::FilePlus,
                t!("hosgeldin.yeni-dosya"),
                // Ctrl+N keeps the current mode, so it makes a code file
                // only in Kod mode.
                if app.mode == crate::flow::Mode::Kod {
                    "Ctrl N"
                } else {
                    ""
                },
                Some(Message::NewFileIn(crate::flow::Mode::Kod)),
            ),
            action(
                Icon::File,
                t!("hosgeldin.dosya-ac"),
                "Ctrl O",
                Some(Message::OpenFile),
            ),
            action(
                Icon::FolderOpen,
                t!("hosgeldin.klasor-ac"),
                "Ctrl Shift O",
                Some(Message::OpenFolder),
            ),
            action(
                Icon::Workflow,
                t!("hosgeldin.akis-ciz"),
                "Ctrl Shift A",
                Some(Message::NewFileIn(crate::flow::Mode::Akis)),
            ),
        ],
        columns,
        Length::Fixed(TILE_HEIGHT),
    )
}

/// The example programs as a grid of cards; clicking one opens it.
/// How many recent files the welcome tab lists.
const RECENT_SHOWN: usize = 5;

/// Recently opened files: name, then the folder it is in. One click opens it.
fn recent(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let rows = app.recent.iter().take(RECENT_SHOWN).map(|path| {
        let (folder, name) = split_path(path);
        button(
            row![
                icon(Icon::FileCode, m.icon_small + 2.0, color(p.accent_text)),
                text(name)
                    .size(m.ui_font_size + 1.0)
                    .font(fonts::UI_MEDIUM)
                    .wrapping(text::Wrapping::None),
                text(folder)
                    .size(m.ui_font_size)
                    .wrapping(text::Wrapping::None)
                    .style(style::text_color(color(p.muted_text))),
            ]
            .spacing(m.space(3))
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .clip(true)
        .padding([m.space(2), m.space(3)])
        .style(style::row_button(app.theme, false))
        .on_press(Message::OpenRecent(path.clone()))
        .into()
    });
    column(rows).spacing(2).into()
}

/// The folder and the file name, split at the last `\\` or `/` (Windows
/// accepts both), so the list looks the same in snapshots made on Linux.
fn split_path(path: &std::path::Path) -> (String, String) {
    let full = path.to_string_lossy();
    match full.rfind(['\\', '/']) {
        Some(at) => (full[..at].to_string(), full[at + 1..].to_string()),
        None => (String::new(), full.into_owned()),
    }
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
        Some((diagram, layout)) => super::mini_chart::MiniChart {
            diagram,
            layout,
            theme: app.theme,
        }
        .view(Length::Fixed(THUMBNAIL_WIDTH), Fill),
        None => Space::new().width(THUMBNAIL_WIDTH).into(),
    };
    container(picture)
        .padding([m.space(2), 0.0])
        .height(Fill)
        .into()
}

/// The three cards at the bottom: what Kodevi will do, the theme choice and
/// the roadmap. Side by side they share one height.
fn info_cards(app: &Kodevi, width: f32) -> Element<'_, Message> {
    let columns = if width >= 720.0 { 3 } else { 1 };
    let card_width = (width - 2.0 * metrics().space(3)) / 3.0;
    let height = match (columns, card_width >= 290.0) {
        (1, _) => Length::Shrink,
        (_, true) => Length::Fixed(INFO_HEIGHT),
        (_, false) => Length::Fixed(INFO_HEIGHT_NARROW),
    };
    grid(
        vec![
            tip_card(app, height),
            themes_card(app, height),
            roadmap_card(app, height),
        ],
        columns,
        height,
    )
}

/// A bordered card with an icon and a title.
fn card<'a>(
    app: &Kodevi,
    glyph: Icon,
    title: &'a str,
    body: Element<'a, Message>,
    height: Length,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        column![
            row![
                icon(glyph, m.icon_small, color(p.accent_text)),
                text(title)
                    .size(m.ui_font_size + 1.0)
                    .font(fonts::UI_SEMIBOLD),
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
            body,
        ]
        .spacing(m.space(4)),
    )
    .padding(m.space(4))
    .width(Fill)
    .height(height)
    .style(style::surface(
        color(p.panel),
        Some(color(p.border)),
        m.radius_panel,
    ))
    .into()
}

fn tip_card(app: &Kodevi, height: Length) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    card(
        app,
        Icon::Lightbulb,
        t!("hosgeldin.ne-var"),
        text(t!("hosgeldin.ne-var-metin"))
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .style(style::text_color(color(p.muted_text)))
            .into(),
        height,
    )
}

/// The theme choice as a short list: a small picture, the name and a check
/// on the current one.
fn themes_card(app: &Kodevi, height: Length) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let rows = ThemeKind::ALL.into_iter().map(|kind| {
        let selected = app.theme == kind;
        let mut line = row![
            theme_picture(kind, color(p.strong_border), 56.0, 34.0),
            text(crate::theme_name(kind))
                .size(m.ui_font_size)
                .font(if selected {
                    fonts::UI_MEDIUM
                } else {
                    fonts::UI
                }),
            Space::new().width(Fill),
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Center);
        if selected {
            line = line.push(icon(Icon::CircleCheck, m.icon_small, color(p.accent_text)));
        }
        button(line)
            .width(Fill)
            .padding([m.space(1), m.space(2)])
            .style(style::row_button(app.theme, selected))
            .on_press(Message::ThemeSelected(kind))
            .into()
    });
    card(
        app,
        Icon::Braces,
        t!("hosgeldin.gorunum"),
        column(rows).spacing(m.space(1)).into(),
        height,
    )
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

fn roadmap_card(app: &Kodevi, height: Length) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    // M0 (foundation) and M6 (installer, updates) are done; M1 is next.
    let steps = [
        (t!("asama.temel"), true),
        (t!("asama.editor"), false),
        (t!("asama.calistirma"), false),
        (t!("asama.hata-yardimcisi"), false),
        (t!("asama.akis"), false),
        (t!("asama.kurulum"), true),
    ];
    let rows = steps.into_iter().enumerate().map(|(index, (label, done))| {
        let next = !done && index == 1;
        let (marker, tint): (Element<'_, Message>, _) = if done {
            (
                icon(Icon::CircleCheck, m.icon_small, color(p.success)).into(),
                color(p.text),
            )
        } else {
            let ring = container(Space::new())
                .width(Length::Fixed(m.icon_small - 4.0))
                .height(Length::Fixed(m.icon_small - 4.0))
                .style(style::surface(
                    iced::Color::TRANSPARENT,
                    Some(if next {
                        color(p.accent)
                    } else {
                        color(p.strong_border)
                    }),
                    m.icon_small,
                ));
            (
                container(ring).center(Length::Fixed(m.icon_small)).into(),
                if next {
                    color(p.text)
                } else {
                    color(p.muted_text)
                },
            )
        };
        let mut line = row![
            marker,
            text(label)
                .size(m.ui_font_size)
                .style(style::text_color(tint))
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Center);
        if done || next {
            line = line.push(Space::new().width(Fill)).push(
                text(if done {
                    t!("asama.tamam")
                } else {
                    t!("asama.siradaki")
                })
                .size(m.ui_font_size - 1.0)
                .style(style::text_color(if done {
                    color(p.success)
                } else {
                    color(p.accent_text)
                })),
            );
        }
        line.into()
    });
    card(
        app,
        Icon::Workflow,
        t!("hosgeldin.yol-haritasi"),
        column(rows).spacing(m.space(2)).into(),
        height,
    )
}

#[cfg(test)]
mod split_tests {
    use super::split_path;
    use std::path::Path;

    #[test]
    fn paths_split_at_either_slash() {
        let split = |p: &str| split_path(Path::new(p));
        assert_eq!(
            split(r"C:\okul\ödev.py"),
            (r"C:\okul".into(), "ödev.py".into())
        );
        assert_eq!(split("/home/ali/a.py"), ("/home/ali".into(), "a.py".into()));
        assert_eq!(split("a.py"), (String::new(), "a.py".into()));
    }
}
