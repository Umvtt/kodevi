//! The frame around the content: activity bar, tab bar, bottom panel and
//! status bar.

use iced::widget::{Space, button, column, container, row, svg, text, tooltip};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use super::{horizontal_line, vertical_line};
use crate::app::{BottomTab, Kodevi, Message, Panel, Tab};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

const LOGO_SVG: &[u8] = include_bytes!("../../../../assets/logo/kodevi.svg");

/// The narrow rail on the left. The active item has an accent bar.
pub fn activity_bar(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let item_size = m.activity_bar_width - m.space(2);

    let item = |panel: Panel,
                glyph: Icon,
                name: &'static str,
                keys: &'static str|
     -> Element<'_, Message> {
        let active = app.panel == Some(panel);
        let tint = if active {
            color(p.text)
        } else {
            color(p.muted_text)
        };
        let marker = container(Space::new())
            .width(Length::Fixed(m.focus_ring))
            .height(Length::Fixed(m.icon_large + m.space(2)))
            .style(style::surface(
                if active {
                    color(p.accent)
                } else {
                    iced::Color::TRANSPARENT
                },
                None,
                0.0,
            ));
        let icon_button = button(container(icon(glyph, m.icon_large, tint)).center(Fill))
            .width(Length::Fixed(item_size))
            .height(Length::Fixed(item_size))
            .padding(0)
            .style(style::icon_button(app.theme))
            .on_press(Message::TogglePanel(panel));
        let tip =
            container(text(t!("etkinlik.ipucu", ad = name, kisayol = keys)).size(m.ui_font_size))
                .padding([m.space(1), m.space(2)])
                .style(style::floating(app.theme));
        row![
            marker,
            Space::new().width(Length::Fixed(m.space(1) - m.focus_ring)),
            tooltip(icon_button, tip, tooltip::Position::Right)
        ]
        .align_y(Alignment::Center)
        .into()
    };

    // The logo sits in the same box as the items, and the space above it
    // equals the space below the settings item.
    let logo = container(
        svg(svg::Handle::from_memory(LOGO_SVG))
            .width(m.icon_large + m.space(1))
            .height(m.icon_large + m.space(1)),
    )
    .center_x(Fill)
    .height(Length::Fixed(item_size))
    .align_y(Alignment::Center);

    let column = column![
        logo,
        item(
            Panel::Dosyalar,
            Icon::Files,
            t!("etkinlik.dosyalar"),
            "Ctrl+Shift+E"
        ),
        item(Panel::Ara, Icon::Search, t!("etkinlik.ara"), "Ctrl+Shift+F"),
        item(
            Panel::Akis,
            Icon::Workflow,
            t!("etkinlik.akis"),
            "Ctrl+Shift+A"
        ),
        item(
            Panel::Hatalar,
            Icon::CircleAlert,
            t!("etkinlik.hatalar"),
            "Ctrl+Shift+M"
        ),
        Space::new().height(Fill),
        item(
            Panel::Ayarlar,
            Icon::Settings,
            t!("etkinlik.ayarlar"),
            "Ctrl+,"
        ),
    ]
    .spacing(m.space(1))
    .padding([m.space(1), 0.0]);

    container(column)
        .width(Length::Fixed(m.activity_bar_width))
        .height(Fill)
        .style(style::surface(color(p.background), None, 0.0))
        .into()
}

/// Flat tabs; the active one sits on the editor color with a 2 px accent
/// line on top.
pub fn tab_bar(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let tabs = app.tabs.iter().enumerate().map(|(index, tab)| {
        let active = index == app.active_tab;
        let (glyph, label, modified) = match tab {
            Tab::Welcome => (Icon::House, t!("hosgeldin.sekme"), false),
            Tab::Document(id) => match app.document(*id) {
                Some(doc) => (Icon::FileCode, doc.name.as_str(), doc.is_modified()),
                None => (Icon::FileCode, "", false),
            },
        };
        let fg = if active {
            color(p.text)
        } else {
            color(p.muted_text)
        };
        let close: Element<'_, Message> = if modified {
            // A dot means unsaved changes, as in most editors.
            container(
                text("●")
                    .size(m.ui_font_size - 2.0)
                    .style(style::text_color(fg)),
            )
            .width(m.icon_small - 2.0 + 4.0)
            .align_x(Alignment::Center)
            .into()
        } else {
            icon(Icon::Close, m.icon_small - 2.0, fg).into()
        };
        let close = button(close)
            .padding(2)
            .style(style::icon_button(app.theme))
            .on_press(Message::CloseTab(index));
        let hint = if modified {
            t!("sekme.degisti")
        } else {
            t!("sekme.kapat")
        };
        let close = tooltip(
            close,
            container(text(hint).size(m.ui_font_size))
                .padding([m.space(1), m.space(2)])
                .style(style::floating(app.theme)),
            tooltip::Position::Bottom,
        );
        let label = row![
            icon(
                glyph,
                m.icon_small,
                if active { color(p.accent_text) } else { fg }
            ),
            text(label)
                .size(m.ui_font_size)
                .style(style::text_color(fg)),
            close,
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center);

        let top_line = container(Space::new())
            .width(Fill)
            .height(Length::Fixed(m.focus_ring))
            .style(style::surface(
                if active {
                    color(p.accent)
                } else {
                    iced::Color::TRANSPARENT
                },
                None,
                0.0,
            ));
        let body = button(container(label).height(Fill).align_y(Alignment::Center))
            .padding([0.0, m.space(3)])
            .height(Length::Fixed(m.title_bar_height - m.focus_ring))
            .style(move |_, _| button::Style {
                background: Some(
                    if active {
                        color(p.editor)
                    } else {
                        color(p.panel)
                    }
                    .into(),
                ),
                text_color: fg,
                ..button::Style::default()
            })
            .on_press(Message::SelectTab(index));
        let tab = column![top_line, body].width(Length::Shrink);
        row![tab, vertical_line(color(p.border))].into()
    });

    let bar = row(tabs).height(Length::Fixed(m.title_bar_height));
    column![
        container(bar)
            .width(Fill)
            .style(style::surface(color(p.panel), None, 0.0)),
        horizontal_line(color(p.border)),
    ]
    .into()
}

/// Output, problems and variables. Program running arrives in milestone M2,
/// so each tab explains what will appear there.
pub fn bottom_panel(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);

    let tab = |which: BottomTab, label: &'static str| -> Element<'_, Message> {
        let active = app.bottom_open && app.bottom_tab == which;
        let fg = if active {
            color(p.text)
        } else {
            color(p.muted_text)
        };
        let underline = container(Space::new())
            .width(Fill)
            .height(Length::Fixed(m.focus_ring))
            .style(style::surface(
                if active {
                    color(p.accent)
                } else {
                    iced::Color::TRANSPARENT
                },
                None,
                0.0,
            ));
        button(
            column![
                container(
                    text(label)
                        .size(m.ui_font_size)
                        .font(fonts::UI_MEDIUM)
                        .style(style::text_color(fg))
                )
                .height(Length::Fixed(m.row_height + m.space(1)))
                .align_y(Alignment::Center),
                underline
            ]
            .width(Length::Shrink),
        )
        .padding([0.0, m.space(1)])
        .style(|_, _| button::Style::default())
        .on_press(Message::SelectBottomTab(which))
        .into()
    };

    let toggle_icon = if app.bottom_open {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let header = row![
        tab(BottomTab::Cikti, t!("alt-panel.cikti")),
        tab(BottomTab::Hatalar, t!("alt-panel.hatalar")),
        tab(BottomTab::Degiskenler, t!("alt-panel.degiskenler")),
        Space::new().width(Fill),
        tooltip(
            button(icon(toggle_icon, m.icon_small, color(p.muted_text)))
                .padding(m.space(1))
                .style(style::icon_button(app.theme))
                .on_press(Message::ToggleBottomPanel),
            container(text(t!("alt-panel.gizle")).size(m.ui_font_size))
                .padding([m.space(1), m.space(2)])
                .style(style::floating(app.theme)),
            tooltip::Position::Left,
        ),
    ]
    .spacing(m.space(3))
    .align_y(Alignment::End)
    .padding([0.0, m.space(3)]);

    let mut panel = column![horizontal_line(color(p.border)), header];
    if app.bottom_open {
        let (glyph, message) = match app.bottom_tab {
            BottomTab::Cikti => (Icon::Terminal, t!("alt-panel.cikti-bos")),
            BottomTab::Hatalar => (Icon::CircleCheck, t!("alt-panel.hatalar-bos")),
            BottomTab::Degiskenler => (Icon::Variable, t!("alt-panel.degiskenler-bos")),
        };
        let tint = if app.bottom_tab == BottomTab::Hatalar {
            color(p.success)
        } else {
            color(p.muted_text)
        };
        panel = panel.push(horizontal_line(color(p.border)));
        panel = panel.push(
            container(
                row![
                    icon(glyph, m.icon_large, tint),
                    text(message)
                        .size(m.ui_font_size)
                        .style(style::text_color(color(p.muted_text))),
                ]
                .spacing(m.space(3))
                .align_y(Alignment::Center),
            )
            .padding([m.space(4), m.space(4)])
            .height(Length::Fixed(m.row_height * 4.0)),
        );
    }
    container(panel)
        .width(Fill)
        .style(style::surface(color(p.panel), None, 0.0))
        .into()
}

/// The status bar: file facts on the left; update, theme and version on the right.
pub fn status_bar(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let item = |label: String| -> Element<'_, Message> {
        container(
            text(label)
                .size(m.ui_font_size)
                .style(style::text_color(color(p.muted_text))),
        )
        .padding([0.0, m.space(2)])
        .into()
    };

    let mut left = row![].align_y(Alignment::Center);
    if let Some(doc) = app.active_document() {
        let editor = &doc.editor;
        let head = editor.selections().primary().head;
        let at = editor.position(head);
        let indent = match editor.config.indent {
            kodevi_editor::Indent::Spaces(n) => t!("durum.girinti", sayi = n),
            kodevi_editor::Indent::Tab => t!("durum.girinti-sekme").to_string(),
        };
        left = left
            .push(item(t!(
                "durum.satir-sutun",
                satir = at.line + 1,
                sutun = editor.visual_column(head) + 1
            )))
            .push(item(indent))
            .push(item(doc.encoding.label().to_string()))
            .push(item(doc.line_ending.label().to_string()))
            .push(item(t!("durum.dil").to_string()));
    }

    let theme_button = tooltip(
        button(
            container(
                row![
                    icon(Icon::Braces, m.icon_small - 2.0, color(p.muted_text)),
                    text(crate::theme_name(app.theme)).size(m.ui_font_size)
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center),
            )
            .height(Fill)
            .align_y(Alignment::Center),
        )
        .padding([0.0, m.space(2)])
        .height(Length::Fixed(m.status_bar_height - m.space(1)))
        .style(style::button(app.theme, ButtonKind::Ghost))
        .on_press(Message::NextTheme),
        container(text(t!("tema.degistir-ipucu")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        tooltip::Position::Top,
    );
    let version = item(t!("durum.surum", surum = env!("CARGO_PKG_VERSION")));

    column![
        horizontal_line(color(p.border)),
        container(
            row![left, Space::new().width(Fill)]
                .push(super::update::status_item(app))
                .push(theme_button)
                .push(version)
                .spacing(m.space(1))
                .align_y(Alignment::Center),
        )
        .padding([0.0, m.space(2)])
        .height(Length::Fixed(m.status_bar_height - m.border))
        .width(Fill)
        .align_y(Alignment::Center)
        .style(style::surface(color(p.panel), None, 0.0)),
    ]
    .into()
}
