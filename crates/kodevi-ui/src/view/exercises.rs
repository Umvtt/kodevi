//! The Alıştırmalar side panel: the list, or one exercise beside its file
//! (see [`crate::exercise`]).

use iced::widget::{Space, button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Element, Fill};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::exercise::{self, Exercise, FromPackage, Open, ProblemKind, Report};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::package::StudentField;
use crate::style::{self, ButtonKind, color, metrics};

pub fn panel(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let body = match (&app.teacher, &app.exercise) {
        (Some(teacher), _) => crate::view::teacher::panel(app, teacher),
        (None, exercise) => match exercise {
            Some(_) if app.exercise_list => list(app),
            Some(open) => match open.exercise() {
                Some(exercise) => one(app, exercise, open),
                None => list(app),
            },
            None => list(app),
        },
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
    .spacing(m.space(2));
    // An open homework package is not in the list; this leads back to it.
    if let Some(from) = app.exercise.as_ref().and_then(|o| o.package.as_deref()) {
        c = c.push(
            button(
                row![
                    icon(Icon::GraduationCap, m.icon_small, color(p.accent)),
                    text(t!(
                        "odev.acik",
                        baslik = from.package.exercise.baslik.as_str()
                    ))
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM)
                    .width(Fill),
                ]
                .spacing(m.space(2))
                .align_y(Alignment::Center),
            )
            .width(Fill)
            .padding([m.space(1), m.space(2)])
            .style(style::row_button(app.theme, false))
            .on_press(Message::ExerciseShow),
        );
    }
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
        }
        c = c.push(
            button(label)
                .width(Fill)
                .padding([m.space(1), m.space(2)])
                .style(style::row_button(
                    app.theme,
                    app.exercise
                        .as_ref()
                        .is_some_and(|o| o.id == exercise.id && o.package.is_none()),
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
            text(body)
                .size(m.ui_font_size)
                .font(fonts::CODE)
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

/// One exercise: the task, its samples, Kontrol et, İpucu and the result.
fn one<'a>(app: &'a Kodevi, exercise: &'a Exercise, open: &'a Open) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let back = button(
        row![
            icon(Icon::ChevronLeft, m.icon_small, color(p.muted_text)),
            text(t!("alistirma.geri")).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    )
    .padding([m.space(1), m.space(1)])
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
    if open.package.is_none() && app.solved.contains(&exercise.id) {
        title = title.push(icon(Icon::CircleCheck, m.icon_small, color(p.success)));
    }

    let mut c = column![back, title].spacing(m.space(2));
    if let Some(from) = &open.package {
        let mut about = row![icon(Icon::GraduationCap, m.icon_small, color(p.accent))]
            .spacing(m.space(1))
            .align_y(Alignment::Center);
        about = about.push(
            text(match &from.package.due {
                Some(due) => t!("odev.son-tarih", tarih = due.as_str()),
                None => t!("odev.paket").to_string(),
            })
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text))),
        );
        c = c.push(about);
        if from.package.hand_in.is_some() {
            c = c.push(muted(app, t!("odev.teslim-acildi").to_string()));
        }
    }
    c = c.push(
        text(exercise.gorev.trim_end().to_string())
            .size(m.ui_font_size)
            .line_height(m.ui_line_height),
    );

    for (i, case) in exercise.ornek.iter().enumerate() {
        c = c.push(heading(app, t!("alistirma.ornek", sayi = i + 1)));
        c = c.push(
            row![
                boxed(
                    app,
                    t!("alistirma.girdi").to_string(),
                    input_lines(&case.girdi),
                    color(p.muted_text)
                ),
                boxed(
                    app,
                    t!("alistirma.cikti").to_string(),
                    exercise::normalize(&case.cikti),
                    color(p.muted_text)
                ),
            ]
            .spacing(m.space(2)),
        );
    }

    if app.document(open.doc).is_none() {
        c = c.push(muted(app, t!("alistirma.dosya-kapali").to_string()));
        c = c.push(
            button(text(t!("alistirma.yeniden")).size(m.ui_font_size))
                .padding([m.space(1), m.space(3)])
                .style(style::button(app.theme, ButtonKind::Primary))
                .on_press(if open.package.is_some() {
                    Message::PackageRestart
                } else {
                    Message::ExerciseOpen(exercise.id.clone())
                }),
        );
        return c.into();
    }

    let check_label = if open.checking {
        t!("alistirma.kontrol-ediliyor")
    } else {
        t!("alistirma.kontrol-et")
    };
    let check = button(
        row![
            icon(Icon::Play, m.icon_small, color(p.on_accent)),
            text(check_label).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    )
    .padding([m.space(1), m.space(3)])
    .style(style::button(app.theme, ButtonKind::Primary))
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
    let hint = button(
        row![
            icon(Icon::Lightbulb, m.icon_small, color(p.text)),
            text(hint_label).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    )
    .padding([m.space(1), m.space(3)])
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
                    button(
                        row![
                            icon(Icon::Code, m.icon_small, color(p.on_accent)),
                            text(t!("alistirma.koda-uygula")).size(m.ui_font_size),
                        ]
                        .spacing(m.space(1))
                        .align_y(Alignment::Center),
                    )
                    .padding([m.space(1), m.space(3)])
                    .style(style::button(app.theme, ButtonKind::Primary))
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
    if !open.drawing {
        c = c.push(
            button(
                row![
                    icon(Icon::Workflow, m.icon_small, color(p.muted_text)),
                    text(t!("alistirma.akisla")).size(m.ui_font_size),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center),
            )
            .padding([m.space(1), m.space(1)])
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
    if let Some(from) = &open.package {
        c = c.push(Space::new().height(m.space(1)));
        c = c.push(hand_in(app, from, open.result.is_none()));
    }
    c.into()
}

/// Teslim: the button that opens the form, or the form itself.
fn hand_in<'a>(app: &'a Kodevi, from: &'a FromPackage, unchecked: bool) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut c = column![heading(app, t!("odev.teslim").to_string())].spacing(m.space(2));
    match &from.form {
        None => {
            c = c.push(muted(app, t!("odev.teslim-aciklama").to_string()));
            if unchecked {
                c = c.push(muted(app, t!("odev.kontrol-once").to_string()));
            }
            c = c.push(
                button(
                    row![
                        icon(Icon::Save, m.icon_small, color(p.text)),
                        text(t!("odev.teslim-olustur")).size(m.ui_font_size),
                    ]
                    .spacing(m.space(1))
                    .align_y(Alignment::Center),
                )
                .padding([m.space(1), m.space(3)])
                .style(style::button(app.theme, ButtonKind::Secondary))
                .on_press(Message::PackageForm),
            );
        }
        Some(student) => {
            c = c.push(muted(app, t!("odev.form-aciklama").to_string()));
            for (field, label) in [
                (StudentField::Ad, t!("odev.ad")),
                (StudentField::Sinif, t!("odev.sinif")),
                (StudentField::No, t!("odev.no")),
            ] {
                c = c.push(
                    column![
                        text(label).size(m.ui_font_size).font(fonts::UI_MEDIUM),
                        text_input("", student.get(field))
                            .on_input(move |v| Message::PackageFormEdit(field, v))
                            .on_submit(Message::PackageHandIn)
                            .size(m.ui_font_size + 1.0)
                            .padding([m.space(1) + 2.0, m.space(2)])
                            .style(style::search_field(app.theme)),
                    ]
                    .spacing(m.space(1)),
                );
            }
            c = c.push(
                row![
                    button(text(t!("odev.kaydet")).size(m.ui_font_size))
                        .padding([m.space(1), m.space(3)])
                        .style(style::button(app.theme, ButtonKind::Primary))
                        .on_press(Message::PackageHandIn),
                    button(text(t!("odev.vazgec")).size(m.ui_font_size))
                        .padding([m.space(1), m.space(3)])
                        .style(style::button(app.theme, ButtonKind::Secondary))
                        .on_press(Message::PackageFormCancel),
                ]
                .spacing(m.space(2))
                .wrap(),
            );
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
            if expected.is_none() {
                c = c.push(muted(app, t!("alistirma.gizli-ipucu").to_string()));
            }
        }
        ProblemKind::Error { kind, line } if *line > 0 => {
            c = c.push(say(t!("alistirma.hata", tur = kind, satir = line)));
        }
        ProblemKind::Error { kind, .. } => {
            c = c.push(say(t!("alistirma.hata-satirsiz", tur = kind)));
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
