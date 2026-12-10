//! The bar above the code: find and replace (Ctrl+F, Ctrl+H) or go to a
//! line (Ctrl+G).

use std::ops::Range;

use iced::widget::{Id, Space, button, container, row, text, text_input, tooltip};
use iced::{Alignment, Element, Fill, Length, Task};
use kodevi_editor::search::Query;
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

#[derive(Debug, Clone, PartialEq)]
pub enum Bar {
    Find(FindBar),
    /// The line number typed so far.
    GoTo(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindOption {
    CaseSensitive,
    WholeWord,
    Regex,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindBar {
    pub query: Query,
    pub replacement: String,
    pub show_replace: bool,
    pub matches: Vec<Range<usize>>,
    /// The regular expression does not compile.
    pub invalid: bool,
    /// How many places "Tümünü değiştir" changed last time.
    pub replaced: Option<usize>,
    /// The document and revision the matches belong to.
    pub computed_for: Option<(u64, u64)>,
    /// The query or options changed since the matches were computed.
    pub stale: bool,
}

impl FindBar {
    pub fn toggle(&mut self, option: FindOption) {
        let flag = match option {
            FindOption::CaseSensitive => &mut self.query.case_sensitive,
            FindOption::WholeWord => &mut self.query.whole_word,
            FindOption::Regex => &mut self.query.regex,
        };
        *flag = !*flag;
        self.stale = true;
    }
}

fn input_id() -> Id {
    Id::new("kodevi-bul")
}

/// Moves the keyboard to the bar's first field and selects its text.
pub fn focus_input() -> Task<Message> {
    Task::batch([
        iced::widget::operation::focus(input_id()),
        iced::widget::operation::select_all(input_id()),
    ])
}

pub fn view(app: &Kodevi) -> Option<Element<'_, Message>> {
    let bar = app.bar.as_ref()?;
    let doc = app.active_document()?;
    let m = metrics();
    let p = style::palette(app.theme);
    let field_width = Length::Fixed(260.0);
    let small = |label: String| {
        text(label)
            .size(m.ui_font_size - 1.0)
            .style(style::text_color(color(p.muted_text)))
    };
    let tip =
        |content: Element<'static, Message>, label: &'static str| -> Element<'static, Message> {
            tooltip(
                content,
                container(text(label).size(m.ui_font_size))
                    .padding([m.space(1), m.space(2)])
                    .style(style::floating(app.theme)),
                tooltip::Position::Bottom,
            )
            .into()
        };
    let close = tip(
        button(icon(Icon::Close, m.icon_small - 2.0, color(p.muted_text)))
            .padding(m.space(1))
            .style(style::icon_button(app.theme))
            .on_press(Message::CloseBar)
            .into(),
        t!("bul.kapat"),
    );

    let content: Element<'_, Message> = match bar {
        Bar::GoTo(value) => row![
            small(t!("bul.satira-git").to_string()),
            text_input(&t!("bul.satir-ipucu", sayi = doc.editor.len_lines()), value)
                .id(input_id())
                .on_input(Message::GoToInput)
                .on_submit(Message::GoToSubmit)
                .size(m.ui_font_size)
                .padding([m.space(1), m.space(2)])
                .width(Length::Fixed(160.0))
                .style(style::search_field(app.theme)),
            Space::new().width(Fill),
            close,
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center)
        .into(),
        Bar::Find(find) => {
            let toggle = |label: &'static str, on: bool, option: FindOption, hint: &'static str| {
                tip(
                    button(text(label).size(m.ui_font_size - 1.0).font(fonts::CODE))
                        .padding([2.0, m.space(1) + 2.0])
                        .style(style::button(
                            app.theme,
                            if on {
                                ButtonKind::Primary
                            } else {
                                ButtonKind::Ghost
                            },
                        ))
                        .on_press(Message::FindToggle(option))
                        .into(),
                    hint,
                )
            };
            let primary = doc.editor.selections().primary().range();
            let count = if find.invalid {
                t!("bul.gecersiz").to_string()
            } else if find.query.text.is_empty() {
                String::new()
            } else if find.matches.is_empty() {
                t!("bul.sonuc-yok").to_string()
            } else {
                match find.matches.iter().position(|r| *r == primary) {
                    Some(i) => t!("bul.kacinci", sira = i + 1, toplam = find.matches.len()),
                    None => t!("bul.sonuc", sayi = find.matches.len()),
                }
            };
            let arrow = |glyph: Icon, message: Message, hint: &'static str| {
                tip(
                    button(icon(glyph, m.icon_small, color(p.text)))
                        .padding(m.space(1))
                        .style(style::icon_button(app.theme))
                        .on_press(message)
                        .into(),
                    hint,
                )
            };
            let find_row = row![
                text_input(t!("bul.bul-ipucu"), &find.query.text)
                    .id(input_id())
                    .on_input(Message::FindQuery)
                    .on_submit(Message::FindNext)
                    .size(m.ui_font_size)
                    .padding([m.space(1), m.space(2)])
                    .width(field_width)
                    .style(style::search_field(app.theme)),
                toggle(
                    "Aa",
                    find.query.case_sensitive,
                    FindOption::CaseSensitive,
                    t!("bul.buyuk-kucuk")
                ),
                toggle(
                    "ab",
                    find.query.whole_word,
                    FindOption::WholeWord,
                    t!("bul.tam-kelime")
                ),
                toggle(
                    ".*",
                    find.query.regex,
                    FindOption::Regex,
                    t!("bul.duzenli-ifade")
                ),
                container(small(count)).width(Length::Fixed(96.0)),
                arrow(Icon::ArrowUp, Message::FindPrevious, t!("bul.onceki")),
                arrow(Icon::ArrowDown, Message::FindNext, t!("bul.sonraki")),
                Space::new().width(Fill),
                close,
            ]
            .spacing(m.space(1))
            .align_y(Alignment::Center);
            if find.show_replace {
                let replaced = find
                    .replaced
                    .map(|n| t!("bul.degistirildi", sayi = n))
                    .unwrap_or_default();
                let replace_row = row![
                    text_input(t!("bul.degistir-ipucu"), &find.replacement)
                        .on_input(Message::ReplaceText)
                        .on_submit(Message::ReplaceOne)
                        .size(m.ui_font_size)
                        .padding([m.space(1), m.space(2)])
                        .width(field_width)
                        .style(style::search_field(app.theme)),
                    button(text(t!("bul.degistir")).size(m.ui_font_size - 1.0))
                        .padding([m.space(1), m.space(2)])
                        .style(style::button(app.theme, ButtonKind::Secondary))
                        .on_press(Message::ReplaceOne),
                    button(text(t!("bul.tumunu-degistir")).size(m.ui_font_size - 1.0))
                        .padding([m.space(1), m.space(2)])
                        .style(style::button(app.theme, ButtonKind::Secondary))
                        .on_press(Message::ReplaceAll),
                    small(replaced),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center);
                iced::widget::column![find_row, replace_row]
                    .spacing(m.space(1))
                    .into()
            } else {
                find_row.into()
            }
        }
    };
    Some(
        container(content)
            .padding([m.space(1), m.space(4)])
            .width(Fill)
            .style(style::surface(color(p.panel), None, 0.0))
            .into(),
    )
}
