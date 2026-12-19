//! The question box (save before closing?) and the notice card.

use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, scrollable, text, tooltip,
};
use iced::{Alignment, Color, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Confirm, Kodevi, Message, NoticeAction, TOUR_STEPS};
use crate::document::Document;
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};
use crate::versions::Line;

const BOX_WIDTH: f32 = 440.0;
const NOTICE_WIDTH: f32 = 380.0;
/// The question box when it shows lines of code.
const PREVIEW_WIDTH: f32 = 560.0;
/// Preview lines shown before the list scrolls.
const PREVIEW_ROWS: f32 = 9.0;

/// "5 dakika önce": how long ago a time (seconds since 1970) was.
fn ago(time: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let seconds = now.saturating_sub(time);
    match seconds {
        0..60 => t!("surum.az-once").to_string(),
        60..3600 => t!("surum.dakika-once", sayi = seconds / 60),
        3600..86_400 => t!("surum.saat-once", sayi = seconds / 3600),
        _ => t!("surum.gun-once", sayi = seconds / 86_400),
    }
}

/// The lines that change, red for those that go and green for those that
/// come back, with one line around each change.
fn version_preview<'a>(app: &Kodevi, lines: &'a [Line]) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let mut list = column![].spacing(2.0);
    let mut last: Option<u32> = None;
    for line in lines {
        let (mark, number, code, tint) = match line {
            Line::Same(n, code) => (" ", *n, code, None),
            Line::Removed(n, code) => ("−", *n, code, Some(color(p.error))),
            Line::Added(n, code) => ("+", *n, code, Some(color(p.success))),
        };
        // A gap between changes far apart.
        if let (Some(previous), Line::Same(..) | Line::Added(..)) = (last, line)
            && number > previous + 1
        {
            list = list.push(
                text("⋯")
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.muted_text))),
            );
        }
        if !matches!(line, Line::Removed(..)) {
            last = Some(number);
        }
        let shown = code.replace('\t', "    ");
        let fg = tint.unwrap_or(color(p.text));
        let row = row![
            text(format!("{number:>3}"))
                .size(m.code_font_size - 1.0)
                .font(fonts::CODE)
                .style(style::text_color(color(p.muted_text))),
            text(mark)
                .size(m.code_font_size - 1.0)
                .font(fonts::CODE)
                .style(style::text_color(fg)),
            text(shown)
                .size(m.code_font_size - 1.0)
                .font(fonts::CODE)
                .wrapping(iced::widget::text::Wrapping::None)
                .style(style::text_color(fg)),
        ]
        .spacing(m.space(2));
        let row = container(row).padding([1.0, m.space(2)]).width(Fill);
        let row = match tint {
            Some(tint) => row.style(style::surface(Color { a: 0.12, ..tint }, None, 0.0)),
            None => row,
        };
        list = list.push(row);
    }
    let height = (m.code_font_size + 6.0) * PREVIEW_ROWS;
    container(scrollable(list).height(Length::Shrink))
        .max_height(height)
        .padding(m.space(2))
        .width(Fill)
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_small,
        ))
        .into()
}

/// The question box over a dimmed window. Nothing behind it can be clicked
/// until it is answered.
pub fn confirm(app: &Kodevi) -> Option<Element<'_, Message>> {
    let question = app.confirm?;
    let m = metrics();
    let p = style::palette(app.theme);
    let action = |label: &'static str, kind: ButtonKind, message: Message| {
        super::chrome::text_button(app, label, kind).on_press(message)
    };

    let (title, body, buttons) = match question {
        Confirm::CloseTab(id) => {
            let name = app.document(id).map_or("", |d| d.name.as_str());
            (
                t!("onay.kaydet-baslik").to_string(),
                t!("onay.kaydet-metin", ad = name),
                row![
                    action(t!("onay.kaydet"), ButtonKind::Primary, Message::ConfirmSave),
                    action(
                        t!("onay.kaydetme"),
                        ButtonKind::Secondary,
                        Message::ConfirmDiscard
                    ),
                    Space::new().width(Fill),
                    action(t!("onay.iptal"), ButtonKind::Ghost, Message::ConfirmCancel),
                ],
            )
        }
        Confirm::Quit => {
            let names: Vec<&str> = app
                .documents
                .iter()
                .filter(|d| Document::is_modified(d))
                .map(|d| d.name.as_str())
                .collect();
            (
                t!("onay.cikis-baslik").to_string(),
                t!("onay.cikis-metin", adlar = names.join(", ")),
                row![
                    action(
                        t!("onay.iptal"),
                        ButtonKind::Primary,
                        Message::ConfirmCancel
                    ),
                    Space::new().width(Fill),
                    action(
                        t!("onay.cikis"),
                        ButtonKind::Secondary,
                        Message::ConfirmDiscard
                    ),
                ],
            )
        }
        Confirm::Uninstall => {
            let names: Vec<&str> = app
                .documents
                .iter()
                .filter(|d| Document::is_modified(d))
                .map(|d| d.name.as_str())
                .collect();
            let body = if names.is_empty() {
                t!("kaldir.soru").to_string()
            } else {
                t!("kaldir.soru-kaydedilmemis", adlar = names.join(", "))
            };
            (
                t!("kaldir.baslik").to_string(),
                body,
                row![
                    action(
                        t!("onay.iptal"),
                        ButtonKind::Primary,
                        Message::ConfirmCancel
                    ),
                    Space::new().width(Fill),
                    action(
                        t!("kaldir.evet"),
                        ButtonKind::Secondary,
                        Message::ConfirmDiscard
                    ),
                ],
            )
        }
        Confirm::DeleteProgram => {
            let name = app
                .home_delete
                .as_deref()
                .map(|path| crate::programs::stem(&crate::files::display_name(path)))
                .unwrap_or_default();
            (
                t!("baslangic.sil-baslik").to_string(),
                t!("baslangic.sil-soru", ad = name),
                row![
                    action(
                        t!("onay.iptal"),
                        ButtonKind::Primary,
                        Message::ConfirmCancel
                    ),
                    Space::new().width(Fill),
                    action(
                        t!("baslangic.sil"),
                        ButtonKind::Secondary,
                        Message::ConfirmDiscard
                    ),
                ],
            )
        }
        Confirm::OpenLarge => {
            let (name, megabytes) = app
                .large_pending
                .as_ref()
                .map(|(path, mb)| (crate::files::display_name(path), *mb))
                .unwrap_or_default();
            (
                t!("dosya.buyuk-baslik").to_string(),
                t!("dosya.buyuk-metin", ad = name, mb = megabytes),
                row![
                    action(
                        t!("dosya.buyuk-ac"),
                        ButtonKind::Primary,
                        Message::OpenLargeAnyway
                    ),
                    Space::new().width(Fill),
                    action(t!("onay.iptal"), ButtonKind::Ghost, Message::ConfirmCancel),
                ],
            )
        }
        Confirm::DiskChanged => {
            let name = app
                .disk_pending
                .first()
                .and_then(|(id, _)| app.document(*id))
                .map_or("", |d| d.name.as_str());
            (
                t!("disk.baslik", ad = name),
                t!("disk.metin").to_string(),
                row![
                    action(
                        t!("disk.benimki"),
                        ButtonKind::Primary,
                        Message::DiskKeepMine
                    ),
                    action(
                        t!("disk.diskteki"),
                        ButtonKind::Secondary,
                        Message::DiskReload
                    ),
                ],
            )
        }
        Confirm::LastWorking => {
            let restore = app.restore.as_ref()?;
            let name = app.document(restore.doc).map_or("", |d| d.name.as_str());
            (
                t!("surum.baslik").to_string(),
                t!(
                    "surum.metin",
                    ad = name,
                    zaman = ago(restore.version.time),
                    sayi = restore.changed
                ),
                row![
                    action(
                        t!("surum.uygula"),
                        ButtonKind::Primary,
                        Message::LastWorkingApply
                    ),
                    Space::new().width(Fill),
                    action(t!("onay.iptal"), ButtonKind::Ghost, Message::ConfirmCancel),
                ],
            )
        }
        Confirm::About => (
            t!("hakkinda.baslik").to_string(),
            t!("hakkinda.metin", surum = env!("CARGO_PKG_VERSION")),
            row![
                Space::new().width(Fill),
                action(
                    t!("hakkinda.kapat"),
                    ButtonKind::Primary,
                    Message::ConfirmCancel
                ),
            ],
        ),
        Confirm::Tour(step) => {
            let (title, body) = match step {
                0 => (t!("tanitim.bir-baslik"), t!("tanitim.bir-metin")),
                1 => (t!("tanitim.iki-baslik"), t!("tanitim.iki-metin")),
                _ => (t!("tanitim.uc-baslik"), t!("tanitim.uc-metin")),
            };
            let last = step + 1 >= TOUR_STEPS;
            // On the last step Başla closes the tour, so Geç would only
            // say the same (D-147).
            let mut buttons = if last {
                row![Space::new().width(Fill)]
            } else {
                row![
                    action(t!("tanitim.gec"), ButtonKind::Ghost, Message::ConfirmCancel),
                    Space::new().width(Fill),
                ]
            };
            if step > 0 {
                buttons = buttons.push(action(
                    t!("tanitim.geri"),
                    ButtonKind::Secondary,
                    Message::TourBack,
                ));
            }
            let next = if last {
                t!("tanitim.basla")
            } else {
                t!("tanitim.ileri")
            };
            buttons = buttons.push(action(next, ButtonKind::Primary, Message::TourNext));
            (title.to_string(), body.to_string(), buttons)
        }
        Confirm::Recover => {
            let files = app
                .recovery_found
                .as_ref()
                .map_or(&[][..], |f| &f.files[..]);
            let mut names: Vec<&str> = files.iter().take(4).map(|f| f.meta.name.as_str()).collect();
            if files.len() > 4 {
                names.push("…");
            }
            (
                t!("kurtarma.baslik").to_string(),
                t!(
                    "kurtarma.metin",
                    sayi = files.len(),
                    adlar = names.join(", ")
                ),
                row![
                    action(
                        t!("kurtarma.geri-getir"),
                        ButtonKind::Primary,
                        Message::RecoverRestore
                    ),
                    action(
                        t!("kurtarma.sil"),
                        ButtonKind::Secondary,
                        Message::RecoverDiscard
                    ),
                    Space::new().width(Fill),
                    action(
                        t!("kurtarma.sonra"),
                        ButtonKind::Ghost,
                        Message::ConfirmCancel
                    ),
                ],
            )
        }
    };

    let mut content = column![
        text(title)
            .size(m.ui_font_size + 3.0)
            .font(fonts::UI_SEMIBOLD),
        text(body)
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(m.space(3));
    let mut width = BOX_WIDTH;
    if question == Confirm::LastWorking
        && let Some(restore) = &app.restore
        && !restore.lines.is_empty()
    {
        content = content.push(version_preview(app, &restore.lines));
        width = PREVIEW_WIDTH;
    }
    if question == Confirm::About {
        content = content.push(about(app));
        width = ABOUT_WIDTH;
    }
    if let Confirm::Tour(step) = question {
        content = content.push(tour_dots(app, step));
    }
    let card = container(
        content
            .push(Space::new().height(m.space(1)))
            .push(buttons.spacing(m.space(2)).align_y(Alignment::Center)),
    )
    .padding(m.space(5))
    .width(Length::Fixed(width))
    .style(style::floating(app.theme));

    let backdrop = container(card)
        .width(Fill)
        .height(Fill)
        .center(Fill)
        .style(style::surface(
            Color {
                a: 0.45,
                ..Color::BLACK
            },
            None,
            0.0,
        ));
    Some(opaque(
        mouse_area(backdrop).on_press(Message::ConfirmCancel),
    ))
}

/// A short message in the bottom-left corner, closed with its × button.
pub fn notice(app: &Kodevi) -> Option<Element<'_, Message>> {
    let notice = app.notice.as_ref()?;
    let m = metrics();
    let p = style::palette(app.theme);
    let (glyph, tint) = if notice.error {
        (Icon::CircleAlert, color(p.error))
    } else {
        (Icon::CircleCheck, color(p.info))
    };
    let mut body: iced::widget::Column<'_, Message> = column![
        text(notice.text.as_str())
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .width(Fill),
    ]
    .spacing(m.space(2));
    // A deleted program can come back from here (D-144), and a saved
    // file can be found (D-145). The button sits under the words, so a
    // long file name keeps the whole width.
    if let Some(action) = &notice.action {
        let (label, message) = match action {
            NoticeAction::Undo => (t!("baslangic.geri-al"), Message::UndoDelete),
            NoticeAction::Reveal(path) => (
                t!("bildirim.klasorde-goster"),
                Message::RevealFile(path.clone()),
            ),
        };
        body = body
            .push(super::chrome::text_button(app, label, ButtonKind::Secondary).on_press(message));
    }
    let mut line: iced::widget::Row<'_, Message> =
        row![icon(glyph, m.icon_small + 2.0, tint), body]
            .spacing(m.space(3))
            .align_y(Alignment::Start);
    let close: Element<'_, Message> = tooltip(
        button(container(icon(Icon::Close, m.icon_small, color(p.muted_text))).center(Fill))
            .width(Length::Fixed(super::chrome::TARGET))
            .height(Length::Fixed(super::chrome::TARGET))
            .padding(0)
            .style(style::icon_button(app.theme))
            .on_press(Message::DismissNotice),
        container(text(t!("bildirim.kapat")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        tooltip::Position::Top,
    )
    .into();
    line = line.push(close);
    let card = container(line)
        .padding(m.space(4))
        .width(Length::Fixed(NOTICE_WIDTH))
        .style(style::floating(app.theme));
    Some(
        container(card)
            .width(Fill)
            .height(Fill)
            .align_x(Alignment::Start)
            .align_y(Alignment::End)
            .padding([m.status_bar_height + m.space(3), m.space(4)])
            .into(),
    )
}

/// "Kodevi hakkında" is wide enough for the credits on one line each.
const ABOUT_WIDTH: f32 = 520.0;

/// The repository link and the open-source credits under the license line.
fn about(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let heading = |label: &'static str| text(label).size(m.ui_font_size).font(fonts::UI_SEMIBOLD);
    let link = row![
        text(env!("CARGO_PKG_REPOSITORY"))
            .size(m.ui_font_size)
            .font(fonts::CODE)
            .style(style::text_color(color(p.accent_text))),
        Space::new().width(Fill),
        super::chrome::text_button(app, t!("hakkinda.baglanti-kopyala"), ButtonKind::Secondary)
            .on_press(Message::AboutCopyLink),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);

    let credits = crate::about::credits().into_iter().map(|(part, license)| {
        row![
            text(part).size(m.ui_font_size).width(Fill),
            text(license)
                .size(m.ui_font_size)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(3))
        .into()
    });
    let credits = scrollable(
        column(credits)
            .spacing(m.space(2))
            // Room for the scroll bar, so the last word stays clear of it.
            .padding(iced::Padding::ZERO.right(m.space(5))),
    )
    .height(Length::Fixed(CREDITS_HEIGHT));

    let mut c = column![
        heading(t!("hakkinda.kaynak-kodu")),
        link,
        Space::new().height(m.space(1)),
        heading(t!("hakkinda.tesekkurler")),
        credits,
        text(t!("hakkinda.rust"))
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(m.space(2));
    if crate::about::rust_licenses().is_some() {
        c = c.push(
            super::chrome::text_button(app, t!("hakkinda.lisanslar-ac"), ButtonKind::Secondary)
                .on_press(Message::AboutOpenLicenses),
        );
    }
    c.into()
}

/// The credits list scrolls beyond this height.
const CREDITS_HEIGHT: f32 = 200.0;

/// One dot per tour step, the current one filled.
fn tour_dots(app: &Kodevi, step: u8) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let dots = (0..TOUR_STEPS).map(|i| {
        let fill = if i == step {
            color(p.accent)
        } else {
            color(p.muted_text)
        };
        container(Space::new().width(8.0).height(8.0))
            .style(style::surface(fill, None, 4.0))
            .into()
    });
    row(dots).spacing(m.space(2)).into()
}
