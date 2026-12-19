//! The Hata Yardımcısı's card after a crash, floating under the failing
//! line, and the Hatalar and Değişkenler tabs that keep the same facts.

use iced::widget::{Space, button, column, container, rich_text, row, scrollable, span, text};
use iced::{Alignment, Element, Fill, Length, Padding};
use kodevi_errors::{Card, Severity};
use kodevi_i18n::t;
use kodevi_runner::{Frame, PythonError};

use crate::app::{Crash, Kodevi, Message};
use crate::document::{CodeMetrics, Document};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, ButtonKind, color, metrics};

/// The widest the card gets; narrower windows get a narrower card.
const CARD_WIDTH: f32 = 560.0;
/// Variables shown inside the card; the Değişkenler tab has all.
const CARD_VARIABLES: usize = 5;

/// The card as a layer over the code view, under (or above) the failing
/// line, or `None` when it is closed or belongs to another file.
pub fn floating<'a>(
    app: &'a Kodevi,
    doc: &'a Document,
    breadcrumb: f32,
) -> Option<Element<'a, Message>> {
    let crash = app.crash.as_ref()?;
    let error = app.output.error.as_ref()?;
    let (id, revision) = crash.doc?;
    if !crash.open || id != doc.id || doc.editor.revision() != revision {
        return None;
    }
    let m = CodeMetrics::new(app.code_size);
    let line = crash.card.line.checked_sub(1)? as f32;
    let top = breadcrumb + m.padding + line * m.line_height - doc.scroll.y;
    let bottom = top + m.line_height;
    // Before the first layout the view's size is not known yet: below.
    let height = if doc.viewport.height > 0.0 {
        doc.viewport.height + breadcrumb
    } else {
        f32::INFINITY
    };
    if bottom < breadcrumb || top > height {
        return None;
    }
    let gutter = m.gutter(doc.editor.len_lines());
    let left = (gutter + m.padding - doc.scroll.x).max(metrics().space(2));
    // Below the line when there is room, else above it.
    let below = bottom < height * 0.55;
    // The room the card has, so its buttons are never cut off.
    let room = if below {
        height - bottom - 4.0 - metrics().space(2)
    } else {
        top - 4.0 - metrics().space(2)
    };
    let body = card(app, crash, error, room);
    let placed = if below {
        container(body).padding(Padding {
            top: bottom + 4.0,
            left,
            right: metrics().space(4),
            bottom: metrics().space(2),
        })
    } else {
        container(body)
            .padding(Padding {
                top: metrics().space(2),
                left,
                right: metrics().space(4),
                bottom: (height - top + 4.0).max(0.0),
            })
            .align_bottom(Fill)
    };
    Some(placed.width(Fill).height(Fill).into())
}

/// The card itself.
fn card<'a>(
    app: &'a Kodevi,
    crash: &'a Crash,
    error: &'a PythonError,
    room: f32,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let c = &crash.card;
    let (glyph, tint, label) = severity(app, c.severity);

    // 40×40 with its name on hover (D-088).
    let close = super::chrome::floating_tip(
        app,
        super::chrome::square_button(icon(Icon::Close, m.icon_small, color(p.muted_text)))
            .style(style::icon_button(app.theme))
            .on_press(Message::CrashClose),
        t!("hata-karti.kapat"),
        iced::widget::tooltip::Position::Left,
    );
    let header = row![
        icon(glyph, m.icon_small + 4.0, tint),
        column![
            text(c.title.as_str())
                .size(m.ui_font_size + 2.0)
                .font(fonts::UI_SEMIBOLD)
                .wrapping(text::Wrapping::WordOrGlyph),
            text(format!(
                "{label} · {}",
                t!("hata-karti.konum", dosya = c.file.as_str(), satir = c.line)
            ))
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(2.0)
        .width(Fill),
        close,
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Start);

    let mut body = column![header].spacing(m.space(2) + 2.0);
    if crash.first {
        body = body.push(
            row![
                icon(Icon::Lightbulb, m.icon_small, color(p.info)),
                text(t!("hata-karti.ilk-kez"))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.muted_text))),
            ]
            .spacing(m.space(2))
            .align_y(Alignment::Center),
        );
    }
    // Düzelt's preview replaces the explanation until it is applied or
    // dropped, so the change and its buttons fit without scrolling.
    if let Some(fix) = crash
        .fix
        .as_ref()
        .filter(|_| crash.fix_open && app.crash_fix_ready())
    {
        let buttons = row![
            small(
                app,
                t!("hata-karti.uygula"),
                ButtonKind::Primary,
                Message::CrashFixApply
            ),
            small(
                app,
                t!("hata-karti.vazgec"),
                ButtonKind::Secondary,
                Message::CrashFixCancel
            ),
        ]
        .spacing(m.space(2));
        return frame(app, body.push(fix_preview(app, fix)), buttons.into(), room);
    }
    // What happened, then what to do, then why: on a short window the
    // fix shows before the card has to scroll (D-159).
    body = body.push(section(app, t!("hata-karti.ne-oldu"), &c.ne_oldu));
    if !c.ne_yapmali.is_empty() {
        let mut steps = column![heading(app, t!("hata-karti.ne-yapmali"))].spacing(m.space(1));
        for step in &c.ne_yapmali {
            steps = steps.push(
                row![
                    text("•")
                        .size(m.ui_font_size + 1.0)
                        .style(style::text_color(color(p.accent_text))),
                    marked(app, step),
                ]
                .spacing(m.space(2)),
            );
        }
        body = body.push(steps);
    }
    if !c.neden.is_empty() {
        body = body.push(section(app, t!("hata-karti.neden"), &c.neden));
    }
    if let (Some(wrong), Some(right)) = (&c.yanlis, &c.dogru) {
        body = body.push(
            row![
                example(app, t!("hata-karti.yanlis"), wrong, color(p.error)),
                example(app, t!("hata-karti.dogru"), right, color(p.success)),
            ]
            .spacing(m.space(2)),
        );
    }
    if let Some(path) = &c.path {
        body = body.push(
            text(path.as_str())
                .size(m.ui_font_size)
                .line_height(m.ui_line_height)
                .style(style::text_color(color(p.muted_text))),
        );
    }
    if let Some(variables) = card_variables(app, c, error) {
        body = body.push(variables);
    }
    if c.generic {
        body = body.push(
            text(t!("hata-karti.genel"))
                .size(m.ui_font_size)
                .style(style::text_color(color(p.muted_text))),
        );
    }

    let small = |label, kind, message| small(app, label, kind, message);
    let raw_icon = if crash.raw {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let raw = super::chrome::tall_button(
        app,
        row![
            icon(raw_icon, m.icon_small, color(p.muted_text)),
            text(t!("hata-karti.ham")).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
        ButtonKind::Ghost,
    )
    .on_press(Message::CrashToggleRaw);
    let buttons = if crash.fix.is_some() && app.crash_fix_ready() {
        row![
            small(
                t!("hata-karti.duzelt"),
                ButtonKind::Primary,
                Message::CrashFixPreview
            ),
            small(
                t!("hata-karti.satira-git"),
                ButtonKind::Secondary,
                Message::CrashGoToLine
            ),
            small(
                t!("hata-karti.kopyala"),
                ButtonKind::Secondary,
                Message::CrashCopyReport
            ),
        ]
    } else {
        row![
            small(
                t!("hata-karti.satira-git"),
                ButtonKind::Primary,
                Message::CrashGoToLine
            ),
            small(
                t!("hata-karti.kopyala"),
                ButtonKind::Secondary,
                Message::CrashCopyReport
            ),
        ]
    };
    let buttons = buttons
        .push(Space::new().width(Fill))
        .push(raw)
        .spacing(m.space(2))
        .align_y(Alignment::Center);
    if crash.raw {
        body = body.push(
            container(
                scrollable(
                    container(
                        text(error.text.trim_end())
                            .size(m.ui_font_size)
                            .font(fonts::CODE)
                            .style(style::text_color(color(p.error))),
                    )
                    .padding(m.space(2)),
                )
                .height(Length::Shrink),
            )
            .max_height(m.row_height * 6.0)
            .width(Fill)
            .style(style::surface(
                color(p.editor),
                Some(color(p.border)),
                m.radius_small,
            )),
        );
    }

    frame(app, body, buttons.into(), room)
}

/// The card's floating frame around its `body`. The buttons stay under
/// the scrolling part, so they are always in view, also at 125 % (D-085).
fn frame<'a>(
    app: &Kodevi,
    body: iced::widget::Column<'a, Message>,
    buttons: Element<'a, Message>,
    room: f32,
) -> Element<'a, Message> {
    let m = metrics();
    let footer = m.space(2) + super::chrome::TARGET + m.space(3);
    let tallest = (m.row_height * 16.0).min(room) - footer;
    let text = container(
        scrollable(body.padding(Padding {
            top: m.space(3),
            right: m.space(4),
            bottom: 0.0,
            left: m.space(4),
        }))
        .height(Length::Shrink),
    )
    .max_height(tallest.max(m.row_height * 2.0));
    container(
        column![
            text,
            container(buttons).padding(Padding {
                top: m.space(2),
                right: m.space(4),
                bottom: m.space(3),
                left: m.space(4),
            }),
        ]
        .width(Fill),
    )
    .max_width(CARD_WIDTH)
    .style(style::floating(app.theme))
    .into()
}

/// One of the card's small buttons.
fn small<'a>(
    app: &Kodevi,
    label: &'static str,
    kind: ButtonKind,
    message: Message,
) -> iced::widget::Button<'a, Message> {
    super::chrome::text_button(app, label, kind).on_press(message)
}

fn severity(app: &Kodevi, severity: Severity) -> (Icon, iced::Color, &'static str) {
    let p = style::palette(app.theme);
    match severity {
        Severity::Hata => (Icon::CircleAlert, color(p.error), t!("hata-karti.hata")),
        Severity::Uyari => (Icon::CircleAlert, color(p.warning), t!("hata-karti.uyari")),
        Severity::Ipucu => (Icon::Lightbulb, color(p.info), t!("hata-karti.ipucu")),
    }
}

fn heading<'a>(app: &Kodevi, label: &'static str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    text(label)
        .size(m.ui_font_size)
        .font(fonts::UI_SEMIBOLD)
        .style(style::text_color(color(p.muted_text)))
        .into()
}

fn section<'a>(app: &'a Kodevi, label: &'static str, body: &'a str) -> Element<'a, Message> {
    column![heading(app, label), marked(app, body)]
        .spacing(m_space(1))
        .into()
}

fn m_space(steps: u16) -> f32 {
    metrics().space(steps)
}

/// The longest piece of code between backticks kept on one line: a short
/// one like `toplam = 0` breaking at its spaces reads as two (D-158).
const UNBROKEN_CODE: usize = 24;

/// `code` with no-break spaces when it is short enough to keep whole.
pub(crate) fn unbroken(code: &str) -> String {
    if code.chars().count() <= UNBROKEN_CODE {
        code.replace(' ', "\u{a0}")
    } else {
        code.to_string()
    }
}

/// Text with `code` between backticks set in the code font.
fn marked<'a>(app: &Kodevi, body: &'a str) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let spans: Vec<iced::advanced::text::Span<'a, (), iced::Font>> = body
        .split('`')
        .enumerate()
        .filter(|(_, piece)| !piece.is_empty())
        .map(|(i, piece)| {
            if i % 2 == 1 {
                span(unbroken(piece))
                    .font(fonts::CODE)
                    .color(color(p.accent_text))
            } else {
                span(piece).font(fonts::UI).color(color(p.text))
            }
        })
        .collect();
    rich_text(spans)
        .size(m.ui_font_size + 1.0)
        .line_height(m.ui_line_height)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Fill)
        .into()
}

/// A small "Yanlış" or "Doğru" code box.
pub(crate) fn example<'a>(
    app: &Kodevi,
    label: &'static str,
    code: impl iced::widget::text::IntoFragment<'a>,
    tint: iced::Color,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    container(
        column![
            text(label)
                .size(m.ui_font_size)
                .font(fonts::UI_SEMIBOLD)
                .style(style::text_color(tint)),
            text(code)
                .size(m.ui_font_size)
                .font(fonts::CODE)
                .style(style::text_color(color(p.text))),
        ]
        .spacing(m.space(1)),
    )
    .padding(m.space(2))
    .width(Fill)
    .style(style::surface(color(p.editor), Some(tint), m.radius_small))
    .into()
}

/// "Düzelt": the failing line now and after the fix, one above the other.
fn fix_preview<'a>(app: &Kodevi, fix: &'a kodevi_errors::Fix) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let shown = |line: &str| line.replace('\t', "    ");
    let now = format!("{}  {}", fix.line, shown(&fix.before));
    let then = format!("{}  {}", fix.line, shown(&fix.after));
    column![
        heading(app, t!("hata-karti.duzelt-baslik")),
        example(app, t!("hata-karti.duzelt-simdi"), now, color(p.error)),
        example(app, t!("hata-karti.duzelt-sonra"), then, color(p.success)),
    ]
    .spacing(m.space(1))
    .into()
}

/// The frame the card points at.
fn card_frame<'a>(c: &Card, error: &'a PythonError) -> Option<&'a Frame> {
    error
        .frames
        .iter()
        .rev()
        .find(|f| f.file == c.file_path && f.line == c.line)
}

/// "O andaki değişkenler": those named on the failing line, first.
fn card_variables<'a>(
    app: &'a Kodevi,
    c: &Card,
    error: &'a PythonError,
) -> Option<Element<'a, Message>> {
    let frame = card_frame(c, error)?;
    let words: Vec<&str> = frame
        .code
        .split(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let shown: Vec<_> = frame
        .variables
        .iter()
        .filter(|v| words.contains(&v.name.as_str()))
        .take(CARD_VARIABLES)
        .collect();
    if shown.is_empty() {
        return None;
    }
    let m = metrics();
    let mut list = column![heading(app, t!("hata-karti.degiskenler"))].spacing(m.space(1));
    for variable in shown {
        list = list.push(variable_line(app, variable, false));
    }
    Some(list.into())
}

/// `ad = değer   tür`, with the length for collections; `changed` adds
/// "yeni değer" in the accent colour (Adım adım, D-110).
pub(crate) fn variable_line<'a>(
    app: &Kodevi,
    v: &'a kodevi_runner::Variable,
    changed: bool,
) -> Element<'a, Message> {
    let p = style::palette(app.theme);
    let kind = kind_words(&v.kind, v.length);
    let mut spans: Vec<iced::advanced::text::Span<'a, (), iced::Font>> = vec![
        span(v.name.as_str())
            .font(fonts::CODE_BOLD)
            .color(color(p.text)),
        span(" = ").font(fonts::CODE).color(color(p.muted_text)),
        span(v.value.as_str())
            .font(fonts::CODE)
            .color(color(p.syntax.string)),
        span(format!("   {kind}"))
            .font(fonts::UI)
            .color(color(p.muted_text)),
    ];
    if changed {
        spans.push(
            // No-break spaces keep "· yeni değer" on one line.
            span(format!(
                " ·\u{a0}{}",
                t!("adim.yeni-deger").replace(' ', "\u{a0}")
            ))
            .font(fonts::UI_MEDIUM)
            .color(color(p.accent_text)),
        );
    }
    rich_text(spans)
        .size(super::flow::presenting_size(app))
        .wrapping(text::Wrapping::WordOrGlyph)
        .into()
}

/// The type beside a value, with its length: a text counts characters,
/// a list or a dictionary counts items.
pub(crate) fn kind_words(kind: &str, length: Option<u64>) -> String {
    match length {
        Some(length) if kind == "str" => t!(
            "hata-karti.uzunluklu-metin",
            tur = kind_name(kind),
            uzunluk = length
        ),
        Some(length) => t!(
            "hata-karti.uzunluklu",
            tur = kind_name(kind),
            uzunluk = length
        ),
        None => kind_name(kind).to_string(),
    }
}

/// A value's Python type in plain Turkish words; an unusual type keeps
/// its Python name.
pub(crate) fn kind_name(kind: &str) -> &str {
    match kind {
        "int" => t!("tur.int"),
        "float" => t!("tur.float"),
        "str" => t!("tur.str"),
        "bool" => t!("tur.bool"),
        "list" => t!("tur.list"),
        "tuple" => t!("tur.tuple"),
        "dict" => t!("tur.dict"),
        "set" => t!("tur.set"),
        "NoneType" => t!("tur.none"),
        "range" => t!("tur.range"),
        "function" => t!("tur.function"),
        other => other,
    }
}

/// The last crash as one row that opens its card.
pub(crate) fn crash_entry(app: &Kodevi) -> Option<Element<'_, Message>> {
    let crash = app.crash.as_ref()?;
    let m = metrics();
    let p = style::palette(app.theme);
    let c = &crash.card;
    let (glyph, tint, _) = severity(app, c.severity);
    let entry = button(
        row![
            icon(glyph, m.icon_small, tint),
            column![
                text(c.title.as_str())
                    .size(m.ui_font_size)
                    .font(fonts::UI_MEDIUM)
                    .wrapping(text::Wrapping::WordOrGlyph),
                text(t!(
                    "hata-karti.konum",
                    dosya = c.file.as_str(),
                    satir = c.line
                ))
                .size(m.ui_font_size)
                .style(style::text_color(color(p.muted_text))),
            ]
            .spacing(2.0),
        ]
        .spacing(m.space(2))
        .align_y(Alignment::Start),
    )
    .width(Fill)
    .padding([m.space(1) + 2.0, m.space(3)])
    .style(style::row_button(app.theme, false))
    .on_press(Message::CrashShow);
    Some(entry.into())
}

/// "Raporu kopyala": the card and Python's own text, to paste for a
/// teacher.
pub fn report(c: &Card, error: &PythonError) -> String {
    let mut out = format!(
        "{}\n{}\n\n{}\n{}\n",
        c.title,
        t!("hata-karti.konum", dosya = c.file.as_str(), satir = c.line),
        t!("hata-karti.ne-oldu"),
        c.ne_oldu
    );
    if !c.neden.is_empty() {
        out.push_str(&format!("\n{}\n{}\n", t!("hata-karti.neden"), c.neden));
    }
    if !c.ne_yapmali.is_empty() {
        out.push_str(&format!("\n{}\n", t!("hata-karti.ne-yapmali")));
        for step in &c.ne_yapmali {
            out.push_str(&format!("- {step}\n"));
        }
    }
    if let Some(path) = &c.path {
        out.push_str(&format!("\n{path}\n"));
    }
    out.push_str(&format!(
        "\n{}\n{}",
        t!("hata-karti.ham"),
        error.text.trim_end()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_counts_characters_and_a_list_items() {
        assert_eq!(kind_words("str", Some(5)), "metin, 5 karakter");
        assert_eq!(kind_words("list", Some(3)), "liste, 3 eleman");
        assert_eq!(kind_words("range", Some(4)), "sayı aralığı, 4 eleman");
        assert_eq!(kind_words("int", None), "tam sayı");
    }
}
