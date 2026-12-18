//! The İz tablosu tab of the bottom panel (see [`crate::trace`]).

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Space, column, container, row, rule, scrollable, text};
use iced::{Alignment, Color, Element, Fill, Length};
use kodevi_i18n::t;

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::style::{self, ButtonKind, color, metrics};
use crate::trace::{MAX_VALUE_CHARS, Trace};

/// Width of one character of the code font at the UI size, for column widths.
const CHAR: f32 = 8.0;

/// The tab's contents, or `None` before a program was run step by step.
pub fn trace_tab(app: &Kodevi) -> Option<Element<'_, Message>> {
    let trace = &app.trace;
    if trace.is_empty() {
        return None;
    }
    let m = metrics();
    let p = style::palette(app.theme);
    let muted = |words: String| {
        text(words)
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text)))
    };

    let mut summary = t!("iz.ozet", adim = trace.rows.len() + trace.dropped);
    if trace.dropped > 0 {
        summary = format!("{summary} {}", t!("iz.eski-gizli", sayi = trace.dropped));
    }
    let top = row![
        muted(summary),
        Space::new().width(Fill),
        super::chrome::text_button(app, t!("iz.kopyala"), ButtonKind::Secondary)
            .on_press(Message::TraceCopy),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center);

    // Column widths from the longest text in each.
    let step_width = CHAR * 5.0 + m.space(3);
    let widths: Vec<f32> = trace
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let longest = trace
                .rows
                .iter()
                .filter_map(|r| r.cells.get(index)?.as_ref())
                .map(|c| c.value.chars().count())
                .max()
                .unwrap_or(0)
                .max(Trace::title(column).chars().count())
                .clamp(3, MAX_VALUE_CHARS);
            CHAR * longest as f32 + m.space(3)
        })
        .collect();

    let cell = |content: Element<'static, Message>, width: f32, background: Option<Color>| {
        container(content)
            .width(Length::Fixed(width))
            .padding([m.space(1) / 2.0, m.space(1)])
            .style(move |_: &iced::Theme| container::Style {
                background: background.map(iced::Background::Color),
                border: iced::Border {
                    radius: m.radius_small.into(),
                    ..iced::Border::default()
                },
                ..container::Style::default()
            })
    };
    let header_text = |words: String| -> Element<'static, Message> {
        text(words)
            .size(m.ui_font_size)
            .font(fonts::UI_SEMIBOLD)
            .style(style::text_color(color(p.muted_text)))
            .into()
    };

    let mut header = row![
        cell(header_text(t!("iz.adim").to_string()), step_width, None),
        cell(header_text(t!("iz.satir").to_string()), step_width, None),
    ];
    for (column, width) in trace.columns.iter().zip(&widths) {
        header = header.push(cell(header_text(Trace::title(column)), *width, None));
    }

    let new_background = {
        let mut c = color(p.selection);
        c.a = 0.6;
        c
    };
    let last = trace.rows.len() - 1;
    let mut table = column![].spacing(1.0);
    for (number, r) in trace.rows.iter().enumerate() {
        let plain = |words: String| -> Element<'static, Message> {
            text(words)
                .size(m.ui_font_size)
                .font(fonts::CODE)
                .style(style::text_color(color(p.text)))
                .into()
        };
        let mut line = row![
            cell(plain(r.step.to_string()), step_width, None),
            cell(plain(r.line.to_string()), step_width, None),
        ];
        for (index, width) in widths.iter().enumerate() {
            let (content, background) = match r.cells.get(index).and_then(|c| c.as_ref()) {
                Some(value) if value.new => (
                    text(value.value.clone())
                        .size(m.ui_font_size)
                        .font(fonts::CODE_BOLD)
                        .style(style::text_color(color(p.text)))
                        .into(),
                    Some(new_background),
                ),
                Some(value) => (
                    text(value.value.clone())
                        .size(m.ui_font_size)
                        .font(fonts::CODE)
                        .style(style::text_color(color(p.muted_text)))
                        .into(),
                    None,
                ),
                None => (Space::new().into(), None),
            };
            line = line.push(cell(content, *width, background));
        }
        // The step the program is stopped at.
        let current = number == last;
        table = table.push(
            container(line).style(move |_: &iced::Theme| container::Style {
                background: current.then(|| iced::Background::Color(color(p.current_line))),
                ..container::Style::default()
            }),
        );
    }

    Some(
        column![
            container(top).padding([m.space(1), m.space(4)]),
            // The column titles stay put while the rows scroll up and down;
            // both scroll sideways together when there are many columns.
            scrollable(
                column![
                    header,
                    // A thin line under the titles, so a row half scrolled
                    // away under them reads as scrolled, not as overlapping.
                    container(
                        rule::horizontal(1).style(move |_: &iced::Theme| rule::Style {
                            color: color(p.border),
                            radius: 0.0.into(),
                            fill_mode: rule::FillMode::Full,
                            snap: true,
                        })
                    )
                    .width(Length::Fixed(step_width * 2.0 + widths.iter().sum::<f32>())),
                    scrollable(table)
                        .anchor_bottom()
                        .height(Fill)
                        .spacing(m.space(1)),
                ]
                .padding([0.0, m.space(4)]),
            )
            .direction(Direction::Horizontal(Scrollbar::default()))
            .height(Fill)
            .width(Fill),
        ]
        .into(),
    )
}
