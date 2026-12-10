//! The update parts of the window: the "new version ready" card, the status
//! bar item and the settings group.

use iced::widget::{Space, button, column, container, row, text, tooltip};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message, UpdateState};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

/// Width of the prompt card.
const CARD_WIDTH: f32 = 380.0;

/// The card in the bottom-right corner that offers a downloaded update. It
/// does not block the editor: the student can keep working and update later.
pub fn prompt(app: &Kodevi) -> Option<Element<'_, Message>> {
    let UpdateState::Ready { version } = &app.update else {
        return None;
    };
    if !app.update_prompt {
        return None;
    }
    let m = metrics();
    let p = style::palette(app.theme);

    let badge = container(icon(Icon::Download, m.icon_small, color(p.on_accent)))
        .padding(m.space(2))
        .style(style::surface(color(p.accent), None, m.radius_small));

    let close = tooltip(
        button(icon(Icon::Close, m.icon_small - 2.0, color(p.muted_text)))
            .padding(m.space(1))
            .style(style::icon_button(app.theme))
            .on_press(Message::HideUpdatePrompt),
        container(text(t!("guncelleme.kapat")).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        tooltip::Position::Top,
    );

    let body = if app.update_apply_failed {
        text(t!("guncelleme.uygulanamadi")).style(style::text_color(color(p.warning)))
    } else {
        text(t!("guncelleme.hazir-metin", surum = version))
            .style(style::text_color(color(p.muted_text)))
    };

    let actions = row![
        button(text(t!("guncelleme.yeniden-baslat")).size(m.ui_font_size))
            .padding([m.space(2), m.space(3)])
            .style(style::button(app.theme, ButtonKind::Primary))
            .on_press(Message::RestartToUpdate),
        button(text(t!("guncelleme.sonra")).size(m.ui_font_size))
            .padding([m.space(2), m.space(3)])
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::HideUpdatePrompt),
    ]
    .spacing(m.space(2));

    let card = container(
        row![
            badge,
            column![
                row![
                    text(t!("guncelleme.hazir-baslik"))
                        .size(m.ui_font_size + 2.0)
                        .font(fonts::UI_SEMIBOLD)
                        .width(Fill),
                    close
                ]
                .align_y(Alignment::Center),
                body.size(m.ui_font_size).line_height(m.ui_line_height),
                Space::new().height(m.space(1)),
                actions,
            ]
            .spacing(m.space(2))
            .width(Fill),
        ]
        .spacing(m.space(3)),
    )
    .padding(m.space(4))
    .width(Length::Fixed(CARD_WIDTH))
    .style(style::floating(app.theme));

    Some(
        container(card)
            .width(Fill)
            .height(Fill)
            .align_x(Alignment::End)
            .align_y(Alignment::End)
            .padding([m.status_bar_height + m.space(3), m.space(4)])
            .into(),
    )
}

/// The update item in the status bar. It stays there for the whole session:
/// "Güncelleme hazır" when a new version waits, otherwise a small check button.
pub fn status_item(app: &Kodevi) -> Option<Element<'_, Message>> {
    let m = metrics();
    let p = style::palette(app.theme);
    let height = Length::Fixed(m.status_bar_height - m.space(1));
    let label = |glyph: Icon, tint, words: String| {
        row![
            icon(glyph, m.icon_small - 2.0, tint),
            text(words).size(m.ui_font_size)
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center)
    };

    let item: Element<'_, Message> = match &app.update {
        UpdateState::Unavailable => return None,
        UpdateState::Ready { .. } => button(
            container(label(
                Icon::Download,
                color(p.on_accent),
                t!("guncelleme.durum-hazir").to_string(),
            ))
            .height(Fill)
            .align_y(Alignment::Center),
        )
        .padding([0.0, m.space(2)])
        .height(height)
        .style(style::button(app.theme, ButtonKind::Primary))
        .on_press(Message::ShowUpdatePrompt)
        .into(),
        UpdateState::Checking => container(label(
            Icon::Refresh,
            color(p.muted_text),
            t!("guncelleme.durum-denetleniyor").to_string(),
        ))
        .padding([0.0, m.space(2)])
        .height(height)
        .align_y(Alignment::Center)
        .style(move |_| iced::widget::container::Style {
            text_color: Some(color(p.muted_text)),
            ..Default::default()
        })
        .into(),
        UpdateState::Idle | UpdateState::UpToDate | UpdateState::Failed => tooltip(
            button(
                container(icon(Icon::Refresh, m.icon_small - 2.0, color(p.muted_text)))
                    .height(Fill)
                    .align_y(Alignment::Center),
            )
            .padding([0.0, m.space(2)])
            .height(height)
            .style(style::button(app.theme, ButtonKind::Ghost))
            .on_press(Message::CheckUpdates),
            container(text(t!("guncelleme.denetle")).size(m.ui_font_size))
                .padding([m.space(1), m.space(2)])
                .style(style::floating(app.theme)),
            tooltip::Position::Top,
        )
        .into(),
    };
    Some(item)
}

/// The "Güncelleme" group of the settings panel.
pub fn settings_group(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let line = |words: String, tint| {
        text(words)
            .size(m.ui_font_size)
            .line_height(m.ui_line_height)
            .style(style::text_color(tint))
    };

    let mut group = column![
        text(t!("ayarlar.guncelleme"))
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD),
        line(
            t!("guncelleme.kurulu-surum", surum = app.installed_version()),
            color(p.muted_text)
        ),
    ]
    .spacing(m.space(3));

    let status = match &app.update {
        UpdateState::Unavailable => Some((t!("guncelleme.kurulu-degil").to_string(), p.muted_text)),
        UpdateState::Idle => None,
        UpdateState::Checking => Some((
            t!("guncelleme.durum-denetleniyor").to_string(),
            p.muted_text,
        )),
        UpdateState::UpToDate => Some((t!("guncelleme.guncel").to_string(), p.success)),
        UpdateState::Failed => Some((t!("guncelleme.denetlenemedi").to_string(), p.warning)),
        UpdateState::Ready { .. } if app.update_apply_failed => {
            Some((t!("guncelleme.uygulanamadi").to_string(), p.warning))
        }
        UpdateState::Ready { .. } => {
            Some((t!("guncelleme.durum-hazir").to_string(), p.accent_text))
        }
    };
    if let Some((words, tint)) = status {
        group = group.push(line(words, color(tint)));
    }

    let action = match &app.update {
        UpdateState::Ready { .. } => {
            button(text(t!("guncelleme.yeniden-baslat")).size(m.ui_font_size))
                .padding([m.space(2), m.space(3)])
                .style(style::button(app.theme, ButtonKind::Primary))
                .on_press(Message::RestartToUpdate)
        }
        state => button(
            row![
                icon(Icon::Refresh, m.icon_small - 2.0, color(p.text)),
                text(t!("guncelleme.denetle")).size(m.ui_font_size)
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
        )
        .padding([m.space(2), m.space(3)])
        .style(style::button(app.theme, ButtonKind::Secondary))
        .on_press_maybe(
            matches!(
                state,
                UpdateState::Idle | UpdateState::UpToDate | UpdateState::Failed
            )
            .then_some(Message::CheckUpdates),
        ),
    };
    group.push(action).into()
}
