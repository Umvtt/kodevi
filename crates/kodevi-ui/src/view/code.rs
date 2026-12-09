//! A read-only, syntax-colored code view for the example programs. The real
//! editable editor (built on `kodevi-editor`) replaces it in milestone M1.

use iced::widget::text::Span;
use iced::widget::{Space, column, container, rich_text, row, scrollable, text};
use iced::{Alignment, Element, Fill, Font, Length};
use kodevi_i18n::t;
use kodevi_python::highlight::{TokenKind, highlight};

use crate::app::{Kodevi, Message};
use crate::fonts;
use crate::icons::{Icon, icon};
use crate::style::{self, color, metrics};

pub fn view(app: &Kodevi, index: usize) -> Element<'_, Message> {
    let m = metrics();
    let p = style::palette(app.theme);
    let example = &crate::examples::all()[index];
    let size = app.code_size;
    let line_height = (size * m.code_line_height).round();
    let lines: Vec<&'static str> = example.code.lines().collect();
    let tokens = highlight(example.code);
    let digits = lines.len().to_string().len().max(2) as f32;
    // JetBrains Mono glyphs are 0.6 em wide.
    let gutter = (digits * size * 0.6 + m.space(10)).round();

    let syntax = &p.syntax;
    let token_color = |kind: TokenKind| match kind {
        TokenKind::Keyword => color(syntax.keyword),
        TokenKind::Builtin => color(syntax.builtin),
        TokenKind::Function => color(syntax.function),
        TokenKind::String => color(syntax.string),
        TokenKind::Number => color(syntax.number),
        TokenKind::Comment => color(syntax.comment),
        TokenKind::Plain => color(p.text),
    };

    let rows = lines
        .iter()
        .zip(tokens)
        .enumerate()
        .map(|(number, (line, line_tokens))| {
            let current = number == 0;
            let spans: Vec<Span<'static, (), Font>> = line_tokens
                .iter()
                .map(|t| {
                    Span::new(&line[t.start..t.end])
                        .color(token_color(t.kind))
                        .font(if t.kind == TokenKind::Keyword {
                            fonts::CODE_BOLD
                        } else {
                            fonts::CODE
                        })
                })
                .collect();
            let number_color = if current {
                color(p.text)
            } else {
                color(p.muted_text)
            };
            let gutter_cell = container(
                text((number + 1).to_string())
                    .size(size)
                    .font(fonts::CODE)
                    .style(style::text_color(number_color)),
            )
            .width(Length::Fixed(gutter))
            .padding(iced::Padding {
                left: m.space(3),
                right: m.space(5),
                ..iced::Padding::ZERO
            })
            .align_x(Alignment::End);
            let line_row = row![
                gutter_cell,
                rich_text(spans)
                    .size(size)
                    .font(fonts::CODE)
                    .wrapping(text::Wrapping::None),
            ]
            .height(Length::Fixed(line_height))
            .align_y(Alignment::Center);
            let background = if current {
                color(p.current_line)
            } else {
                iced::Color::TRANSPARENT
            };
            container(line_row)
                .width(Fill)
                .style(style::surface(background, None, 0.0))
                .into()
        });

    let breadcrumb = row![
        text(t!("dosyalar.ornekler-klasoru"))
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text))),
        icon(Icon::ChevronRight, m.icon_small - 2.0, color(p.muted_text)),
        icon(Icon::FileCode, m.icon_small - 2.0, color(p.accent_text)),
        text(example.file_name).size(m.ui_font_size),
        Space::new().width(Fill),
        text(t!("sekme.salt-okunur"))
            .size(m.ui_font_size)
            .style(style::text_color(color(p.muted_text))),
    ]
    .spacing(m.space(2))
    .align_y(Alignment::Center)
    .padding([m.space(2), m.space(4)]);

    let code = column(rows).padding([m.space(2), 0.0]);
    container(column![breadcrumb, scrollable(code).height(Fill)])
        .width(Fill)
        .height(Fill)
        .style(style::surface(color(p.editor), None, 0.0))
        .into()
}
