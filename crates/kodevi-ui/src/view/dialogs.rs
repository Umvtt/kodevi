//! The question box (save before closing?) and the notice card.

use iced::widget::{Space, button, column, container, mouse_area, opaque, row, text, tooltip};
use iced::{Alignment, Color, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Confirm, Kodevi, Message};
use crate::document::Document;
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

const BOX_WIDTH: f32 = 440.0;
const NOTICE_WIDTH: f32 = 380.0;

/// The question box over a dimmed window. Nothing behind it can be clicked
/// until it is answered.
pub fn confirm(app: &Kodevi) -> Option<Element<'_, Message>> {
    let question = app.confirm?;
    let m = metrics();
    let p = style::palette(app.theme);
    let action = |label: &'static str, kind: ButtonKind, message: Message| {
        button(text(label).size(m.ui_font_size))
            .padding([m.space(2), m.space(3)])
            .style(style::button(app.theme, kind))
            .on_press(message)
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

    let card = container(
        column![
            text(title)
                .size(m.ui_font_size + 3.0)
                .font(fonts::UI_SEMIBOLD),
            text(body)
                .size(m.ui_font_size)
                .line_height(m.ui_line_height)
                .style(style::text_color(color(p.muted_text))),
            Space::new().height(m.space(1)),
            buttons.spacing(m.space(2)).align_y(Alignment::Center),
        ]
        .spacing(m.space(3)),
    )
    .padding(m.space(5))
    .width(Length::Fixed(BOX_WIDTH))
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
    let card = container(
        row![
            icon(glyph, m.icon_small + 2.0, tint),
            text(notice.text.as_str())
                .size(m.ui_font_size)
                .line_height(m.ui_line_height)
                .width(Fill),
            tooltip(
                button(icon(Icon::Close, m.icon_small - 2.0, color(p.muted_text)))
                    .padding(m.space(1))
                    .style(style::icon_button(app.theme))
                    .on_press(Message::DismissNotice),
                container(text(t!("bildirim.kapat")).size(m.ui_font_size))
                    .padding([m.space(1), m.space(2)])
                    .style(style::floating(app.theme)),
                tooltip::Position::Top,
            ),
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Start),
    )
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
