//! The welcome tab: what Kodevi is, quick actions, example programs, a tip,
//! the theme choice and the roadmap.

use iced::widget::{Space, button, column, container, row, scrollable, svg, text};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::{t, tr_upper};
use kodevi_theme::ThemeKind;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, color, metrics};

const LOGO_SVG: &[u8] = include_bytes!("../../../../assets/logo/kodevi.svg");
/// Width of the right column on wide windows.
const SIDE_COLUMN: f32 = 344.0;

pub fn view(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);

    let left = column![
        hero(app),
        Space::new().height(m.space(8)),
        section_title(app, t!("hosgeldin.basla")),
        actions(app),
        Space::new().height(m.space(8)),
        section_title(app, t!("hosgeldin.ornekler")),
        text(t!("hosgeldin.ornekler-aciklama"))
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text))),
        Space::new().height(m.space(1)),
        examples(app),
    ]
    .spacing(m.space(2))
    .width(Fill);

    let right = column![tip_card(app), themes_card(app), roadmap_card(app)]
        .spacing(m.space(4))
        .width(Length::Fixed(SIDE_COLUMN));

    let page = container(row![left, right].spacing(m.space(12)))
        .max_width(1040)
        .padding([m.space(12), m.space(12)]);

    container(scrollable(container(page).center_x(Fill)).height(Fill))
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.editor), None, 0.0))
        .into()
}

fn hero(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    row![
        svg(svg::Handle::from_memory(LOGO_SVG))
            .width(m.logo_size)
            .height(m.logo_size),
        column![
            text(t!("hosgeldin.baslik"))
                .size(m.title_font_size + 4.0)
                .font(fonts::UI_SEMIBOLD),
            text(t!("uygulama.slogan"))
                .size(m.ui_font_size + 3.0)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(1)),
    ]
    .spacing(m.space(5))
    .align_y(Alignment::Center)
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
    row(keys.split(' ').map(|k| {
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

/// Quick actions. Files and folders arrive with the editor in milestone M1
/// and flowcharts in M5, so these are marked "Yakında" instead of doing
/// nothing silently.
fn actions(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let action = |glyph: Icon, label: &'static str, keys: &'static str| -> Element<'_, Message> {
        let badge = container(
            text(t!("hosgeldin.yakinda"))
                .size(m.ui_font_size - 1.0)
                .style(style::text_color(color(p.muted_text))),
        )
        .padding([1.0, m.space(2)])
        .style(style::surface(color(p.hover), None, m.radius_small));
        container(
            row![
                icon(glyph, m.icon_large, color(p.accent_text)),
                text(label)
                    .size(m.ui_font_size + 1.0)
                    .font(fonts::UI_MEDIUM),
                badge,
                Space::new().width(Fill),
                key_caps(app, keys),
            ]
            .spacing(m.space(3))
            .align_y(Alignment::Center),
        )
        .padding([m.space(2), m.space(3)])
        .height(Length::Fixed(m.row_height + m.space(3)))
        .into()
    };
    column![
        action(Icon::FilePlus, t!("hosgeldin.yeni-dosya"), "Ctrl N"),
        action(Icon::FolderOpen, t!("hosgeldin.klasor-ac"), "Ctrl K O"),
        action(Icon::Workflow, t!("hosgeldin.akis-ciz"), "Ctrl Shift A"),
    ]
    .into()
}

/// The example programs as a two-column grid of compact cards.
fn examples(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let items: Vec<Element<'_, Message>> = crate::examples::all()
        .into_iter()
        .enumerate()
        .map(|(index, example)| {
            button(
                row![
                    container(icon(Icon::FileCode, m.icon_large, color(p.accent_text)))
                        .padding(m.space(2))
                        .style(style::surface(color(p.hover), None, m.radius_small)),
                    column![
                        text(example.title)
                            .size(m.ui_font_size + 1.0)
                            .font(fonts::UI_MEDIUM),
                        text(example.description)
                            .size(m.ui_font_size)
                            .style(style::text_color(color(p.muted_text))),
                    ]
                    .spacing(2),
                ]
                .spacing(m.space(3))
                .align_y(Alignment::Center),
            )
            .width(Fill)
            .padding([m.space(3), m.space(3)])
            .style(style::card_button(app.theme, false))
            .on_press(Message::OpenExample(index))
            .into()
        })
        .collect();

    let mut grid = column![].spacing(m.space(3));
    let mut items = items.into_iter();
    while let Some(first) = items.next() {
        let second: Element<'_, Message> = items
            .next()
            .unwrap_or_else(|| Space::new().width(Fill).into());
        grid = grid.push(row![first, second].spacing(m.space(3)));
    }
    grid.into()
}

/// A bordered card with an optional title.
fn card<'a>(
    app: &Kodevi,
    glyph: Icon,
    title: &'a str,
    body: Element<'a, Message>,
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
        .spacing(m.space(3)),
    )
    .padding(m.space(4))
    .width(Fill)
    .style(style::surface(
        color(p.panel),
        Some(color(p.border)),
        m.radius_panel,
    ))
    .into()
}

fn tip_card(app: &Kodevi) -> Element<'_, Message> {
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
    )
}

fn themes_card(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let previews = row(ThemeKind::ALL
        .into_iter()
        .map(|kind| theme_preview(app, kind)))
    .spacing(m.space(2))
    .height(Length::Fixed(104.0));
    card(app, Icon::Braces, t!("hosgeldin.gorunum"), previews.into())
}

/// A tiny picture of a theme: its panel, editor and three lines of colored
/// code. Clicking it switches the theme instantly.
pub(crate) fn theme_preview(app: &Kodevi, kind: ThemeKind) -> Element<'_, Message> {
    let m = metrics();
    let tp = style::palette(kind);
    let selected = app.theme == kind;
    let bar = |c: iced::Color, width: f32| {
        container(Space::new())
            .width(Length::Fixed(width))
            .height(Length::Fixed(4.0))
            .style(style::surface(c, None, 2.0))
    };
    let code = column![
        row![
            bar(color(tp.syntax.keyword), 10.0),
            bar(color(tp.syntax.function), 22.0)
        ]
        .spacing(3),
        row![
            Space::new().width(6),
            bar(color(tp.text), 12.0),
            bar(color(tp.syntax.string), 16.0)
        ]
        .spacing(3),
        row![
            Space::new().width(6),
            bar(color(tp.syntax.builtin), 14.0),
            bar(color(tp.syntax.number), 6.0)
        ]
        .spacing(3),
        row![bar(color(tp.syntax.comment), 30.0)].spacing(3),
    ]
    .spacing(4);
    let picture = row![
        container(Space::new())
            .width(Length::Fixed(10.0))
            .height(Fill)
            .style(style::surface(color(tp.panel), None, 0.0)),
        container(code)
            .padding(6)
            .width(Fill)
            .height(Fill)
            .style(style::surface(color(tp.editor), None, 0.0)),
    ]
    .height(Length::Fixed(52.0));
    let picture = container(picture)
        .style(style::surface(
            color(tp.background),
            Some(color(tp.border)),
            m.radius_small,
        ))
        .clip(true);

    button(
        column![
            picture,
            text(crate::theme_name(kind)).size(m.ui_font_size - 1.0)
        ]
        .spacing(m.space(2))
        .align_x(Alignment::Center),
    )
    .width(Fill)
    .height(Fill)
    .padding(m.space(1) + 2.0)
    .style(style::card_button(app.theme, selected))
    .on_press(Message::ThemeSelected(kind))
    .into()
}

fn roadmap_card(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    // Milestone M0 is the one this build delivers; M1 is next.
    let steps = [
        (t!("asama.temel"), true),
        (t!("asama.editor"), false),
        (t!("asama.calistirma"), false),
        (t!("asama.hata-yardimcisi"), false),
        (t!("asama.akis"), false),
        (t!("asama.kurulum"), false),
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
    )
}
