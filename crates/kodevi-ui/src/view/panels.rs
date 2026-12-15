//! The side panels opened from the activity bar.

use iced::widget::{Space, button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::{fold_case, t};
use kodevi_theme::ThemeKind;

use crate::app::{Kodevi, Message, Panel, SizeChange};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};
use crate::tree::{self, Item, Tree};

/// Width of the side panel.
const WIDTH: f32 = 264.0;

pub fn view(app: &Kodevi, panel: Panel) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let (title, body) = match panel {
        Panel::Dosyalar => (t!("etkinlik.dosyalar"), files(app)),
        Panel::Ara => (t!("etkinlik.ara"), search(app)),
        Panel::Hatalar => (
            t!("etkinlik.hatalar"),
            super::error_card::errors_tab(app).unwrap_or_else(|| {
                empty_state(
                    app,
                    Icon::CircleCheck,
                    t!("hatalar.bos-baslik"),
                    t!("hatalar.bos-aciklama"),
                    true,
                )
            }),
        ),
        Panel::Ayarlar => (t!("etkinlik.ayarlar"), settings(app)),
        Panel::Rehber => (t!("etkinlik.rehber"), super::guide::view(app)),
    };
    let header = container(
        text(title)
            .size(m.ui_font_size + 2.0)
            .font(fonts::UI_SEMIBOLD)
            .style(style::text_color(color(p.text))),
    )
    // As tall as the tab row beside it, so the title lines up with the tabs.
    .height(Length::Fixed(m.title_bar_height + m.space(2)))
    .align_y(Alignment::Center)
    .padding([0.0, m.space(4)]);

    container(column![header, body])
        .width(Length::Fixed(WIDTH))
        .height(Fill)
        .into()
}

/// The file panel: the student's open folder (or a button to open one),
/// then the bundled examples.
fn files(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let mut content = column![].padding([0.0, m.space(2)]);
    content = match &app.tree {
        Some(tree) => content.extend(folder_rows(app, tree)),
        None => content.push(open_folder(app)),
    };
    content = content.push(Space::new().height(m.space(2)));
    content = content.extend(example_rows(app));
    scrollable(content).height(Fill).into()
}

/// Shown while no folder is open.
fn open_folder(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let label = row![
        icon(Icon::FolderOpen, m.icon_small, color(p.text)),
        text(t!("dosyalar.klasor-ac")).size(m.ui_font_size),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);
    column![
        button(label)
            .width(Fill)
            .padding([m.space(1) + 2.0, m.space(3)])
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::OpenFolder),
        text(t!("dosyalar.klasor-ipucu"))
            .size(m.ui_font_size - 1.0)
            .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(m.space(2))
    .padding([m.space(1), m.space(2)])
    .into()
}

/// The open folder's name with a close button, then its tree.
fn folder_rows<'a>(app: &'a Kodevi, tree: &'a Tree) -> Vec<Element<'a, Message>> {
    let m = metrics();
    let p = style::palette(app.theme);
    let close = button(icon(Icon::Close, m.icon_small, color(p.muted_text)))
        .padding(m.space(1))
        .style(style::icon_button(app.theme))
        .on_press(Message::CloseFolder);
    let header = row![
        icon(Icon::ChevronDown, m.icon_small, color(p.muted_text)),
        icon(Icon::FolderOpen, m.icon_small, color(p.accent_text)),
        text(tree.name())
            .size(m.ui_font_size)
            .font(fonts::UI_MEDIUM)
            .wrapping(text::Wrapping::None)
            .width(Fill),
        close,
    ]
    .spacing(m.space(1) + 2.0)
    .align_y(Alignment::Center)
    .height(Length::Fixed(m.row_height))
    .padding([0.0, m.space(2)]);

    let active = app.active_document().and_then(|d| d.path.as_ref());
    // Each level starts under the folder icon of the level above.
    let step = m.icon_small + m.space(1) + 2.0;
    let indent = |depth: usize| m.space(2) + step * (depth + 1) as f32;
    let mut rows: Vec<Element<'a, Message>> = vec![header.into()];
    for row in tree.rows() {
        let note = |message: String| -> Element<'a, Message> {
            container(
                text(message)
                    .size(m.ui_font_size - 1.0)
                    .style(style::text_color(color(p.muted_text))),
            )
            .height(Length::Fixed(m.row_height))
            .align_y(Alignment::Center)
            .padding(iced::Padding::ZERO.left(indent(row.depth + 1)))
            .into()
        };
        let entry = match row.item {
            Item::Entry(entry) => entry,
            Item::Empty => {
                rows.push(note(t!("dosyalar.klasor-bos").to_string()));
                continue;
            }
            Item::Cut => {
                rows.push(note(
                    t!("dosyalar.fazla-dosya", sayi = tree::MAX_ENTRIES).to_string(),
                ));
                continue;
            }
        };
        let (chevron, kind, message) = if entry.is_dir {
            let open = tree.expanded.contains(&entry.path);
            (
                Some(if open {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                }),
                (
                    if open { Icon::FolderOpen } else { Icon::Folder },
                    p.accent_text,
                ),
                Message::TreeToggle(entry.path.clone()),
            )
        } else {
            let python = entry
                .path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("py") || e.eq_ignore_ascii_case("pyw"));
            (
                None,
                if python {
                    (Icon::FileCode, p.info)
                } else {
                    (Icon::File, p.muted_text)
                },
                Message::TreeOpen(entry.path.clone()),
            )
        };
        let chevron: Element<'a, Message> = match chevron {
            Some(c) => icon(c, m.icon_small, color(p.muted_text)).into(),
            None => Space::new().width(m.icon_small).into(),
        };
        let selected = active == Some(&entry.path);
        rows.push(
            button(
                row![
                    chevron,
                    icon(kind.0, m.icon_small, color(kind.1)),
                    text(entry.name.as_str())
                        .size(m.ui_font_size)
                        .wrapping(text::Wrapping::None),
                ]
                .spacing(m.space(1) + 2.0)
                .align_y(Alignment::Center),
            )
            .width(Fill)
            .height(Length::Fixed(m.row_height))
            .padding(iced::Padding::ZERO.left(indent(row.depth)))
            .clip(true)
            .style(style::row_button(app.theme, selected))
            .on_press(message)
            .into(),
        );
    }
    rows
}

/// The bundled examples, as a fixed folder.
fn example_rows(app: &Kodevi) -> Vec<Element<'_, Message>> {
    let m = metrics();
    let p = style::palette(app.theme);
    let examples = crate::examples::all();
    let folder = row![
        icon(Icon::ChevronDown, m.icon_small, color(p.muted_text)),
        icon(Icon::FolderOpen, m.icon_small, color(p.accent_text)),
        text(t!("dosyalar.ornekler-klasoru"))
            .size(m.ui_font_size)
            .font(fonts::UI_MEDIUM),
        Space::new().width(Fill),
        text(t!("dosyalar.dosya-sayisi", sayi = examples.len()))
            .size(m.ui_font_size - 1.0)
            .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(m.space(1) + 2.0)
    .align_y(Alignment::Center)
    .height(Length::Fixed(m.row_height))
    .padding([0.0, m.space(2)]);

    let files = crate::examples::sorted_by_file_name()
        .into_iter()
        .map(|index| {
            let selected = app.active_document().and_then(|d| d.example) == Some(index);
            button(
                row![
                    icon(Icon::FileCode, m.icon_small, color(p.info)),
                    text(examples[index].file_name).size(m.ui_font_size),
                ]
                .spacing(m.space(2))
                .align_y(Alignment::Center),
            )
            .width(Fill)
            .height(Length::Fixed(m.row_height))
            .padding([0.0, m.space(2) + m.space(6)])
            .style(style::row_button(app.theme, selected))
            .on_press(Message::OpenExample(index))
            .into()
        });
    std::iter::once(folder.into()).chain(files).collect()
}

/// Cuts `line` to at most `max` characters, ending in "…" when cut.
fn shorten(line: &str, max: usize) -> String {
    if line.chars().count() <= max {
        return line.to_string();
    }
    let mut short: String = line.chars().take(max.saturating_sub(1)).collect();
    short.push('…');
    short
}

/// Search in the bundled examples, Turkish-aware: `İ` and `i` match.
fn search(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let field = text_input(t!("ara.yer-tutucu"), &app.search)
        .on_input(Message::SearchChanged)
        .size(m.ui_font_size)
        .padding([m.space(1) + 2.0, m.space(2)])
        .style(style::search_field(app.theme));

    let mut content = column![field]
        .spacing(m.space(3))
        .padding([0.0, m.space(4)]);
    let query = fold_case(app.search.trim());
    if query.is_empty() {
        content = content.push(muted(app, t!("ara.bos").to_string()));
        return content.into();
    }

    let examples = crate::examples::all();
    let mut groups = Vec::new();
    let mut total = 0;
    for index in crate::examples::sorted_by_file_name() {
        let hits: Vec<(usize, &str)> = examples[index]
            .code
            .lines()
            .enumerate()
            .filter(|(_, line)| fold_case(line).contains(&query))
            .collect();
        if !hits.is_empty() {
            total += hits.len();
            groups.push((index, hits));
        }
    }
    if groups.is_empty() {
        content = content.push(muted(app, t!("ara.sonuc-yok", aranan = app.search.trim())));
        return content.into();
    }
    content = content.push(muted(
        app,
        t!("ara.sonuc-sayisi", dosya = groups.len(), sayi = total),
    ));

    // How many code characters fit next to the line number; longer lines
    // end in "…" instead of being cut at the panel edge. JetBrains Mono
    // characters are 0.6 em wide.
    let code_width = WIDTH - 2.0 * m.space(4) - m.space(6) - m.space(1);
    let line_chars = (code_width / (0.6 * (m.ui_font_size - 1.0))).floor() as usize;
    let mut results = column![].spacing(m.space(1));
    for (index, hits) in groups {
        results = results.push(
            row![
                icon(Icon::FileCode, m.icon_small, color(p.info)),
                text(examples[index].file_name)
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM),
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center)
            .height(Length::Fixed(m.row_height))
            .padding([0.0, m.space(2)]),
        );
        for (line_number, line) in hits {
            results = results.push(
                button(
                    row![
                        text(format!("{}", line_number + 1))
                            .size(m.ui_font_size - 1.0)
                            .font(fonts::CODE)
                            .width(Length::Fixed(m.space(6)))
                            .style(style::text_color(color(p.muted_text))),
                        text(shorten(line.trim(), line_chars))
                            .size(m.ui_font_size - 1.0)
                            .font(fonts::CODE)
                            .wrapping(text::Wrapping::None),
                    ]
                    .spacing(m.space(1))
                    .align_y(Alignment::Center),
                )
                .width(Fill)
                .height(Length::Fixed(m.row_height))
                .padding([0.0, m.space(2)])
                .clip(true)
                .style(style::row_button(app.theme, false))
                .on_press(Message::OpenExample(index)),
            );
        }
    }
    column![
        content,
        scrollable(results.padding([m.space(2), m.space(2)])).height(Fill)
    ]
    .into()
}

fn settings(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let group_title = |label: &str| {
        text(label.to_string())
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD)
    };

    let themes = column(
        ThemeKind::ALL
            .into_iter()
            .map(|kind| super::welcome::theme_preview(app, kind)),
    )
    .spacing(m.space(2));

    let size_button = |glyph: &'static str, change: SizeChange| {
        button(container(text(glyph).size(m.ui_font_size + 3.0).font(fonts::CODE)).center(Fill))
            .width(Length::Fixed(m.row_height + m.space(1)))
            .height(Length::Fixed(m.row_height + m.space(1)))
            .padding(0)
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::CodeSize(change))
    };
    let size_row = row![
        size_button("−", SizeChange::Smaller),
        container(
            text(t!("ayarlar.piksel", boyut = app.code_size as u32))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM)
        )
        .center_x(Fill),
        size_button("+", SizeChange::Larger),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);

    let indent_button = |label: &'static str, indent: kodevi_editor::Indent| {
        let kind = if app.editor_config.indent == indent {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        };
        button(container(text(label).size(m.ui_font_size)).center_x(Fill))
            .width(Fill)
            .padding([m.space(1), m.space(2)])
            .style(style::button(app.theme, kind))
            .on_press(Message::SetIndent(indent))
    };
    let indent_row = row![
        indent_button(t!("ayarlar.girinti-4"), kodevi_editor::Indent::Spaces(4)),
        indent_button(t!("ayarlar.girinti-2"), kodevi_editor::Indent::Spaces(2)),
        indent_button(t!("ayarlar.girinti-sekme"), kodevi_editor::Indent::Tab),
    ]
    .spacing(m.space(2));
    let auto_close = checkbox(app.editor_config.auto_close)
        .label(t!("ayarlar.otomatik-kapat"))
        .size(m.ui_font_size + 2.0)
        .text_size(m.ui_font_size)
        .on_toggle(Message::SetAutoClose);
    let risk_tips = checkbox(app.risk_tips)
        .label(t!("ayarlar.riskli-kod"))
        .size(m.ui_font_size + 2.0)
        .text_size(m.ui_font_size)
        .on_toggle(Message::SetRiskTips);

    scrollable(
        column![
            group_title(t!("ayarlar.gorunum")),
            muted(app, t!("ayarlar.tema-aciklama").to_string()),
            themes,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.kod-boyutu")),
            muted(app, t!("ayarlar.kod-boyutu-aciklama").to_string()),
            size_row,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.yazarken")),
            muted(app, t!("ayarlar.girinti-aciklama").to_string()),
            indent_row,
            auto_close,
            Space::new().height(m.space(3)),
            group_title(t!("ayarlar.calistirma")),
            muted(app, t!("ayarlar.riskli-kod-aciklama").to_string()),
            risk_tips,
            Space::new().height(m.space(3)),
            super::update::settings_group(app),
            button(text(t!("hakkinda.dugme")).size(m.ui_font_size))
                .padding([m.space(2), m.space(3)])
                .style(style::button(app.theme, ButtonKind::Secondary))
                .on_press(Message::AboutOpen),
        ]
        .extend(app.can_uninstall.then(|| {
            column![
                Space::new().height(m.space(3)),
                group_title(t!("kaldir.baslik")),
                muted(app, t!("kaldir.aciklama").to_string()),
                button(text(t!("kaldir.dugme")).size(m.ui_font_size))
                    .padding([m.space(2), m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Secondary))
                    .on_press(Message::UninstallAsk),
            ]
            .spacing(m.space(3))
            .into()
        }))
        .spacing(m.space(3))
        // A little room under the panel title and after the last group.
        .padding(
            iced::Padding::ZERO
                .horizontal(m.space(4))
                .top(m.space(1))
                .bottom(m.space(4)),
        ),
    )
    // Same background as the other side panels and the panel title above.
    .height(Fill)
    .into()
}

fn empty_state<'a>(
    app: &Kodevi,
    glyph: Icon,
    title: &'a str,
    body: &'a str,
    good: bool,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let tint = if good {
        color(p.success)
    } else {
        color(p.accent_text)
    };
    container(
        column![
            container(icon(glyph, m.icon_large + m.space(2), tint))
                .padding(m.space(3))
                .style(style::surface(color(p.hover), None, m.radius_panel)),
            text(title)
                .size(m.ui_font_size + 1.0)
                .font(fonts::UI_SEMIBOLD),
            text(body)
                .size(m.ui_font_size)
                .line_height(m.ui_line_height)
                .align_x(Alignment::Center)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(3))
        .align_x(Alignment::Center),
    )
    .padding([m.space(10), m.space(5)])
    .width(Fill)
    .into()
}

fn muted<'a>(app: &Kodevi, label: String) -> Element<'a, Message> {
    let p = style::palette(app.theme);
    text(label)
        .size(metrics().ui_font_size)
        .line_height(metrics().ui_line_height)
        .style(style::text_color(color(p.muted_text)))
        .into()
}

#[cfg(test)]
mod tests {
    use super::shorten;

    #[test]
    fn long_lines_end_in_an_ellipsis() {
        assert_eq!(shorten("toplam = 0", 20), "toplam = 0");
        assert_eq!(shorten("print(\"1'den\", n)", 8), "print(\"…");
        assert_eq!(shorten("çğışöü", 4).chars().count(), 4);
    }
}
