//! Small text helpers shared by the editor and the window.

/// Letters (Turkish ones included), digits and `_`: what double-click and
/// `Ctrl+←/→` treat as one word.
pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// What kind of character this is, for word movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharClass {
    Space,
    Word,
    Punctuation,
    Newline,
}

pub fn class(c: char) -> CharClass {
    if c == '\n' {
        CharClass::Newline
    } else if c.is_whitespace() {
        CharClass::Space
    } else if is_word_char(c) {
        CharClass::Word
    } else {
        CharClass::Punctuation
    }
}

/// The spaces and tabs at the start of `line`.
pub fn leading_whitespace(line: &str) -> &str {
    let end = line
        .char_indices()
        .find(|&(_, c)| c != ' ' && c != '\t')
        .map_or(line.len(), |(i, _)| i);
    &line[..end]
}

/// The screen column after `chars`, with tabs expanded to the next stop.
pub fn visual_width(chars: impl Iterator<Item = char>, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    chars.fold(0, |col, c| {
        if c == '\t' {
            col + tab_width - col % tab_width
        } else {
            col + 1
        }
    })
}

/// The `char` column in `line` closest to screen column `goal`.
pub fn column_at_visual(line: impl Iterator<Item = char>, goal: usize, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    let mut col = 0;
    for (index, c) in line.enumerate() {
        let next = if c == '\t' {
            col + tab_width - col % tab_width
        } else {
            col + 1
        };
        if next > goal {
            // Land on the nearer side of a wide tab.
            return if goal - col > (next - col) / 2 {
                index + 1
            } else {
                index
            };
        }
        col = next;
    }
    usize::MAX
}

/// `line` without a trailing comment, as far as a simple scan can tell
/// (a `#` inside a string is not a comment).
pub fn code_part(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                '#' => return &line[..i],
                _ => {}
            },
        }
    }
    line
}

/// Turns `\r\n` and lone `\r` into `\n`.
pub fn normalize_newlines(text: &str) -> std::borrow::Cow<'_, str> {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n").into()
    } else {
        text.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_letters_are_word_chars() {
        assert!("ğüşıöçİĞÜŞÖÇ_x9".chars().all(is_word_char));
        assert!(!"(.: -".chars().any(is_word_char));
    }

    #[test]
    fn tabs_expand_to_stops() {
        assert_eq!(visual_width("\tx".chars(), 4), 5);
        assert_eq!(visual_width("ab\tx".chars(), 4), 5);
        assert_eq!(column_at_visual("\tx".chars(), 4, 4), 1);
        assert_eq!(column_at_visual("\tx".chars(), 1, 4), 0);
        assert_eq!(column_at_visual("\tx".chars(), 3, 4), 1);
        assert_eq!(column_at_visual("ab".chars(), 9, 4), usize::MAX);
    }

    #[test]
    fn comments_are_cut_but_not_in_strings() {
        assert_eq!(code_part("if x:  # not:"), "if x:  ");
        assert_eq!(code_part("print('#') # a"), "print('#') ");
        assert_eq!(code_part(r##"s = "a\"#b""##), r##"s = "a\"#b""##);
    }

    #[test]
    fn newlines_normalized() {
        assert_eq!(normalize_newlines("a\r\nb\rc\n"), "a\nb\nc\n");
    }
}
