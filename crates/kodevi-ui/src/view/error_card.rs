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
    let body = card(app, crash, error);
    // Below the line when there is room, else above it.
    let placed = if bottom < height * 0.55 {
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
fn card<'a>(app: &'a Kodevi, crash: &'a Crash, error: &'a PythonError) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let c = &crash.card;
    let (glyph, tint, label) = severity(app, c.severity);

    let close = button(icon(Icon::Close, m.icon_small, color(p.muted_text)))
        .padding(m.space(1))
        .style(style::icon_button(app.theme))
        .on_press(Message::CrashClose);
    let header = row![
        icon(glyph, m.icon_small + 4.0, tint),
        column![
            text(c.title.as_str())
                .size(m.ui_font_size + 2.0)
                .font(fonts::UI_SEMIBOLD),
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

    let mut body = column![header].spacing(m.space(3));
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
        return frame(app, body.push(fix_preview(app, fix)).push(buttons));
    }
    body = body.push(section(app, t!("hata-karti.ne-oldu"), &c.ne_oldu));
    if !c.neden.is_empty() {
        body = body.push(section(app, t!("hata-karti.neden"), &c.neden));
    }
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
    let raw = button(
        row![
            icon(raw_icon, m.icon_small, color(p.muted_text)),
            text(t!("hata-karti.ham")).size(m.ui_font_size),
        ]
        .spacing(m.space(1))
        .align_y(Alignment::Center),
    )
    .padding([m.space(1) + 2.0, m.space(2)])
    .style(style::button(app.theme, ButtonKind::Ghost))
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
    body = body.push(
        buttons
            .push(Space::new().width(Fill))
            .push(raw)
            .spacing(m.space(2))
            .align_y(Alignment::Center),
    );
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

    frame(app, body)
}

/// The card's floating frame around its `body`.
fn frame<'a>(app: &Kodevi, body: iced::widget::Column<'a, Message>) -> Element<'a, Message> {
    let m = metrics();
    container(scrollable(body.padding([m.space(3), m.space(4)])).height(Length::Shrink))
        .max_width(CARD_WIDTH)
        .max_height(m.row_height * 16.0)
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
    let m = metrics();
    button(text(label).size(m.ui_font_size))
        .padding([m.space(1) + 2.0, m.space(3)])
        .style(style::button(app.theme, kind))
        .on_press(message)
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
                span(piece).font(fonts::CODE).color(color(p.accent_text))
            } else {
                span(piece).font(fonts::UI).color(color(p.text))
            }
        })
        .collect();
    rich_text(spans)
        .size(m.ui_font_size + 1.0)
        .line_height(m.ui_line_height)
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
        list = list.push(variable_line(app, variable));
    }
    Some(list.into())
}

/// `ad = değer   tür`, with the length for collections.
pub(crate) fn variable_line<'a>(
    app: &Kodevi,
    v: &'a kodevi_runner::Variable,
) -> Element<'a, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let kind = match v.length {
        Some(length) => t!(
            "hata-karti.uzunluklu",
            tur = v.kind.as_str(),
            uzunluk = length
        ),
        None => v.kind.clone(),
    };
    let spans: Vec<iced::advanced::text::Span<'a, (), iced::Font>> = vec![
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
    rich_text(spans).size(m.ui_font_size).into()
}

/// The Hatalar tab and side panel: the last crash, or `None` when there is
/// none.
pub fn errors_tab(app: &Kodevi) -> Option<Element<'_, Message>> {
    let m = metrics();
    let entry = crash_entry(app)?;
    Some(
        scrollable(column![entry].padding([m.space(2), m.space(2)]))
            .height(Fill)
            .into(),
    )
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
                    .font(fonts::UI_MEDIUM),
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

/// The Değişkenler tab: while a program runs step by step, its variables
/// now; else every frame's variables at the crash, the failing frame first.
pub fn variables_tab(app: &Kodevi) -> Option<Element<'_, Message>> {
    if let Some(step) = app.step.as_ref().filter(|s| !s.finished) {
        let m = metrics();
        let p = style::palette(app.theme);
        let mut place = t!("adim.konum", adim = step.count, satir = step.line + 1);
        if step.function != "<module>" {
            place = format!(
                "{place} · {}",
                t!("adim.fonksiyonda", ad = step.function.as_str())
            );
        }
        let mut list = column![
            text(place)
                .size(m.ui_font_size)
                .font(fonts::UI_SEMIBOLD)
                .style(style::text_color(color(p.muted_text)))
        ]
        .spacing(m.space(1));
        if step.variables.is_empty() {
            list = list.push(
                text(t!("adim.degisken-yok"))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.muted_text))),
            );
        }
        for variable in &step.variables {
            list = list.push(
                container(variable_line(app, variable)).padding(Padding::ZERO.left(m.space(3))),
            );
        }
        return Some(
            scrollable(
                container(list)
                    .padding([m.space(2), m.space(4)])
                    .width(Fill),
            )
            .height(Fill)
            .into(),
        );
    }
    let error = app.output.error.as_ref()?;
    if error.frames.is_empty() {
        return None;
    }
    let m = metrics();
    let p = style::palette(app.theme);
    let mut list = column![].spacing(m.space(1));
    let count = error.frames.len();
    for (i, frame) in error.frames.iter().enumerate().rev() {
        let file = frame.file.rsplit(['/', '\\']).next().unwrap_or(&frame.file);
        let place = t!("hata-karti.konum", dosya = file, satir = frame.line);
        let title = if frame.function == "<module>" {
            t!("hata-karti.ana-program", yer = place)
        } else {
            t!(
                "hata-karti.fonksiyon",
                ad = frame.function.as_str(),
                yer = place
            )
        };
        list = list.push(
            text(title)
                .size(m.ui_font_size)
                .font(fonts::UI_SEMIBOLD)
                .style(style::text_color(color(p.muted_text))),
        );
        if frame.variables.is_empty() {
            list = list.push(
                text(t!("hata-karti.degisken-yok"))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.muted_text))),
            );
        }
        for variable in &frame.variables {
            list = list.push(
                container(variable_line(app, variable)).padding(Padding::ZERO.left(m.space(3))),
            );
        }
        // Deep recursion: the frames in the middle were not sent.
        if error.skipped_frames > 0 && i == count - count.min(30) {
            list = list.push(
                text(t!("hata-karti.atlanan", sayi = error.skipped_frames))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.muted_text))),
            );
        }
    }
    Some(
        scrollable(
            container(list)
                .padding([m.space(2), m.space(4)])
                .width(Fill),
        )
        .height(Fill)
        .into(),
    )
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
