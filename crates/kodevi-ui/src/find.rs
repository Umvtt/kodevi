//! The bar above the code: find and replace (Ctrl+F, Ctrl+H) or go to a
//! line (Ctrl+G).

use std::ops::Range;

use iced::widget::{Id, Space, container, row, text, text_input, tooltip};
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

/// How many of the fresh matches are not written exactly as typed (they
/// matched only because I, İ and ı fold to i, or by case), with the first
/// such text. `None` when there are none, or the option that turns the
/// folding off is on.
pub(crate) fn loose_matches(
    doc: &crate::document::Document,
    find: &FindBar,
) -> Option<(usize, String)> {
    if find.query.case_sensitive || find.query.regex || find.stale || find.replaced.is_some() {
        return None;
    }
    if find.computed_for != Some((doc.id, doc.editor.revision())) || find.matches.len() > 1_000 {
        return None;
    }
    let rope = doc.editor.rope();
    let mut loose = find
        .matches
        .iter()
        .filter(|r| r.end <= rope.len_chars())
        .map(|r| rope.slice(r.clone()))
        .filter(|found| *found != find.query.text.as_str());
    let first = loose.next()?.to_string();
    Some((1 + loose.count(), first))
}

/// Whether a search that found nothing finds something once Aa and ab
/// are off, so "Sonuç yok" can say which button hides it (D-146).
fn found_without_options(doc: &crate::document::Document, find: &FindBar) -> bool {
    if !(find.query.case_sensitive || find.query.whole_word) || find.stale || find.invalid {
        return false;
    }
    let loose = Query {
        case_sensitive: false,
        whole_word: false,
        ..find.query.clone()
    };
    kodevi_editor::search::find_all(&doc.editor.rope().to_string(), &loose, 1)
        .is_ok_and(|found| !found.is_empty())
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
        crate::view::chrome::square_button(icon(Icon::Close, m.icon_small, color(p.muted_text)))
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
                .padding(crate::view::chrome::field_padding())
                .width(Length::Fixed(160.0))
                .style(style::search_field(app.theme)),
            // Past the last line the cursor stops at the last one: say so
            // before Enter (D-146).
            small(
                value
                    .parse::<usize>()
                    .ok()
                    .filter(|&line| line > doc.editor.len_lines())
                    .map(|_| t!("bul.satir-fazla", sayi = doc.editor.len_lines()))
                    .unwrap_or_default()
            ),
            Space::new().width(Fill),
            close,
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center)
        .into(),
        Bar::Find(find) => {
            let toggle = |label: &'static str, on: bool, option: FindOption, hint: &'static str| {
                tip(
                    crate::view::chrome::square_button(
                        text(label).size(m.ui_font_size - 1.0).font(fonts::CODE),
                    )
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
                if found_without_options(doc, find) {
                    t!("bul.sonuc-yok-secenek").to_string()
                } else {
                    t!("bul.sonuc-yok").to_string()
                }
            } else {
                match find.matches.iter().position(|r| *r == primary) {
                    Some(i) => t!("bul.kacinci", sira = i + 1, toplam = find.matches.len()),
                    None => t!("bul.sonuc", sayi = find.matches.len()),
                }
            };
            let arrow = |glyph: Icon, message: Message, hint: &'static str| {
                tip(
                    crate::view::chrome::square_button(icon(glyph, m.icon_small, color(p.text)))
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
                    .padding(crate::view::chrome::field_padding())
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
                        .padding(crate::view::chrome::field_padding())
                        .width(field_width)
                        .style(style::search_field(app.theme)),
                    crate::view::chrome::text_button(
                        app,
                        t!("bul.degistir"),
                        ButtonKind::Secondary
                    )
                    .on_press(Message::ReplaceOne),
                    crate::view::chrome::text_button(
                        app,
                        t!("bul.tumunu-degistir"),
                        ButtonKind::Secondary
                    )
                    .on_press(Message::ReplaceAll),
                    small(replaced),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center);
                let mut rows = iced::widget::column![find_row, replace_row].spacing(m.space(1));
                // Without Aa, "sayi" also finds "sayı" in a comment or a
                // string; say so before Tümünü değiştir changes those too
                // (D-127).
                if let Some((count, example)) = loose_matches(doc, find) {
                    rows = rows.push(small(t!("bul.farkli-yazim", sayi = count, ornek = example)));
                }
                rows.into()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_result_says_when_aa_or_ab_hides_it() {
        let doc = crate::document::Document::new(1, "t.py".into(), "Toplam = 5\nprint(Toplam)\n");
        let bar = |text: &str, case_sensitive: bool, whole_word: bool| FindBar {
            query: Query {
                text: text.into(),
                case_sensitive,
                whole_word,
                ..Query::default()
            },
            ..FindBar::default()
        };
        assert!(found_without_options(&doc, &bar("toplam", true, false)));
        assert!(found_without_options(&doc, &bar("Topl", false, true)));
        assert!(!found_without_options(&doc, &bar("toplam", false, false)));
        assert!(!found_without_options(&doc, &bar("çarpım", true, true)));
    }
}
