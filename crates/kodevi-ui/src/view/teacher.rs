//! Öğretmen, in the Alıştırmalar panel: the "Ödev paketi oluştur" form and
//! the "Teslimleri kontrol et" table (see [`crate::teacher`]).

use iced::widget::{Space, button, column, container, row, text, text_input};
use iced::{Alignment, Element, Fill};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};
use crate::teacher::{HandIns, Item, Maker, Outcome, Teacher};

pub fn panel<'a>(app: &'a Kodevi, teacher: &'a Teacher) -> Element<'a, Message> {
    match teacher {
        Teacher::Make(maker) => make(app, maker),
        Teacher::HandIns(hand_ins) => hand_ins_view(app, hand_ins),
    }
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

/// The heading row with the Öğretmen mark and Kapat.
fn top<'a>(app: &Kodevi, title: String) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    row![
        icon(Icon::GraduationCap, m.icon_small, color(p.accent)),
        text(title)
            .size(m.ui_font_size + 2.0)
            .font(fonts::UI_SEMIBOLD)
            .width(Fill),
        button(text(t!("ogretmen.kapat")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::row_button(app.theme, false))
            .on_press(Message::TeacherClose),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .into()
}

fn card<'a>(app: &Kodevi, body: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(body)
        .padding(m.space(3))
        .width(Fill)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_small,
        ))
        .into()
}

/// "Ödev paketi oluştur": what goes in, the due date, Kaydet….
fn make<'a>(app: &'a Kodevi, maker: &'a Maker) -> Element<'a, Message> {
    let m = metrics();
    let exercise = &maker.exercise;
    let about = column![
        text(exercise.baslik.clone())
            .size(m.ui_font_size)
            .font(fonts::UI_SEMIBOLD),
        muted(
            app,
            t!(
                "ogretmen.icerik",
                ornek = exercise.ornek.len(),
                kontrol = exercise.kontrol.len(),
                ipucu = exercise.ipuclari.len()
            )
        ),
    ]
    .spacing(m.space(1));
    let due = column![
        text(t!("ogretmen.son-tarih"))
            .size(m.ui_font_size)
            .font(fonts::UI_MEDIUM),
        text_input(t!("ogretmen.son-tarih-ornek"), &maker.due)
            .on_input(Message::TeacherDue)
            .on_submit(Message::TeacherSave)
            .size(m.ui_font_size + 1.0)
            .padding([m.space(1) + 2.0, m.space(2)])
            .style(style::search_field(app.theme)),
    ]
    .spacing(m.space(1));
    column![
        top(app, t!("ogretmen.paket-baslik").to_string()),
        muted(app, t!("ogretmen.paket-aciklama").to_string()),
        card(app, about),
        due,
        muted(app, t!("ogretmen.gizli-degil").to_string()),
        button(text(t!("ogretmen.kaydet")).size(m.ui_font_size))
            .padding([m.space(1), m.space(3)])
            .style(style::button(app.theme, ButtonKind::Primary))
            .on_press_maybe((!maker.busy).then_some(Message::TeacherSave)),
    ]
    .spacing(m.space(2))
    .into()
}

/// "Teslimleri kontrol et": one card per hand-in file.
fn hand_ins_view<'a>(app: &'a Kodevi, hand_ins: &'a HandIns) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut c = column![
        top(app, t!("ogretmen.teslim-baslik").to_string()),
        muted(
            app,
            t!(
                "ogretmen.klasor",
                ad = crate::files::display_name(&hand_ins.folder)
            )
        ),
    ]
    .spacing(m.space(2));
    c = c.push(match &hand_ins.extra {
        None => muted(app, t!("ogretmen.ek-yok").to_string()),
        Some(Ok(cases)) => muted(app, t!("ogretmen.ek-var", sayi = cases.len())),
        Some(Err(why)) => text(why.clone())
            .size(m.ui_font_size)
            .style(style::text_color(color(p.error))),
    });
    let ready = hand_ins.items.iter().filter(|i| i.code().is_some()).count();
    if ready == 0 {
        c = c.push(muted(app, t!("ogretmen.teslim-yok").to_string()));
    } else {
        c = c.push(muted(app, t!("ogretmen.calisir").to_string()));
        let label = if hand_ins.all {
            t!("ogretmen.kontrol-ediliyor").to_string()
        } else {
            t!("ogretmen.hepsini", sayi = ready)
        };
        c = c.push(
            button(
                row![
                    icon(Icon::Play, m.icon_small, color(p.on_accent)),
                    text(label).size(m.ui_font_size),
                ]
                .spacing(m.space(1))
                .align_y(Alignment::Center),
            )
            .padding([m.space(1), m.space(3)])
            .style(style::button(app.theme, ButtonKind::Primary))
            .on_press_maybe(
                hand_ins
                    .checking
                    .is_none()
                    .then_some(Message::TeacherCheckAll),
            ),
        );
    }
    for (index, item) in hand_ins.items.iter().enumerate() {
        c = c.push(item_card(app, hand_ins, index, item));
    }
    if hand_ins.cut {
        c = c.push(muted(
            app,
            t!("ogretmen.cok-dosya", sayi = crate::teacher::MAX_FILES),
        ));
    }
    c.into()
}

fn item_card<'a>(
    app: &'a Kodevi,
    hand_ins: &'a HandIns,
    index: usize,
    item: &'a Item,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let package = match &item.package {
        Ok(package) => package,
        Err(why) => {
            return card(
                app,
                column![
                    text(item.file_name())
                        .size(m.ui_font_size)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                        .font(fonts::UI_MEDIUM),
                    muted(app, why.clone()),
                ]
                .spacing(m.space(1)),
            );
        }
    };
    let student = package.hand_in.as_ref().map(|h| &h.student);
    let who = student
        .map(|s| s.ad.trim())
        .filter(|ad| !ad.is_empty())
        .map_or_else(|| item.file_name(), str::to_string);
    let mut c = column![
        text(who)
            .size(m.ui_font_size)
            .font(fonts::UI_SEMIBOLD)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(m.space(1));
    let mut details = Vec::new();
    if let Some(s) = student {
        if !s.sinif.trim().is_empty() {
            details.push(t!("ogretmen.sinif", sinif = s.sinif.trim()));
        }
        if !s.no.trim().is_empty() {
            details.push(t!("ogretmen.no", no = s.no.trim()));
        }
    }
    details.push(package.exercise.baslik.clone());
    c = c.push(muted(app, details.join(" · ")));
    if let Some(summary) = package.hand_in.as_ref().and_then(|h| h.summary.as_ref()) {
        c = c.push(muted(
            app,
            t!(
                "ogretmen.ogrenci-sonucu",
                gecen = summary.gecen,
                toplam = summary.toplam,
                tarih = summary.tarih.as_str()
            ),
        ));
    }
    let checking = hand_ins.checking == Some(index);
    match &item.result {
        _ if checking => c = c.push(muted(app, t!("ogretmen.kontrol-ediliyor").to_string())),
        Some(Outcome::Done(tally)) => {
            let tint = if tally.all_passed() {
                p.success
            } else {
                p.warning
            };
            let mut words = t!(
                "ogretmen.sonuc",
                ornek = tally.samples.0,
                ornek_toplam = tally.samples.1,
                kontrol = tally.checks.0,
                kontrol_toplam = tally.checks.1
            );
            if tally.extra.1 > 0 {
                words.push_str(&t!(
                    "ogretmen.sonuc-ek",
                    ek = tally.extra.0,
                    ek_toplam = tally.extra.1
                ));
            }
            c = c.push(
                text(words)
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM)
                    .style(style::text_color(color(tint))),
            );
            if tally.skipped > 0 {
                c = c.push(muted(app, t!("ogretmen.atlandi", sayi = tally.skipped)));
            }
        }
        Some(Outcome::Risky) => {
            c = c.push(
                text(t!("ogretmen.riskli"))
                    .size(m.ui_font_size)
                    .line_height(m.ui_line_height)
                    .style(style::text_color(color(p.warning))),
            );
        }
        Some(Outcome::Failed(why)) => {
            c = c.push(
                text(t!("ogretmen.olmadi", neden = why.as_str()))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.error))),
            );
        }
        None => {}
    }
    let check = button(text(t!("ogretmen.kontrol-et")).size(m.ui_font_size))
        .padding([m.space(1), m.space(2)])
        .style(style::button(app.theme, ButtonKind::Secondary))
        .on_press_maybe(
            (hand_ins.checking.is_none() && !matches!(item.result, Some(Outcome::Risky)))
                .then_some(Message::TeacherCheck(index)),
        );
    let open = button(text(t!("ogretmen.kodu-ac")).size(m.ui_font_size))
        .padding([m.space(1), m.space(2)])
        .style(style::button(app.theme, ButtonKind::Secondary))
        .on_press(Message::TeacherOpenCode(index));
    c = c.push(Space::new().height(2.0));
    c = c.push(row![check, open].spacing(m.space(2)).wrap());
    card(app, c)
}
