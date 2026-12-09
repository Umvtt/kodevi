//! A small, fast Python highlighter that works line by line.
//!
//! It never fails: half-typed and broken code is highlighted as well as it
//! can be. It knows about one thing across lines, triple-quoted strings,
//! through [`LineState`].

/// What a piece of code is, for coloring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    Builtin,
    /// A name followed by `(`, or the name after `def` or `class`.
    Function,
    String,
    Number,
    Comment,
    /// Names, operators, brackets and spaces.
    Plain,
}

/// A colored piece of one line, as a byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

/// What the highlighter carries from one line to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineState {
    #[default]
    Normal,
    /// Inside a `"""` or `'''` string that started on an earlier line.
    InTripleString(u8),
}

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "match", "case", "nonlocal", "not", "or", "pass", "raise", "return",
    "try", "while", "with", "yield",
];

const BUILTINS: &[&str] = &[
    "abs",
    "all",
    "any",
    "bin",
    "bool",
    "chr",
    "dict",
    "dir",
    "divmod",
    "enumerate",
    "eval",
    "filter",
    "float",
    "format",
    "hex",
    "input",
    "int",
    "isinstance",
    "len",
    "list",
    "map",
    "max",
    "min",
    "next",
    "oct",
    "open",
    "ord",
    "pow",
    "print",
    "range",
    "repr",
    "reversed",
    "round",
    "set",
    "sorted",
    "str",
    "sum",
    "tuple",
    "type",
    "zip",
    "self",
];

/// Highlights one line. Returns the tokens and the state for the next line.
pub fn highlight_line(line: &str, state: LineState) -> (Vec<Token>, LineState) {
    let bytes = line.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut previous_word = "";

    if let LineState::InTripleString(quote) = state {
        match find_triple_end(line, 0, quote) {
            Some(end) => {
                tokens.push(Token {
                    kind: TokenKind::String,
                    start: 0,
                    end,
                });
                i = end;
            }
            None => {
                if !line.is_empty() {
                    tokens.push(Token {
                        kind: TokenKind::String,
                        start: 0,
                        end: line.len(),
                    });
                }
                return (tokens, state);
            }
        }
    }

    while i < bytes.len() {
        let c = line[i..].chars().next().unwrap_or(' ');
        let start = i;
        if c == '#' {
            tokens.push(Token {
                kind: TokenKind::Comment,
                start,
                end: line.len(),
            });
            break;
        } else if c == '"' || c == '\'' || (is_string_prefix(line, i) && starts_string(line, i)) {
            // Skip prefixes such as f, r, b, rb.
            while !(bytes[i] == b'"' || bytes[i] == b'\'') {
                i += 1;
            }
            let quote = bytes[i];
            if line[i..].starts_with(if quote == b'"' { "\"\"\"" } else { "'''" }) {
                match find_triple_end(line, i + 3, quote) {
                    Some(end) => i = end,
                    None => {
                        tokens.push(Token {
                            kind: TokenKind::String,
                            start,
                            end: line.len(),
                        });
                        return (tokens, LineState::InTripleString(quote));
                    }
                }
            } else {
                i += 1;
                while i < bytes.len() && bytes[i] != quote {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                i = (i + 1).min(bytes.len());
            }
            tokens.push(Token {
                kind: TokenKind::String,
                start,
                end: i,
            });
            previous_word = "";
        } else if c.is_ascii_digit() || (c == '.' && next_is_digit(line, i)) {
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
            {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Number,
                start,
                end: i,
            });
            previous_word = "";
        } else if c.is_alphabetic() || c == '_' {
            while let Some(ch) = line[i..].chars().next() {
                if ch.is_alphanumeric() || ch == '_' {
                    i += ch.len_utf8();
                } else {
                    break;
                }
            }
            let word = &line[start..i];
            let rest = line[i..].trim_start();
            let kind = if KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else if previous_word == "def" || previous_word == "class" {
                TokenKind::Function
            } else if BUILTINS.contains(&word) {
                TokenKind::Builtin
            } else if rest.starts_with('(') {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            tokens.push(Token {
                kind,
                start,
                end: i,
            });
            previous_word = word;
        } else {
            i += c.len_utf8();
            push_plain(&mut tokens, start, i);
            if !c.is_whitespace() {
                previous_word = "";
            }
        }
    }
    (tokens, LineState::Normal)
}

/// Highlights a whole text, line by line.
pub fn highlight(text: &str) -> Vec<Vec<Token>> {
    let mut state = LineState::Normal;
    text.lines()
        .map(|line| {
            let (tokens, next) = highlight_line(line, state);
            state = next;
            tokens
        })
        .collect()
}

fn push_plain(tokens: &mut Vec<Token>, start: usize, end: usize) {
    if let Some(last) = tokens.last_mut()
        && last.kind == TokenKind::Plain
        && last.end == start
    {
        last.end = end;
        return;
    }
    tokens.push(Token {
        kind: TokenKind::Plain,
        start,
        end,
    });
}

fn next_is_digit(line: &str, i: usize) -> bool {
    line.as_bytes().get(i + 1).is_some_and(u8::is_ascii_digit)
}

/// `f`, `r`, `b`, `u` and their pairs can start a string: `f"..."`, `rb'...'`.
fn is_string_prefix(line: &str, i: usize) -> bool {
    let before_ok = i == 0 || {
        let prev = line[..i].chars().next_back().unwrap_or(' ');
        !(prev.is_alphanumeric() || prev == '_')
    };
    before_ok
        && matches!(
            line.as_bytes()[i].to_ascii_lowercase(),
            b'f' | b'r' | b'b' | b'u'
        )
}

fn starts_string(line: &str, i: usize) -> bool {
    let rest = &line.as_bytes()[i..];
    let prefix_len = rest
        .iter()
        .take(2)
        .take_while(|b| matches!(b.to_ascii_lowercase(), b'f' | b'r' | b'b' | b'u'))
        .count();
    matches!(rest.get(prefix_len), Some(b'"') | Some(b'\''))
}

fn find_triple_end(line: &str, from: usize, quote: u8) -> Option<usize> {
    let closing = if quote == b'"' { "\"\"\"" } else { "'''" };
    line.get(from..)?.find(closing).map(|pos| from + pos + 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind::*;

    fn kinds(line: &str) -> Vec<(TokenKind, &str)> {
        let (tokens, _) = highlight_line(line, LineState::Normal);
        tokens
            .into_iter()
            .filter(|t| t.kind != Plain)
            .map(|t| (t.kind, &line[t.start..t.end]))
            .collect()
    }

    #[test]
    fn colors_a_beginner_line() {
        assert_eq!(
            kinds("for i in range(1, n + 1):  # döngü"),
            [
                (Keyword, "for"),
                (Keyword, "in"),
                (Builtin, "range"),
                (Number, "1"),
                (Number, "1"),
                (Comment, "# döngü")
            ]
        );
    }

    #[test]
    fn functions_strings_and_turkish_names() {
        assert_eq!(
            kinds("def asal_mi(sayı):"),
            [(Keyword, "def"), (Function, "asal_mi")]
        );
        assert_eq!(
            kinds("öğrenci = input(\"Adın? \")"),
            [(Builtin, "input"), (String, "\"Adın? \"")]
        );
        assert_eq!(
            kinds("hesapla(f'{x}')"),
            [(Function, "hesapla"), (String, "f'{x}'")]
        );
        assert_eq!(kinds("x = 'yarım"), [(String, "'yarım")]);
    }

    #[test]
    fn names_that_start_like_prefixes_are_not_strings() {
        assert_eq!(kinds("for f in b:"), [(Keyword, "for"), (Keyword, "in")]);
    }

    #[test]
    fn triple_quoted_strings_span_lines() {
        let lines = highlight("x = \"\"\"bir\niki\nüç\"\"\" + 1");
        assert_eq!(
            lines[1],
            [Token {
                kind: String,
                start: 0,
                end: 3
            }]
        );
        assert_eq!(lines[2][0].kind, String);
        assert!(lines[2].iter().any(|t| t.kind == Number));
    }

    #[test]
    fn tokens_cover_the_line_in_order() {
        let line = "yaş += 1 if a=='b' else 2.5 # son";
        let (tokens, _) = highlight_line(line, LineState::Normal);
        let mut position = 0;
        for t in &tokens {
            assert!(t.start >= position && t.end > t.start, "{tokens:?}");
            position = t.end;
        }
        assert_eq!(position, line.len());
    }
}
