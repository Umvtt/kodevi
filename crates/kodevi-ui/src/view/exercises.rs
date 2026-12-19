//! The Alıştırmalar side panel: the list, or one exercise beside its file
//! (see [`crate::exercise`]).

use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use super::chrome::TARGET;
use crate::app::{Kodevi, Message};
use crate::exercise::{self, Exercise, Open, ProblemKind, Report};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

pub fn panel(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let body = match &app.exercise {
        Some(_) if app.exercise_list => list(app),
        Some(open) => match open.exercise() {
            Some(exercise) => one(app, exercise, open),
            None => list(app),
        },
        None => list(app),
    };
    scrollable(container(body).padding([m.space(2), m.space(4)]))
        .height(Fill)
        .into()
}

fn muted<'b>(app: &Kodevi, words: String) -> iced::widget::Text<'b> {
    let m = metrics();
    let p = style::palette(app.theme);
    text(words)
        .size(m.ui_font_size)
        .line_height(m.ui_line_height)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .style(style::text_color(color(p.muted_text)))
}

fn heading<'b>(app: &Kodevi, words: String) -> iced::widget::Text<'b> {
    let m = metrics();
    let p = style::palette(app.theme);
    text(words)
        .size(m.ui_font_size)
        .font(fonts::UI_SEMIBOLD)
        .style(style::text_color(color(p.muted_text)))
}

/// Every built-in exercise, easiest first, with a mark on the solved ones.
fn list(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let all = exercise::built_in();
    let done = all.iter().filter(|e| app.solved.contains(&e.id)).count();
    let mut c = column![
        muted(app, t!("alistirma.giris").to_string()),
        muted(
            app,
            t!("alistirma.ilerleme", toplam = all.len(), tamam = done)
        ),
    ]
    .spacing(m.space(1));
    // The first unsolved one, easiest first, is marked "Sıradaki" so a
    // student who comes back knows where to go on (D-151).
    let next = all
        .iter()
        .find(|e| !app.solved.contains(&e.id))
        .map(|e| e.id.clone());
    let mut level = 0;
    for exercise in all {
        if exercise.seviye != level {
            level = exercise.seviye;
            c = c.push(Space::new().height(m.space(1)));
            c = c.push(heading(app, t!("alistirma.seviye", seviye = level)));
        }
        let solved = app.solved.contains(&exercise.id);
        let mark = if solved {
            icon(Icon::CircleCheck, m.icon_small, color(p.success))
        } else {
            icon(Icon::ChevronRight, m.icon_small, color(p.muted_text))
        };
        let mut label = row![
            mark,
            text(exercise.baslik.clone())
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM)
                .width(Fill),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center);
        if solved {
            label = label.push(
                text(t!("alistirma.tamam"))
                    .size(m.ui_font_size - 1.0)
                    .style(style::text_color(color(p.success))),
            );
        } else if next.as_deref() == Some(exercise.id.as_str()) {
            label = label.push(
                text(t!("alistirma.siradaki"))
                    .size(m.ui_font_size - 1.0)
                    .style(style::text_color(color(p.accent_text))),
            );
        }
        c = c.push(
            button(middle(label))
                .width(Fill)
                .height(Length::Fixed(TARGET))
                .padding([0.0, m.space(2)])
                .style(style::row_button(
                    app.theme,
                    app.exercise.as_ref().is_some_and(|o| o.id == exercise.id),
                ))
                .on_press(Message::ExerciseOpen(exercise.id.clone())),
        );
    }
    c = c.push(Space::new().height(m.space(1)));
    c = c.push(muted(app, t!("alistirma.yerel").to_string()));
    c.into()
}

/// Lines given to `input()`, one under another, or "(girdi yok)".
fn input_lines(input: &[String]) -> String {
    if input.is_empty() {
        t!("alistirma.girdi-yok").to_string()
    } else {
        input.join("\n")
    }
}

/// The most lines a Girdi, Beklenen or Programın yazdığı box shows; a
/// program that printed hundreds of lines would push everything else away.
const BOX_LINES: usize = 12;

/// `body` cut to [`BOX_LINES`] lines, with a line saying how many more.
fn first_lines(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    if lines.len() <= BOX_LINES {
        return body.to_string();
    }
    let mut shown = lines[..BOX_LINES - 1].join("\n");
    shown.push('\n');
    shown.push_str(&t!(
        "alistirma.daha-satir",
        sayi = lines.len() - (BOX_LINES - 1)
    ));
    shown
}

/// A labeled box of program text.
fn boxed(
    app: &Kodevi,
    label: String,
    body: String,
    tint: iced::Color,
) -> Element<'static, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        column![
            text(label)
                .size(m.ui_font_size - 1.0)
                .font(fonts::UI_SEMIBOLD)
                .style(style::text_color(tint)),
            // A long line with no spaces breaks anywhere instead of
            // running past the box.
            text(first_lines(&body))
                .size(m.ui_font_size)
                .font(fonts::CODE)
                .wrapping(text::Wrapping::WordOrGlyph)
                .style(style::text_color(color(p.text))),
        ]
        .spacing(2.0),
    )
    .padding(m.space(2))
    .width(Fill)
    .style(style::surface(
        color(p.editor),
        Some(color(p.border)),
        m.radius_small,
    ))
    .into()
}

/// The samples in one small table: Girdi and Çıktı once at the top, then a
/// row for each sample (D-084). Two boxes per sample took a lot of room.
fn samples<'a>(app: &Kodevi, exercise: &Exercise) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let label = |words: &'static str| {
        text(words)
            .size(m.ui_font_size - 1.0)
            .font(fonts::UI_SEMIBOLD)
            .style(style::text_color(color(p.muted_text)))
            .width(Fill)
    };
    let code = |words: String| {
        text(words)
            .size(m.ui_font_size)
            .font(fonts::CODE)
            .style(style::text_color(color(p.text)))
            .width(Fill)
    };
    let mut table = column![
        row![label(t!("alistirma.girdi")), label(t!("alistirma.cikti"))].spacing(m.space(2))
    ]
    .spacing(m.space(1));
    for case in &exercise.ornek {
        table = table.push(
            container(Space::new())
                .width(Fill)
                .height(Length::Fixed(m.border))
                .style(style::surface(color(p.border), None, 0.0)),
        );
        table = table.push(
            row![
                code(input_lines(&case.girdi)),
                code(exercise::normalize(&case.cikti)),
            ]
            .spacing(m.space(2)),
        );
    }
    container(table)
        .padding(m.space(2))
        .width(Fill)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_small,
        ))
        .into()
}

/// One exercise: the task, its samples, Kontrol et, İpucu and the result.
/// Its buttons are outlined, so Çalıştır at the top stays the one strong
/// button on the screen, and each is 40 px tall (D-083).
fn one<'a>(app: &'a Kodevi, exercise: &'a Exercise, open: &'a Open) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let back = button(middle(
        row![
            icon(Icon::ChevronLeft, m.icon_small, color(p.muted_text)),
            text(t!("alistirma.geri")).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    ))
    .height(Length::Fixed(TARGET))
    .padding([0.0, m.space(1)])
    .style(style::row_button(app.theme, false))
    .on_press(Message::ExerciseList);

    let mut title = row![
        text(exercise.baslik.clone())
            .size(m.ui_font_size + 2.0)
            .font(fonts::UI_SEMIBOLD)
            .width(Fill),
    ]
    .align_y(Alignment::Center)
    .spacing(m.space(1));
    if app.solved.contains(&exercise.id) {
        title = title.push(icon(Icon::CircleCheck, m.icon_small, color(p.success)));
    }

    let mut c = column![back, title].spacing(m.space(2));
    c = c.push(
        text(exercise.gorev.trim_end().to_string())
            .size(m.ui_font_size)
            .line_height(m.ui_line_height),
    );

    if !exercise.ornek.is_empty() {
        c = c.push(heading(app, t!("alistirma.ornekler").to_string()));
        c = c.push(samples(app, exercise));
        // A student who writes input("Adın? ") wonders whether the
        // question spoils the check; it does not (D-118).
        if exercise.ornek.iter().any(|case| !case.girdi.is_empty()) {
            c = c.push(muted(app, t!("alistirma.soru-sayilmaz").to_string()));
        }
    }

    if app.document(open.doc).is_none() {
        c = c.push(muted(app, t!("alistirma.dosya-kapali").to_string()));
        c = c.push(
            button(middle(text(t!("alistirma.yeniden")).size(m.ui_font_size)))
                .height(Length::Fixed(TARGET))
                .padding([0.0, m.space(3)])
                .style(style::button(app.theme, ButtonKind::Secondary))
                .on_press(Message::ExerciseOpen(exercise.id.clone())),
        );
        return c.into();
    }

    let check_label = if open.checking {
        t!("alistirma.kontrol-ediliyor")
    } else {
        t!("alistirma.kontrol-et")
    };
    let check = button(middle(
        row![
            icon(Icon::Play, m.icon_small, color(p.accent_text)),
            text(check_label).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    ))
    .height(Length::Fixed(TARGET))
    .padding([0.0, m.space(3)])
    .style(style::button(app.theme, ButtonKind::Secondary))
    .on_press_maybe((!open.checking).then_some(Message::ExerciseCheck));
    let total_hints = exercise.ipuclari.len();
    let hint_label = if open.hints < total_hints {
        t!(
            "alistirma.ipucu",
            sayi = open.hints + 1,
            toplam = total_hints
        )
    } else {
        t!("alistirma.ipuclari-bitti").to_string()
    };
    let hint = button(middle(
        row![
            icon(Icon::Lightbulb, m.icon_small, color(p.text)),
            text(hint_label).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    ))
    .height(Length::Fixed(TARGET))
    .padding([0.0, m.space(3)])
    .style(style::button(app.theme, ButtonKind::Secondary))
    .on_press_maybe((open.hints < total_hints).then_some(Message::ExerciseHint));
    c = c.push(Space::new().height(m.space(1)));
    if open.drawing {
        c = c.push(
            container(
                column![
                    text(t!("alistirma.akis-acik"))
                        .size(m.ui_font_size)
                        .line_height(m.ui_line_height),
                    button(middle(
                        row![
                            icon(Icon::Code, m.icon_small, color(p.accent_text)),
                            text(t!("alistirma.koda-uygula")).size(m.ui_font_size),
                        ]
                        .spacing(m.space(1))
                        .align_y(Alignment::Center)
                    ))
                    .height(Length::Fixed(TARGET))
                    .padding([0.0, m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Secondary))
                    .on_press(Message::ExerciseApply),
                ]
                .spacing(m.space(2)),
            )
            .padding(m.space(2))
            .width(Fill)
            .style(style::surface(
                color(p.editor),
                Some(color(p.accent)),
                m.radius_small,
            )),
        );
    }
    c = c.push(row![check, hint].spacing(m.space(2)).wrap());
    // The result sits right under Kontrol et, so it is in view without
    // scrolling, also at 125 % (D-085).
    match &open.result {
        Some(Ok(report)) => c = c.push(result(app, report)),
        Some(Err(why)) => {
            c = c.push(
                text(t!("alistirma.baslamadi", hata = why))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.error))),
            );
        }
        None => {}
    }
    if !open.drawing {
        c = c.push(
            button(middle(
                row![
                    icon(Icon::Workflow, m.icon_small, color(p.muted_text)),
                    text(t!("alistirma.akisla")).size(m.ui_font_size),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center),
            ))
            .height(Length::Fixed(TARGET))
            .padding([0.0, m.space(1)])
            .style(style::row_button(app.theme, false))
            .on_press(Message::ExerciseDraw),
        );
    }

    for (i, words) in exercise.ipuclari.iter().take(open.hints).enumerate() {
        c = c.push(
            container(
                column![
                    text(t!("alistirma.ipucu-no", sayi = i + 1))
                        .size(m.ui_font_size - 1.0)
                        .font(fonts::UI_SEMIBOLD)
                        .style(style::text_color(color(p.warning))),
                    text(words.clone())
                        .size(m.ui_font_size)
                        .line_height(m.ui_line_height),
                ]
                .spacing(2.0),
            )
            .padding(m.space(2))
            .width(Fill)
            .style(style::surface(
                color(p.editor),
                Some(color(p.warning)),
                m.radius_small,
            )),
        );
    }

    c.into()
}

/// What Kontrol et found, in kind words.
fn result(app: &Kodevi, report: &Report) -> Element<'static, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let Some(problem) = &report.problem else {
        return row![
            icon(Icon::CircleCheck, m.icon_small, color(p.success)),
            text(t!("alistirma.gecti", toplam = report.total))
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM)
                .style(style::text_color(color(p.success)))
                .width(Fill),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Start)
        .into();
    };
    let say = |words: String| {
        text(words)
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .width(Fill)
    };
    let mut c = column![muted(
        app,
        t!(
            "alistirma.kismen",
            toplam = report.total,
            gecen = report.passed
        )
    )]
    .spacing(m.space(2));
    let which = if problem.case.sample {
        t!("alistirma.ornek-gecmedi", sayi = problem.case.number)
    } else {
        t!("alistirma.gizli-gecmedi").to_string()
    };
    c = c.push(
        row![
            icon(Icon::CircleAlert, m.icon_small, color(p.error)),
            text(which)
                .size(m.ui_font_size)
                .font(fonts::UI_MEDIUM)
                .width(Fill),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Center),
    );
    c = c.push(boxed(
        app,
        t!("alistirma.girdi").to_string(),
        input_lines(&problem.input),
        color(p.muted_text),
    ));
    let got_text = |got: &str| {
        if got.is_empty() {
            t!("alistirma.hic-yazmadi").to_string()
        } else {
            got.to_string()
        }
    };
    match &problem.kind {
        ProblemKind::Wrong { expected, got } => {
            if let Some(expected) = expected {
                c = c.push(boxed(
                    app,
                    t!("alistirma.beklenen").to_string(),
                    expected.clone(),
                    color(p.success),
                ));
            }
            c = c.push(boxed(
                app,
                t!("alistirma.senin").to_string(),
                got_text(got),
                color(p.error),
            ));
            if let Some(expected) = expected
                && !got.is_empty()
                && let Some(difference) = exercise::first_difference(expected, got)
                && worth_saying(&difference, expected, got)
            {
                c = c.push(say(difference_words(&difference)));
                if let Some(tip) = difference_tip(&difference) {
                    c = c.push(muted(app, tip));
                }
            }
            if expected.is_none() {
                c = c.push(muted(app, t!("alistirma.gizli-ipucu").to_string()));
            }
        }
        ProblemKind::Error { kind, line, title } => {
            // The error card's Turkish title; Python's name only if the
            // card has none.
            let what = if title.is_empty() { kind } else { title };
            c = c.push(say(if *line > 0 {
                t!("alistirma.hata", satir = line)
            } else {
                t!("alistirma.hata-satirsiz").to_string()
            }));
            c = c.push(
                text(what.clone())
                    .size(m.ui_font_size)
                    .line_height(m.ui_line_height)
                    .font(fonts::UI_MEDIUM)
                    .width(Fill),
            );
            c = c.push(muted(app, t!("alistirma.hata-ac").to_string()));
        }
        ProblemKind::TimedOut => c = c.push(say(t!("alistirma.bitmedi").to_string())),
        ProblemKind::TooMuchOutput => c = c.push(say(t!("alistirma.cok-yazdi").to_string())),
        ProblemKind::MemoryLimit => c = c.push(say(t!("alistirma.bellek").to_string())),
        ProblemKind::NeedsMoreInput { given: 0 } => {
            c = c.push(say(t!("alistirma.girdi-istemedi").to_string()));
        }
        ProblemKind::NeedsMoreInput { given } => {
            c = c.push(say(t!("alistirma.fazla-girdi", sayi = given)));
        }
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

/// One line on each side, different from its start: the two boxes say it
/// all, so no sentence is added.
fn worth_saying(difference: &exercise::Difference, expected: &str, got: &str) -> bool {
    let from_start =
        matches!(difference, exercise::Difference::Line { before, .. } if before.is_empty());
    !(from_start && !expected.contains('\n') && !got.contains('\n'))
}

/// The first difference in words: which line, after which text, and the
/// two characters, a space or a line end named so it can be seen.
fn difference_words(difference: &exercise::Difference) -> String {
    match difference {
        exercise::Difference::Line {
            line,
            before,
            expected,
            got,
        } => {
            // Two lines different from the start: the boxes above show it.
            if before.is_empty() {
                return t!("alistirma.fark-bastan", satir = line);
            }
            // The last few characters are enough to find the place.
            let chars: Vec<char> = before.chars().collect();
            let tail: String = if chars.len() > 16 {
                let mut tail = String::from("…");
                tail.extend(&chars[chars.len() - 15..]);
                tail
            } else {
                before.clone()
            };
            let name = |c: &Option<char>| match c {
                None => t!("alistirma.fark-satir-sonu").to_string(),
                Some(' ') => t!("alistirma.fark-bosluk").to_string(),
                Some('\t') => t!("alistirma.fark-sekme").to_string(),
                Some(c) => format!("“{c}”"),
            };
            t!(
                "alistirma.fark",
                satir = line,
                yazi = tail.as_str(),
                beklenen = name(expected).as_str(),
                yazilan = name(got).as_str()
            )
        }
        exercise::Difference::Case { line } => t!("alistirma.fark-harf", satir = line),
        exercise::Difference::Missing { line } => t!("alistirma.fark-eksik", satir = line),
        exercise::Difference::Extra { line } => t!("alistirma.fark-fazla", satir = line),
    }
}

/// A likely cause under the difference: a space where a mark was expected,
/// right after a word, is usually print's own space between its parts.
fn difference_tip(difference: &exercise::Difference) -> Option<String> {
    let exercise::Difference::Line {
        before,
        expected,
        got,
        ..
    } = difference
    else {
        return None;
    };
    let print_space = *got == Some(' ')
        && matches!(expected, Some('!' | '?' | '.'))
        && before.chars().last().is_some_and(|c| !c.is_whitespace());
    print_space.then(|| t!("alistirma.fark-print-bosluk").to_string())
}

/// Centers a button's content in the 40 px height its button is given.
fn middle<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .height(Fill)
        .align_y(Alignment::Center)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_output_is_cut_with_a_count() {
        let short = "1\n2\n3";
        assert_eq!(first_lines(short), short);
        let twelve: Vec<String> = (1..=BOX_LINES).map(|i| i.to_string()).collect();
        assert_eq!(first_lines(&twelve.join("\n")), twelve.join("\n"));
        let sixty: Vec<String> = (1..=60).map(|i| i.to_string()).collect();
        let cut = first_lines(&sixty.join("\n"));
        let lines: Vec<&str> = cut.lines().collect();
        assert_eq!(lines.len(), BOX_LINES);
        assert_eq!(lines[BOX_LINES - 2], "11");
        assert!(lines[BOX_LINES - 1].contains("49"), "{cut}");
    }

    #[test]
    fn the_difference_names_case_and_print_spaces() {
        let difference =
            |expected: &str, got: &str| exercise::first_difference(expected, got).unwrap();
        let case = difference_words(&difference("Merhaba Deniz", "merhaba deniz"));
        assert!(case.contains("büyük ve küçük harfler"), "{case}");
        let space = difference_tip(&difference("Merhaba, Deniz!", "Merhaba, Deniz !"));
        assert!(space.is_some_and(|tip| tip.contains("+ ile birleştir")));
        // A missing comma is not print's space.
        assert_eq!(
            difference_tip(&difference("Merhaba, Deniz!", "Merhaba Deniz!")),
            None
        );
    }
}
