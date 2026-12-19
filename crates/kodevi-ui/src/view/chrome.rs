//! The frame around the program: the one top bar, the ☰ menu and the
//! output card that shows up only when there is something to see
//! (docs/SADE-TASARIM.md).

use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, stack, svg, text, text_input,
    tooltip,
};
use iced::{Alignment, Element, Fill, Length};
use kodevi_i18n::t;

use super::horizontal_line;
use crate::app::{BottomTab, Kodevi, Message, Panel};
use crate::flow::{FlowMessage, Mode};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

const LOGO_SVG: &[u8] = include_bytes!("../../../../assets/logo/kodevi.svg");

/// Everything that can be clicked in the bar is at least this tall.
pub const TARGET: f32 = 40.0;
/// Width of the ☰ menu.
const MENU_WIDTH: f32 = 340.0;

pub fn rename_id() -> iced::widget::Id {
    iced::widget::Id::new("kodevi-program-adi")
}

pub(crate) fn floating_tip<'a>(
    app: &Kodevi,
    content: impl Into<Element<'a, Message>>,
    hint: &'a str,
    position: tooltip::Position,
) -> Element<'a, Message> {
    let m = metrics();
    tooltip(
        content,
        container(text(hint).size(m.ui_font_size))
            .padding([m.space(1), m.space(2)])
            .style(style::floating(app.theme)),
        position,
    )
    .into()
}

/// A plain button with words, 40 px tall like everything else that can be
/// clicked (D-085). Add `on_press` at the call.
pub(crate) fn text_button<'a>(
    app: &Kodevi,
    label: impl text::IntoFragment<'a>,
    kind: ButtonKind,
) -> iced::widget::Button<'a, Message> {
    tall_button(app, text(label).size(metrics().ui_font_size), kind)
}

/// A 40×40 button around one icon or a short label, centred (D-086).
pub(crate) fn square_button<'a>(
    content: impl Into<Element<'a, Message>>,
) -> iced::widget::Button<'a, Message> {
    button(container(content).center(Fill))
        .width(Length::Fixed(TARGET))
        .height(Length::Fixed(TARGET))
        .padding(0)
}

/// Padding that makes a one-line text field 40 px tall (D-086).
pub(crate) fn field_padding() -> iced::Padding {
    let m = metrics();
    let line = m.ui_font_size * 1.3;
    iced::Padding::from([((TARGET - line) / 2.0).max(0.0), m.space(2)])
}

/// The same 40 px button for any content, such as an icon beside words (D-085).
pub(crate) fn tall_button<'a>(
    app: &Kodevi,
    content: impl Into<Element<'a, Message>>,
    kind: ButtonKind,
) -> iced::widget::Button<'a, Message> {
    let m = metrics();
    button(container(content).height(Fill).align_y(Alignment::Center))
        .height(Length::Fixed(TARGET))
        .padding([0.0, m.space(3)])
        .style(style::button(app.theme, kind))
}

/// A labelled button of the bar.
pub(crate) fn bar_button<'a>(
    app: &Kodevi,
    glyph: Icon,
    label: &'a str,
    kind: ButtonKind,
    message: Message,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let tint = match kind {
        ButtonKind::Primary => color(p.on_accent),
        _ => color(p.text),
    };
    let content = row![
        icon(glyph, m.icon_large, tint),
        text(label)
            .size(m.ui_font_size + 2.0)
            .font(fonts::UI_SEMIBOLD),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);
    button(container(content).height(Fill).align_y(Alignment::Center))
        .padding([0.0, m.space(4)])
        .height(Length::Fixed(TARGET))
        .style(style::button(app.theme, kind))
        .on_press(message)
        .into()
}

/// Below this width (in logical pixels) the bar drops the quiet
/// "Örnek"/"Kaydedildi" word and shows Adım adım as its icon alone, so
/// Çalıştır and ☰ stay in view down to the smallest window, 800×500
/// (D-162).
const COMPACT_BAR: f32 = 940.0;
/// A longer program name is cut with "…" in the bar; a click shows it
/// whole, ready to rename (D-162).
const NAME_CHARS: usize = 22;

fn logo(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    // The logo is the way home: Başlangıç.
    floating_tip(
        app,
        button(
            svg(svg::Handle::from_memory(LOGO_SVG))
                .width(TARGET - m.space(2))
                .height(TARGET - m.space(2)),
        )
        .padding(m.space(1))
        .style(style::icon_button(app.theme))
        .on_press(Message::ShowWelcome),
        t!("ust.baslangic-ipucu"),
        tooltip::Position::Bottom,
    )
}

fn menu_button(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    floating_tip(
        app,
        button(container(icon(Icon::Menu, m.icon_large + 4.0, color(p.text))).center(Fill))
            .width(Length::Fixed(TARGET + m.space(2)))
            .height(Length::Fixed(TARGET))
            .padding(0)
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::Menu(!app.menu)),
        t!("menu.ipucu"),
        tooltip::Position::Bottom,
    )
}

fn frame<'a>(bar: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let m = metrics();
    container(bar)
        .height(Length::Fixed(TARGET + m.space(4)))
        .align_y(Alignment::Center)
        .padding([0.0, m.space(3)])
        .into()
}

fn short_name(name: &str) -> String {
    if name.chars().count() <= NAME_CHARS {
        name.to_owned()
    } else {
        let mut cut: String = name.chars().take(NAME_CHARS - 1).collect();
        cut.push('…');
        cut
    }
}

/// The one bar at the top:
/// logo · program name · [Akış diyagramı | Kod] · Adım adım · Çalıştır · ☰
pub fn top_bar(app: &Kodevi) -> Element<'_, Message> {
    let m = metrics();
    if app.active_document().is_none() {
        // Başlangıç: the app's name and the menu.
        let bar = row![
            logo(app),
            text("Kodevi")
                .size(m.ui_font_size + 5.0)
                .font(fonts::UI_SEMIBOLD),
            Space::new().width(Fill),
            menu_button(app),
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Center);
        return frame(bar);
    }
    frame(iced::widget::responsive(move |size| {
        {
            // Sunum modu's bigger words and its Sunumdan çık need more room.
            let room = if app.presenting.is_some() {
                COMPACT_BAR + 260.0
            } else {
                COMPACT_BAR
            };
            program_bar(app, size.width < room)
        }
    }))
}

fn program_bar(app: &Kodevi, compact: bool) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let Some(doc) = app.active_document() else {
        return Space::new().into();
    };
    let menu = menu_button(app);
    let mut bar = row![logo(app)]
        .spacing(m.space(3))
        .align_y(Alignment::Center)
        .height(Fill);

    // The program's name; a click renames it.
    let name: Element<'_, Message> = match &app.rename {
        Some(typed) => text_input(t!("ust.ad-yer-tutucu"), typed)
            .id(rename_id())
            .on_input(Message::RenameInput)
            .on_submit(Message::RenameDone)
            .size(m.ui_font_size + 3.0)
            .padding([m.space(2), m.space(3)])
            .width(Length::Fixed(260.0))
            .style(style::search_field(app.theme))
            .into(),
        None => floating_tip(
            app,
            button(
                container(
                    text(short_name(&crate::programs::stem(&doc.name)))
                        .size(m.ui_font_size + 3.0)
                        .font(fonts::UI_SEMIBOLD)
                        .wrapping(text::Wrapping::None),
                )
                .height(Fill)
                .align_y(Alignment::Center),
            )
            .padding([0.0, m.space(2)])
            .height(Length::Fixed(TARGET))
            .style(style::button(app.theme, ButtonKind::Ghost))
            .on_press_maybe(app.presenting.is_none().then_some(Message::RenameStart)),
            t!("ust.ad-ipucu"),
            tooltip::Position::Bottom,
        ),
    };
    bar = bar.push(name);
    // A quiet word that the work is safe.
    let state = if doc.example.is_some() && !doc.is_modified() {
        t!("ust.ornek")
    } else if doc.path.is_some() && !doc.is_modified() {
        t!("ust.kaydedildi")
    } else {
        ""
    };
    // The word always takes the room of the longest one, so the Kod/Akış
    // switch next to it stays still when "Kaydedildi" comes and goes.
    let longest = [t!("ust.ornek"), t!("ust.kaydedildi")]
        .into_iter()
        .max_by_key(|w| w.chars().count())
        .unwrap_or_default();
    let word = |w: &'static str, c: iced::Color| {
        text(w)
            .size(m.ui_font_size)
            .style(style::text_color(c))
            .wrapping(text::Wrapping::None)
    };
    if !compact {
        bar = bar.push(stack![
            word(longest, iced::Color::TRANSPARENT),
            word(state, color(p.muted_text)),
        ]);
    }
    bar = bar.push(Space::new().width(Fill));
    bar = bar.push(super::flow::mode_switch(app));
    bar = bar.push(Space::new().width(Fill));

    if app.presenting.is_some() {
        bar = bar.push(if compact {
            floating_tip(
                app,
                square_button(icon(Icon::Close, m.icon_large, color(p.text)))
                    .style(style::button(app.theme, ButtonKind::Secondary))
                    .on_press(Message::TogglePresentation),
                t!("sunum.cik"),
                tooltip::Position::Bottom,
            )
        } else {
            bar_button(
                app,
                Icon::Close,
                t!("sunum.cik"),
                ButtonKind::Secondary,
                Message::TogglePresentation,
            )
        });
    }
    // Adım adım stays in Sunum modu too: stepping through a program is
    // what a teacher most often shows the class (D-148).
    let step: Element<'_, Message> = if compact {
        square_button(icon(Icon::StepForward, m.icon_large, color(p.text)))
            .style(style::button(app.theme, ButtonKind::Secondary))
            .on_press(Message::Step)
            .into()
    } else {
        bar_button(
            app,
            Icon::StepForward,
            t!("ust.adim-adim"),
            ButtonKind::Secondary,
            Message::Step,
        )
    };
    bar = bar.push(floating_tip(
        app,
        step,
        if compact {
            t!("ust.adim-adim")
        } else {
            t!("ust.adim-adim-ipucu")
        },
        tooltip::Position::Bottom,
    ));
    let (glyph, label, hint, message) = if app.running.is_some() {
        (
            Icon::Square,
            t!("ust.durdur"),
            t!("ust.durdur-ipucu"),
            Message::Stop,
        )
    } else {
        (
            Icon::Play,
            t!("ust.calistir"),
            t!("ust.calistir-ipucu"),
            Message::Run,
        )
    };
    bar = bar.push(floating_tip(
        app,
        bar_button(app, glyph, label, ButtonKind::Primary, message),
        hint,
        tooltip::Position::Bottom,
    ));
    if app.presenting.is_none() {
        bar = bar.push(menu);
    }
    bar.into()
}

/// The ☰ menu, over everything, under its button. A click beside it
/// closes it.
pub fn menu(app: &Kodevi) -> Option<Element<'_, Message>> {
    if !app.menu {
        return None;
    }
    let m = metrics();
    let p = style::palette(app.theme);
    let has_doc = app.active_document().is_some();
    let item = |glyph: Icon, label: &'static str, keys: &'static str, message: Message| {
        let mut content = row![
            icon(glyph, m.icon_large, color(p.muted_text)),
            text(label).size(m.ui_font_size + 1.0),
            Space::new().width(Fill),
        ]
        .spacing(m.space(3))
        .align_y(Alignment::Center);
        if !keys.is_empty() {
            content = content.push(
                container(
                    text(keys)
                        .size(m.ui_font_size - 1.0)
                        .style(style::text_color(color(p.muted_text))),
                )
                .padding([2.0, m.space(2)])
                .style(style::surface(
                    color(p.panel),
                    Some(color(p.border)),
                    m.radius_small,
                )),
            );
        }
        Element::from(
            button(container(content).height(Fill).align_y(Alignment::Center))
                .width(Fill)
                .height(Length::Fixed(TARGET))
                .padding([0.0, m.space(3)])
                .style(style::row_button(app.theme, false))
                .on_press(Message::MenuPick(Box::new(message))),
        )
    };
    let line = || -> Element<'_, Message> {
        container(horizontal_line(color(p.border)))
            .padding([m.space(1), 0.0])
            .into()
    };

    let mut items: Vec<Element<'_, Message>> = vec![
        item(Icon::FilePlus, t!("menu.yeni"), "Ctrl+N", Message::NewFile),
        item(Icon::FolderOpen, t!("menu.ac"), "Ctrl+O", Message::OpenFile),
    ];
    if has_doc {
        items.push(item(
            Icon::Save,
            t!("menu.farkli-kaydet"),
            "Ctrl+Shift+S",
            Message::SaveAs,
        ));
        items.push(item(
            Icon::FileCode,
            t!("menu.python-kaydet"),
            "",
            Message::SaveAsPython,
        ));
        items.push(if app.mode == Mode::Akis {
            item(
                Icon::Download,
                t!("menu.resim-pdf"),
                "",
                Message::Flow(FlowMessage::ExportOpen),
            )
        } else {
            item(
                Icon::Download,
                t!("menu.kod-resmi"),
                "",
                Message::CodeImageSave,
            )
        });
        items.push(line());
        items.push(item(
            Icon::Maximize,
            t!("menu.sunum"),
            "F11",
            Message::TogglePresentation,
        ));
        items.push(item(
            Icon::Terminal,
            t!("menu.hizli-dene"),
            "",
            Message::SelectBottomTab(BottomTab::HizliDene),
        ));
    }
    items.push(item(
        Icon::BookOpen,
        t!("menu.rehber"),
        "Ctrl+Shift+R",
        Message::TogglePanel(Panel::Rehber),
    ));
    // With a program open, Başlangıç's card was the only way to the
    // exercises (D-121).
    items.push(item(
        Icon::GraduationCap,
        t!("menu.alistirmalar"),
        "Ctrl+Shift+L",
        Message::TogglePanel(Panel::Alistirmalar),
    ));
    items.push(line());
    items.push(item(
        Icon::Settings,
        t!("menu.ayarlar"),
        "Ctrl+,",
        Message::TogglePanel(Panel::Ayarlar),
    ));
    items.push(item(
        Icon::Lightbulb,
        t!("menu.komutlar"),
        "F1",
        Message::PaletteOpen,
    ));
    items.push(item(
        Icon::Info,
        t!("menu.hakkinda"),
        "",
        Message::AboutOpen,
    ));

    // In a short window (800×500) the list scrolls, so Komutlar and
    // Kodevi hakkında stay reachable (D-162).
    let card = container(
        iced::widget::scrollable(column(items).spacing(2))
            .direction(iced::widget::scrollable::Direction::Vertical(
                iced::widget::scrollable::Scrollbar::new().spacing(m.space(1)),
            ))
            .height(Length::Shrink),
    )
    .width(Length::Fixed(MENU_WIDTH))
    .padding(m.space(2))
    .style(style::floating(app.theme));
    let placed = container(opaque(card))
        .width(Fill)
        .height(Fill)
        .align_x(Alignment::End)
        .padding(
            iced::Padding::ZERO
                .top(TARGET + m.space(4))
                .right(m.space(3))
                .bottom(m.space(3)),
        );
    Some(mouse_area(placed).on_press(Message::Menu(false)).into())
}

/// The program's and the output card's shares of the height under the top
/// bar. Program output takes three tenths (D-083); Hızlı dene and İz
/// tablosu are read row by row, so they take four tenths and show more
/// rows on a small or 125 % screen (D-087).
pub fn portions(app: &Kodevi) -> (u16, u16) {
    if !app.bottom_open || app.active_document().is_none() {
        return (1, 0);
    }
    match app.bottom_tab {
        BottomTab::Cikti => (7, 3),
        BottomTab::IzTablosu | BottomTab::HizliDene => (6, 4),
    }
}

/// What the program printed, the variables or Hızlı dene: a card under the
/// program, shown only when it has something in it. Its × hides it until
/// the next run.
pub fn output_card(app: &Kodevi) -> Option<Element<'_, Message>> {
    if !app.bottom_open || app.active_document().is_none() {
        return None;
    }
    let m = metrics();
    let p = style::palette(app.theme);
    let (title, body) = match app.bottom_tab {
        BottomTab::Cikti => (t!("alt-panel.cikti"), super::output::view(app)?),
        BottomTab::IzTablosu => (t!("alt-panel.iz-tablosu"), super::trace::trace_tab(app)?),
        BottomTab::HizliDene => (t!("alt-panel.hizli-dene"), super::quick::quick_tab(app)),
    };
    let close = floating_tip(
        app,
        button(container(icon(Icon::Close, m.icon_large, color(p.muted_text))).center(Fill))
            .width(Length::Fixed(TARGET))
            .height(Length::Fixed(TARGET))
            .padding(0)
            .style(style::icon_button(app.theme))
            .on_press(Message::ToggleBottomPanel),
        t!("alt-panel.gizle"),
        tooltip::Position::Left,
    );
    let header = row![
        text(title)
            .size(m.ui_font_size + 1.0)
            .font(fonts::UI_SEMIBOLD),
        Space::new().width(Fill),
    ]
    .extend(super::output::status(app))
    .push(close)
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .padding([0.0, m.space(2)]);
    Some(
        container(column![
            container(header).padding([m.space(1), m.space(2)]),
            horizontal_line(color(p.border)),
            container(body).height(Fill),
        ])
        .width(Fill)
        // Three or four tenths of the height beside the program (D-083,
        // D-087), so the program keeps most of a small or 125 % screen.
        .height(Length::FillPortion(portions(app).1))
        .style(style::surface(
            color(p.editor),
            Some(color(p.border)),
            m.radius_panel,
        ))
        .into(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_program_name_is_cut_in_the_bar() {
        assert_eq!(short_name("faktoriyel.py"), "faktoriyel.py");
        let long = "ikinci-dereceden-denklem-cozucu";
        let cut = short_name(long);
        assert_eq!(cut.chars().count(), NAME_CHARS);
        assert!(cut.ends_with('…') && long.starts_with(cut.trim_end_matches('…')));
        // Turkish letters count as one each.
        assert_eq!(
            short_name("çğıöşüçğıöşüçğıöşüçğıö"),
            "çğıöşüçğıöşüçğıöşüçğıö"
        );
    }
}
