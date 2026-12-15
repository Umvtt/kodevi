//! The frame around the content: activity bar, tab bar, bottom panel and
//! status bar.

use iced::widget::{Space, button, column, container, row, scrollable, svg, text, tooltip};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use super::horizontal_line;
use crate::app::{BottomTab, Kodevi, Message, Panel, Tab};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

const LOGO_SVG: &[u8] = include_bytes!("../../../../assets/logo/kodevi.svg");

/// The rail on the left: every item has an icon and its name under it, so
/// a student never has to guess what an icon means. The open panel's item
/// has a soft accent fill.
pub fn activity_bar(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let item_width = m.activity_bar_width - m.space(2);

    let item = |panel: Panel,
                glyph: Icon,
                name: &'static str,
                short: &'static str,
                keys: &'static str|
     -> Element<'_, Message> {
        let active = app.panel == Some(panel);
        let content = column![
            icon(
                glyph,
                m.icon_large,
                if active {
                    color(p.accent_text)
                } else {
                    color(p.muted_text)
                }
            ),
            text(short)
                .size(m.ui_font_size - 2.0)
                .font(if active { fonts::UI_MEDIUM } else { fonts::UI })
                .style(style::text_color(if active {
                    color(p.text)
                } else {
                    color(p.muted_text)
                })),
        ]
        .spacing(m.space(1))
        .align_x(Alignment::Center);
        let item = button(container(content).center(Fill))
            .width(Length::Fixed(item_width))
            .height(Length::Fixed(m.row_height * 2.0))
            .padding(0)
            .style(style::rail_button(app.theme, active))
            .on_press(Message::TogglePanel(panel));
        let tip =
            container(text(t!("etkinlik.ipucu", ad = name, kisayol = keys)).size(m.ui_font_size))
                .padding([m.space(1), m.space(2)])
                .style(style::floating(app.theme));
        tooltip(item, tip, tooltip::Position::Right).into()
    };

    // The logo is the way home: it opens the Hoş geldin tab.
    let logo = tooltip(
        button(
            svg(svg::Handle::from_memory(LOGO_SVG))
                .width(m.icon_large + m.space(2))
                .height(m.icon_large + m.space(2)),
        )
        .padding(m.space(1))
        .style(style::icon_button(app.theme))
        .on_press(Message::ShowWelcome),
        container(text(t!("etkinlik.ana-sayfa")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        tooltip::Position::Right,
    );

    let column = column![
        logo,
        item(
            Panel::Dosyalar,
            Icon::Files,
            t!("etkinlik.dosyalar"),
            t!("etkinlik.dosyalar"),
            "Ctrl+Shift+E"
        ),
        item(
            Panel::Ara,
            Icon::Search,
            t!("etkinlik.ara"),
            t!("etkinlik.ara"),
            "Ctrl+Shift+F"
        ),
        item(
            Panel::Hatalar,
            Icon::CircleAlert,
            t!("etkinlik.hatalar"),
            t!("etkinlik.hatalar"),
            "Ctrl+Shift+M"
        ),
        item(
            Panel::Rehber,
            Icon::BookOpen,
            t!("etkinlik.rehber"),
            t!("etkinlik.rehber-ipucu"),
            "Ctrl+Shift+R"
        ),
        item(
            Panel::Alistirmalar,
            Icon::GraduationCap,
            t!("etkinlik.alistirmalar"),
            t!("etkinlik.alistirmalar"),
            "Ctrl+Shift+L"
        ),
        Space::new().height(Fill),
        item(
            Panel::Ayarlar,
            Icon::Settings,
            t!("etkinlik.ayarlar"),
            t!("etkinlik.ayarlar"),
            "Ctrl+,"
        ),
    ]
    .spacing(m.space(1))
    .align_x(Alignment::Center)
    .padding([m.space(2), 0.0]);

    container(column)
        .width(Length::Fixed(m.activity_bar_width))
        .height(Fill)
        .into()
}

/// The top row: the open files as pills, then Kaydet and the big Çalıştır
/// button, always in the same place.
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
                    .style(style::text_color(color(p.accent_text))),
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
                .font(if active { fonts::UI_MEDIUM } else { fonts::UI })
                .style(style::text_color(fg))
                .wrapping(text::Wrapping::None),
            close,
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center);
        button(container(label).height(Fill).align_y(Alignment::Center))
            .padding([0.0, m.space(2) + 2.0])
            .height(Length::Fixed(m.row_height + m.space(1)))
            .style(style::tab_pill(app.theme, active))
            .on_press(Message::SelectTab(index))
            .into()
    });
    // Many open files scroll sideways instead of pushing the buttons away.
    let tabs = scrollable(row(tabs).spacing(m.space(1)).align_y(Alignment::Center))
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::hidden(),
        ))
        .width(Fill);

    let has_file = app.active_document().is_some();
    let action = |glyph: Icon,
                  label: &'static str,
                  hint: &'static str,
                  kind: ButtonKind,
                  message: Message|
     -> Element<'_, Message> {
        let tint = match kind {
            ButtonKind::Primary => color(p.on_accent),
            _ => color(p.text),
        };
        let content = row![
            icon(glyph, m.icon_small, tint),
            text(label).size(m.ui_font_size).font(fonts::UI_MEDIUM),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center);
        tooltip(
            button(container(content).height(Fill).align_y(Alignment::Center))
                .padding([0.0, m.space(3)])
                .height(Length::Fixed(m.row_height + m.space(1)))
                .style(style::button(app.theme, kind))
                .on_press_maybe(has_file.then_some(message)),
            container(text(hint).size(m.ui_font_size))
                .padding([m.space(1), m.space(2)])
                .style(style::floating(app.theme)),
            tooltip::Position::Bottom,
        )
        .into()
    };

    let mut top = row![];
    if has_file {
        top = top.push(super::flow::mode_switch(app));
    }
    top = top.push(tabs);
    if app.presenting.is_some() {
        let content = row![
            icon(Icon::Close, m.icon_small, color(p.text)),
            text(t!("sunum.cik"))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center);
        top = top.push(
            button(container(content).height(Fill).align_y(Alignment::Center))
                .padding([0.0, m.space(3)])
                .height(Length::Fixed(m.row_height + m.space(1)))
                .style(style::button(app.theme, ButtonKind::Ghost))
                .on_press(Message::TogglePresentation),
        );
    }
    top.push(action(
        Icon::Save,
        t!("ust.kaydet"),
        t!("ust.kaydet-ipucu"),
        ButtonKind::Secondary,
        Message::Save,
    ))
    .push(if app.running.is_some() {
        action(
            Icon::Square,
            t!("ust.durdur"),
            t!("ust.durdur-ipucu"),
            ButtonKind::Primary,
            Message::Stop,
        )
    } else {
        action(
            Icon::Play,
            t!("ust.calistir"),
            t!("ust.calistir-ipucu"),
            ButtonKind::Primary,
            Message::Run,
        )
    })
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .height(Length::Fixed(m.title_bar_height + m.space(2)))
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
        button(
            container(
                text(label)
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM)
                    .style(style::text_color(fg)),
            )
            .height(Fill)
            .align_y(Alignment::Center),
        )
        .padding([0.0, m.space(3)])
        .height(Length::Fixed(m.row_height))
        .style(style::row_button(app.theme, active))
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
        tab(BottomTab::IzTablosu, t!("alt-panel.iz-tablosu")),
        tab(BottomTab::HizliDene, t!("alt-panel.hizli-dene")),
        Space::new().width(Fill),
    ]
    .extend(super::output::status(app))
    .push(tooltip(
        button(icon(toggle_icon, m.icon_small, color(p.muted_text)))
            .padding(m.space(1))
            .style(style::icon_button(app.theme))
            .on_press(Message::ToggleBottomPanel),
        container(text(t!("alt-panel.gizle")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        tooltip::Position::Left,
    ))
    .spacing(m.space(1))
    .align_y(Alignment::Center)
    .padding([m.space(1), m.space(2)]);

    let mut panel = column![header];
    let printed = app
        .bottom_open
        .then(|| match app.bottom_tab {
            BottomTab::Cikti => super::output::view(app),
            BottomTab::Hatalar => super::error_card::errors_tab(app),
            BottomTab::Degiskenler => super::error_card::variables_tab(app),
            BottomTab::IzTablosu => super::trace::trace_tab(app),
            BottomTab::HizliDene => Some(super::quick::quick_tab(app)),
        })
        .flatten();
    if let Some(printed) = printed {
        panel = panel.push(horizontal_line(color(p.border)));
        panel = panel.push(container(printed).height(Length::Fixed(m.row_height * 7.0)));
    } else if app.bottom_open {
        let (glyph, message) = match app.bottom_tab {
            BottomTab::Cikti => (Icon::Terminal, t!("alt-panel.cikti-bos")),
            BottomTab::Hatalar => (Icon::CircleCheck, t!("alt-panel.hatalar-bos")),
            BottomTab::Degiskenler => (Icon::Variable, t!("alt-panel.degiskenler-bos")),
            BottomTab::IzTablosu => (Icon::StepForward, t!("alt-panel.iz-tablosu-bos")),
            // Never empty: the tab always has its box.
            BottomTab::HizliDene => (Icon::Terminal, t!("alt-panel.hizli-dene")),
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
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_panel,
        ))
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

    container(
        row![left, Space::new().width(Fill)]
            .push(super::update::status_item(app))
            .push(theme_button)
            .push(version)
            .spacing(m.space(1))
            .align_y(Alignment::Center),
    )
    .padding([0.0, m.space(2)])
    .height(Length::Fixed(m.status_bar_height))
    .width(Fill)
    .align_y(Alignment::Center)
    .into()
}
