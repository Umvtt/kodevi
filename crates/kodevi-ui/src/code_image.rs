//! "Kodu resim olarak kaydet": the code as a PNG picture with its colours
//! and line numbers, to paste into homework or send to a teacher.
//!
//! Drawn by the same software renderer as the flowchart export, on the
//! light theme (exports are printed or pasted into documents, D-055).

use iced::widget::text::{LineHeight, Span};
use iced::widget::{column, container, rich_text, row, span, text};
use iced::{Element, Length, Size};
use kodevi_python::highlight::{TokenKind, highlight};

use crate::app::Message;
use crate::document::CodeMetrics;
use crate::fonts;
use crate::style::{self, color, metrics};

/// The code font size in the picture.
const FONT_SIZE: f32 = 15.0;
/// Space around the code, in pixels.
const MARGIN: f32 = 24.0;
/// Height of the file name line above the code, with its gap.
const TITLE_HEIGHT: f32 = 28.0;
/// The picture is never narrower than this, so a short snippet still has
/// room for its file name.
const MIN_WIDTH: f32 = 360.0;
/// Pictures are drawn at twice the screen size, sharp when printed.
const SCALE: f32 = 2.0;
/// More lines than this make a picture too tall to read or to paste.
pub const MAX_LINES: usize = 200;
/// Spaces drawn for a tab.
const TAB: &str = "    ";

/// What goes into the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    /// Shown above the code.
    pub name: String,
    /// The code, without a final line break.
    pub code: String,
    /// The number of its first line in the file, from 1.
    pub first_line: usize,
}

impl Snippet {
    /// The selected lines of `editor`, whole, or the whole file when nothing
    /// is selected.
    pub fn from_editor(name: &str, editor: &kodevi_editor::Editor) -> Self {
        let selection = editor.selections().primary();
        let (first, last) = if selection.is_empty() {
            (0, editor.len_lines().saturating_sub(1))
        } else {
            let first = editor.line_of(selection.start());
            let mut last = editor.line_of(selection.end());
            // A selection that ends at the start of a line does not take it.
            if last > first && editor.line_start(last) == selection.end() {
                last -= 1;
            }
            (first, last)
        };
        let code = (first..=last)
            .map(|line| editor.line_string(line))
            .collect::<Vec<_>>()
            .join("\n");
        let code = code.trim_end_matches(['\n', '\r']).replace('\t', TAB);
        Self {
            name: name.to_string(),
            code,
            first_line: first + 1,
        }
    }

    pub fn line_count(&self) -> usize {
        self.code.lines().count().max(1)
    }

    /// A file name for the picture: `toplam.py` → `toplam-kod.png`.
    pub fn file_name(&self) -> String {
        let stem = self
            .name
            .rsplit_once('.')
            .map_or(self.name.as_str(), |(stem, _)| stem);
        format!("{stem}-kod.png")
    }
}

/// The logical size of the picture.
fn size(snippet: &Snippet) -> Size {
    let m = CodeMetrics::new(FONT_SIZE);
    let lines = snippet.line_count();
    let last = snippet.first_line + lines - 1;
    let widest = snippet
        .code
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as f32;
    let width = 2.0 * MARGIN + m.gutter(last) + widest * m.advance + m.advance;
    let height = 2.0 * MARGIN + TITLE_HEIGHT + lines as f32 * m.line_height;
    Size::new(width.max(MIN_WIDTH).ceil(), height.ceil())
}

/// The picture's pixels.
pub fn picture(snippet: &Snippet) -> Result<crate::snapshot::Picture, String> {
    let theme = crate::export::THEME;
    let p = style::palette(theme);
    crate::snapshot::draw(
        view(snippet),
        &style::iced_theme(theme),
        size(snippet),
        SCALE,
        color(p.editor),
    )
}

/// The picture as PNG bytes.
pub fn png(snippet: &Snippet) -> Result<Vec<u8>, String> {
    picture(snippet)?.png(false)
}

fn view(snippet: &Snippet) -> Element<'_, Message> {
    let theme = crate::export::THEME;
    let p = style::palette(theme);
    let s = &p.syntax;
    let m = CodeMetrics::new(FONT_SIZE);
    let line_height = LineHeight::Absolute(m.line_height.into());

    let lines = snippet.line_count();
    let last = snippet.first_line + lines - 1;
    let numbers = (snippet.first_line..=last)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join("\n");

    let mut spans: Vec<Span<'_, Message>> = Vec::new();
    for (index, (line, tokens)) in snippet
        .code
        .split('\n')
        .zip(highlight(&snippet.code))
        .enumerate()
    {
        if index > 0 {
            spans.push(span("\n"));
        }
        let mut at = 0;
        for token in tokens {
            if token.start > at {
                spans.push(span(&line[at..token.start]).color(color(p.text)));
            }
            let tint = match token.kind {
                TokenKind::Keyword => s.keyword,
                TokenKind::Builtin => s.builtin,
                TokenKind::Function => s.function,
                TokenKind::String => s.string,
                TokenKind::Number => s.number,
                TokenKind::Comment => s.comment,
                TokenKind::Plain => p.text,
            };
            let piece = span(&line[token.start..token.end]).color(color(tint));
            spans.push(if token.kind == TokenKind::Keyword {
                piece.font(fonts::CODE_BOLD)
            } else {
                piece
            });
            at = token.end;
        }
        if at < line.len() {
            spans.push(span(&line[at..]).color(color(p.text)));
        }
    }

    let gutter = container(
        text(numbers)
            .font(fonts::CODE)
            .size(FONT_SIZE)
            .line_height(line_height)
            .align_x(iced::alignment::Horizontal::Right)
            .style(style::text_color(color(p.muted_text))),
    )
    .width(Length::Fixed(m.gutter(last) - m.padding))
    .align_x(iced::alignment::Horizontal::Right);

    let code = rich_text(spans)
        .font(fonts::CODE)
        .size(FONT_SIZE)
        .line_height(line_height)
        .wrapping(text::Wrapping::None);

    let title = container(
        text(snippet.name.as_str())
            .font(fonts::UI_MEDIUM)
            .size(metrics().ui_font_size)
            .style(style::text_color(color(p.muted_text))),
    )
    .height(Length::Fixed(TITLE_HEIGHT));

    container(column![title, row![gutter, code].spacing(2.0 * m.padding)])
        .padding(MARGIN)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snippet(code: &str) -> Snippet {
        Snippet {
            name: "toplam.py".into(),
            code: code.into(),
            first_line: 1,
        }
    }

    #[test]
    fn the_selected_lines_are_taken_whole() {
        let mut editor = kodevi_editor::Editor::new("a = 1\nb = 2\nc = 3\nd = 4\n");
        let snippet = Snippet::from_editor("x.py", &editor);
        assert_eq!(snippet.code, "a = 1\nb = 2\nc = 3\nd = 4");
        assert_eq!(snippet.first_line, 1);
        // From the middle of line 2 to the start of line 4.
        let start = editor.line_start(1) + 2;
        let end = editor.line_start(3);
        editor.select_range(start..end);
        let snippet = Snippet::from_editor("x.py", &editor);
        assert_eq!(snippet.code, "b = 2\nc = 3");
        assert_eq!(snippet.first_line, 2);
        assert_eq!(snippet.file_name(), "x-kod.png");
    }

    #[test]
    fn the_picture_fits_the_code() {
        let short = size(&snippet("print(1)"));
        let long = size(&snippet(&"x = 1\n".repeat(40)));
        let wide = size(&snippet(&format!("print({})", "1".repeat(200))));
        assert_eq!(short.width, MIN_WIDTH);
        assert!(long.height > short.height * 5.0);
        assert!(wide.width > 1000.0);
    }

    #[test]
    fn a_picture_is_a_png_with_ink_on_it() {
        let snippet = snippet("for i in range(3):\n    print(\"merhaba\", i)");
        let picture = picture(&snippet).expect("picture");
        let expected = size(&snippet);
        assert_eq!(picture.width, (expected.width * SCALE).round() as u32);
        assert_eq!(picture.height, (expected.height * SCALE).round() as u32);
        let background = &picture.rgba[..4];
        assert!(
            picture.rgba.chunks(4).any(|pixel| pixel != background),
            "the code is drawn"
        );
        let png = png(&snippet).expect("png");
        assert_eq!(&png[1..4], b"PNG");
    }

    /// Writes a picture to `target/kod-resmi` to look at by hand:
    /// `cargo test -p kodevi-ui --lib code_image::tests::write_sample -- --ignored`.
    #[test]
    #[ignore = "writes a file to look at by hand"]
    fn write_sample() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/kod-resmi");
        std::fs::create_dir_all(&folder).unwrap();
        let code = include_str!("../../../examples/asal-mi.py");
        let snippet = Snippet {
            name: "asal-mi.py".into(),
            code: code.trim_end().into(),
            first_line: 1,
        };
        std::fs::write(folder.join(snippet.file_name()), png(&snippet).unwrap()).unwrap();
    }
}
