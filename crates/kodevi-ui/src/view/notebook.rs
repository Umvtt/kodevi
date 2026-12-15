//! The Hatalar side panel: the last crash, then Hata Defteri (see
//! [`crate::notebook`]).

use iced::widget::{Space, button, column, container, row, rule, scrollable, text};
use iced::{Alignment, Element, Fill};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::notebook::{self, Day, Group, Seen};
use crate::style::{self, ButtonKind, color, metrics};

pub fn panel(app: &Kodevi) -> Element<'_, Message> {
    panel_on(app, Day::today())
}

fn panel_on(app: &Kodevi, today: Day) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let muted = |words: String| {
        text(words)
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .style(style::text_color(color(p.muted_text)))
    };

    let mut c = column![].spacing(m.space(2));
    match super::error_card::crash_entry(app) {
        Some(entry) => c = c.push(entry),
        None if app.notebook.is_empty() => {
            c = c.push(super::panels::empty_state(
                app,
                Icon::CircleCheck,
                t!("hatalar.bos-baslik"),
                t!("hatalar.bos-aciklama"),
                true,
            ));
        }
        None => {
            c = c.push(
                container(
                    row![
                        icon(Icon::CircleCheck, m.icon_small, color(p.success)),
                        muted(t!("defter.simdi-yok").to_string()),
                    ]
                    .spacing(m.space(2))
                    .align_y(Alignment::Center),
                )
                .padding([m.space(1), m.space(3)]),
            );
        }
    }

    c = c.push(
        rule::horizontal(1).style(move |_: &iced::Theme| rule::Style {
            color: color(p.border),
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        }),
    );
    let mut book = column![
        text(t!("defter.baslik"))
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD),
    ]
    .spacing(m.space(2))
    .padding([0.0, m.space(2)]);

    if app.notebook.is_empty() {
        book = book.push(muted(t!("defter.bos").to_string()));
        return scrollable(c.push(book).padding([m.space(2), m.space(2)]))
            .height(Fill)
            .into();
    }

    let (kinds, new) = notebook::week(&app.notebook, today);
    let weekly = match (kinds, new) {
        (0, _) => t!("defter.hafta-yok").to_string(),
        (kinds, 0) => t!("defter.hafta-tanidik", tur = kinds),
        (kinds, new) => t!("defter.hafta", tur = kinds, yeni = new),
    };
    book = book.push(muted(weekly));

    for (group, entries) in notebook::grouped(&app.notebook) {
        let title = match group {
            Group::Yazim => t!("defter.grup-yazim"),
            Group::Calisirken => t!("defter.grup-calisirken"),
            Group::Diger => t!("defter.grup-diger"),
        };
        book = book.push(
            text(title)
                .size(m.ui_font_size)
                .font(fonts::UI_SEMIBOLD)
                .style(style::text_color(color(p.muted_text))),
        );
        for (rule_id, entry) in entries {
            let lesson = notebook::lesson(rule_id);
            let name = lesson
                .as_ref()
                .map_or_else(|| rule_id.to_string(), |l| l.title.clone());
            let when = match notebook::seen(entry, today) {
                Some(Seen::Today) => t!("defter.bugun").to_string(),
                Some(Seen::Yesterday) => t!("defter.dun").to_string(),
                Some(Seen::DaysAgo(n)) => t!("defter.gun-once", gun = n),
                Some(Seen::LastWeek) => t!("defter.gecen-hafta").to_string(),
                Some(Seen::On(day)) => day.turkish(),
                None => String::new(),
            };
            let open = app.notebook_open.as_deref() == Some(rule_id);
            let line = button(
                row![
                    icon(
                        if open {
                            Icon::ChevronDown
                        } else {
                            Icon::ChevronRight
                        },
                        m.icon_small,
                        color(p.muted_text)
                    ),
                    column![
                        text(name).size(m.ui_font_size).font(fonts::UI_MEDIUM),
                        muted(t!("defter.sayi", sayi = entry.sayi, ne_zaman = when)),
                    ]
                    .spacing(2.0),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Start),
            )
            .width(Fill)
            .padding([m.space(1), m.space(1)])
            .style(style::row_button(app.theme, open))
            .on_press(Message::NotebookToggle(rule_id.to_string()));
            book = book.push(line);
            if open && let Some(lesson) = lesson {
                book = book.push(lesson_view(app, lesson));
            }
        }
    }

    book = book.push(Space::new().height(m.space(1)));
    book = book.push(muted(t!("defter.gizli").to_string()));
    if app.notebook_clearing {
        book = book.push(
            text(t!("defter.emin-misin"))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM),
        );
        book = book.push(
            row![
                button(text(t!("defter.evet-temizle")).size(m.ui_font_size))
                    .padding([m.space(1), m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Primary))
                    .on_press(Message::NotebookClear),
                button(text(t!("defter.vazgec")).size(m.ui_font_size))
                    .padding([m.space(1), m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Secondary))
                    .on_press(Message::NotebookKeep),
            ]
            .spacing(m.space(2)),
        );
    } else {
        book = book.push(
            button(
                row![
                    icon(Icon::Trash, m.icon_small, color(p.muted_text)),
                    text(t!("defter.temizle")).size(m.ui_font_size),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center),
            )
            .padding([m.space(1), m.space(3)])
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::NotebookClear),
        );
    }

    scrollable(c.push(book).padding([m.space(2), m.space(2)]))
        .height(Fill)
        .into()
}

/// The rule's own words: why it happens, one thing to do and an example.
fn lesson_view(app: &Kodevi, lesson: notebook::Lesson) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let heading = |label: &'static str| {
        text(label)
            .size(m.ui_font_size)
            .font(fonts::UI_SEMIBOLD)
            .style(style::text_color(color(p.muted_text)))
    };
    let notebook::Lesson {
        neden,
        tip,
        example,
        ..
    } = lesson;
    let mut c = column![].spacing(m.space(2));
    if !neden.is_empty() {
        c = c.push(heading(t!("hata-karti.neden")));
        c = c.push(marked(app, neden));
    }
    if let Some(tip) = tip {
        c = c.push(heading(t!("defter.ne-yapmali")));
        c = c.push(marked(app, tip));
    }
    if let Some((wrong, right)) = example {
        c = c.push(super::error_card::example(
            app,
            t!("hata-karti.yanlis"),
            wrong,
            color(p.error),
        ));
        c = c.push(super::error_card::example(
            app,
            t!("hata-karti.dogru"),
            right,
            color(p.success),
        ));
    }
    container(c)
        .padding(m.space(3))
        .width(Fill)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_small,
        ))
        .into()
}

/// Like the error card's text: `code` between backticks in the code font.
fn marked(app: &Kodevi, body: String) -> Element<'static, Message> {
    use iced::widget::{rich_text, span};
    let m = metrics();
    let p = style::palette(app.theme);
    let spans: Vec<iced::advanced::text::Span<'static, (), iced::Font>> = body
        .split('`')
        .enumerate()
        .filter(|(_, piece)| !piece.is_empty())
        .map(|(i, piece)| {
            if i % 2 == 1 {
                span(piece.to_string())
                    .font(fonts::CODE)
                    .color(color(p.accent_text))
            } else {
                span(piece.to_string()).font(fonts::UI).color(color(p.text))
            }
        })
        .collect();
    rich_text(spans)
        .size(m.ui_font_size)
        .line_height(m.ui_line_height)
        .width(Fill)
        .into()
}
