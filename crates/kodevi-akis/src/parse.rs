//! A small, forgiving reader for Python's statement structure.
//!
//! The flowchart needs statements, their nesting and their lines, not full
//! expressions, so this reads only that: logical lines (joined across
//! brackets, triple-quoted strings and `\`), `;` and inline bodies
//! (`if x: y = 1`), and blocks by indentation. Half-typed code never stops
//! it; what looks wrong is noted in [`Program::problems`] and the rest is
//! read as well as possible.

/// What kind of statement a [`Stmt`] is. Compound statements have a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Simple,
    If,
    Elif,
    Else,
    While,
    For,
    Def,
    Class,
    Try,
    Except,
    Finally,
    With,
    Match,
    Case,
}

impl Kind {
    /// The compound statement a line starts with, if any.
    fn of(text: &str) -> Kind {
        let word = first_word(text);
        let word = if word == "async" {
            first_word(text[5..].trim_start())
        } else {
            word
        };
        match word {
            "if" => Kind::If,
            "elif" => Kind::Elif,
            "else" => Kind::Else,
            "while" => Kind::While,
            "for" => Kind::For,
            "def" => Kind::Def,
            "class" => Kind::Class,
            "try" => Kind::Try,
            "except" => Kind::Except,
            "finally" => Kind::Finally,
            "with" => Kind::With,
            // `match` and `case` are soft keywords: `match = 3` is a name.
            "match" | "case" if soft_keyword_header(text) => {
                if word == "match" {
                    Kind::Match
                } else {
                    Kind::Case
                }
            }
            _ => Kind::Simple,
        }
    }

    pub fn is_compound(self) -> bool {
        self != Kind::Simple
    }
}

/// One statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stmt {
    pub kind: Kind,
    /// The statement's code; for a compound statement, its header without
    /// the closing `:`. Comments are removed; a statement written over
    /// several lines keeps its line breaks.
    pub text: String,
    /// The physical lines (0-based) of this statement or header.
    pub first: usize,
    pub last: usize,
    /// The last physical line of the statement including its body.
    pub end: usize,
    /// Width of the indentation, in columns (a tab counts as 8).
    pub indent: usize,
    /// The indentation as written.
    pub indent_text: String,
    /// Shares its line with code before it (after `;` or a header's `:`).
    pub inline: bool,
    /// A header with its body on the same line (`if x: y = 1`).
    pub inline_body: bool,
    pub body: Vec<Stmt>,
}

/// Something that does not look like finished Python.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Problem {
    /// The physical line (0-based).
    pub line: usize,
    pub kind: ProblemKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    /// A bracket or a string is still open at the end of the file.
    Unclosed,
    /// A `)` `]` or `}` that closes nothing.
    ExtraBracket,
    /// `if`, `while`, `def`... without its `:`.
    MissingColon,
    /// A header with nothing indented under it.
    EmptyBody,
    /// A line indented more (or less) than the lines around it.
    Indent,
}

/// A `#` comment, for the Açıklama notes beside the flowchart's symbols.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    /// The words after `#`, trimmed.
    pub text: String,
    /// Alone on its line (not after code).
    pub full_line: bool,
    /// Width of the line's indentation, in columns.
    pub indent: usize,
}

/// A whole file read into statements.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Program {
    pub body: Vec<Stmt>,
    pub problems: Vec<Problem>,
    /// The number of physical lines.
    pub lines: usize,
    /// One entry per physical line: its comment, if it has one.
    pub comments: Vec<Option<Comment>>,
}

/// Reads `source` into statements.
pub fn parse(source: &str) -> Program {
    let (logical, mut problems, comments) = logical_lines(source);
    let mut statements = Vec::new();
    for line in logical {
        split_statement(line, &mut statements, &mut problems);
    }
    let mut index = 0;
    let indent = statements.first().map_or(0, |s: &Flat| s.indent);
    let body = block(&statements, &mut index, indent, &mut problems);
    problems.sort_by_key(|p| p.line);
    problems.dedup();
    Program {
        body,
        problems,
        lines: source.split('\n').count(),
        comments,
    }
}

/// A logical line: one statement or more (`;`), over one physical line or
/// more.
#[derive(Debug, Clone)]
struct Logical {
    first: usize,
    last: usize,
    indent: usize,
    indent_text: String,
    text: String,
}

/// A statement before blocks are built: compound headers and simple
/// statements in file order, inline bodies one level deeper.
#[derive(Debug, Clone)]
struct Flat {
    kind: Kind,
    text: String,
    first: usize,
    last: usize,
    indent: usize,
    indent_text: String,
    inline: bool,
    inline_body: bool,
    /// Inline statements of this header (`if x: a; b`), already read.
    inline_stmts: Vec<Flat>,
}

fn logical_lines(source: &str) -> (Vec<Logical>, Vec<Problem>, Vec<Option<Comment>>) {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    let mut comments = vec![None; source.split('\n').count()];
    let mut current: Option<Logical> = None;
    // Open brackets, each with the line it was opened on.
    let mut brackets: Vec<usize> = Vec::new();
    // An open string: its quote, whether triple, and its first line.
    let mut string: Option<(char, bool, usize)> = None;

    for (number, raw) in source.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let continuing = current.is_some();
        if !continuing {
            let code = line.trim_start();
            if let Some(comment) = code.strip_prefix('#') {
                comments[number] = Some(Comment {
                    text: comment.trim().to_string(),
                    full_line: true,
                    indent: width(&line[..line.len() - code.len()]),
                });
            }
            if code.is_empty() || code.starts_with('#') {
                continue;
            }
            let indent_text = &line[..line.len() - code.len()];
            current = Some(Logical {
                first: number,
                last: number,
                indent: width(indent_text),
                indent_text: indent_text.to_string(),
                text: String::new(),
            });
        }
        let logical = current.as_mut().expect("set above");
        logical.last = number;
        let start = if continuing {
            0
        } else {
            line.len() - line.trim_start().len()
        };
        if continuing {
            logical.text.push('\n');
        }
        let mut chars = line[start..].char_indices().peekable();
        let mut end = line.len() - start;
        let mut backslash = false;
        while let Some((i, c)) = chars.next() {
            backslash = false;
            if let Some((quote, triple, _)) = string {
                if c == '\\' {
                    if chars.next().is_none() {
                        backslash = true;
                    }
                    continue;
                }
                if c == quote {
                    if !triple {
                        string = None;
                    } else if line[start + i..].starts_with(&quote.to_string().repeat(3)) {
                        chars.next();
                        chars.next();
                        string = None;
                    }
                }
                continue;
            }
            match c {
                '#' => {
                    end = i;
                    comments[number] = Some(Comment {
                        text: line[start + i + 1..].trim().to_string(),
                        full_line: false,
                        indent: logical.indent,
                    });
                    break;
                }
                '"' | '\'' => {
                    let triple = line[start + i..].starts_with(&c.to_string().repeat(3));
                    if triple {
                        chars.next();
                        chars.next();
                    }
                    string = Some((c, triple, number));
                }
                '(' | '[' | '{' => brackets.push(number),
                ')' | ']' | '}' => {
                    if brackets.pop().is_none() {
                        problems.push(Problem {
                            line: number,
                            kind: ProblemKind::ExtraBracket,
                        });
                    }
                }
                '\\' if chars.peek().is_none() => backslash = true,
                _ => {}
            }
        }
        let mut code = &line[start..start + end];
        if backslash && string.is_none() {
            code = code.strip_suffix('\\').unwrap_or(code);
        }
        logical.text.push_str(code.trim_end());
        // A one-line string left open at the end of its line is an error;
        // Python stops it there.
        if let Some((_, false, first)) = string
            && !backslash
        {
            problems.push(Problem {
                line: first,
                kind: ProblemKind::Unclosed,
            });
            string = None;
        }
        if string.is_none() && brackets.is_empty() && !backslash {
            out.push(current.take().expect("set above"));
        }
    }
    if let Some(open) = current.take() {
        let line = brackets
            .first()
            .copied()
            .or(string.map(|s| s.2))
            .unwrap_or(open.first);
        problems.push(Problem {
            line,
            kind: ProblemKind::Unclosed,
        });
        out.push(open);
    }
    (out, problems, comments)
}

/// Splits a logical line at its `;` and after a header's `:`.
fn split_statement(line: Logical, out: &mut Vec<Flat>, problems: &mut Vec<Problem>) {
    let parts = split_top(&line.text, ';');
    let mut first_part = true;
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let flat = read_one(part, &line, !first_part, problems);
        first_part = false;
        // A header's inline body takes the rest of the line, `;` included:
        // `if x: a; b` puts both in the body.
        if flat.inline_body && !flat.inline {
            let header_end = header_colon(&line.text).unwrap_or(line.text.len());
            let rest = &line.text[header_end + 1..];
            let mut flat = flat;
            flat.inline_stmts = split_top(rest, ';')
                .into_iter()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| {
                    let mut inner = read_one(s, &line, true, problems);
                    inner.indent = line.indent + 1;
                    inner
                })
                .collect();
            // The header itself.
            flat.text = line.text[..header_end].trim().to_string();
            out.push(flat);
            return;
        }
        out.push(flat);
    }
}

fn read_one(text: &str, line: &Logical, inline: bool, problems: &mut Vec<Problem>) -> Flat {
    let kind = Kind::of(text);
    let mut flat = Flat {
        kind,
        text: text.to_string(),
        first: line.first,
        last: line.last,
        indent: line.indent,
        indent_text: line.indent_text.clone(),
        inline,
        inline_body: false,
        inline_stmts: Vec::new(),
    };
    if kind.is_compound() {
        match header_colon(text) {
            Some(colon) => {
                flat.inline_body = !text[colon + 1..].trim().is_empty();
                flat.text = text[..colon].trim_end().to_string();
            }
            None => {
                problems.push(Problem {
                    line: line.first,
                    kind: ProblemKind::MissingColon,
                });
            }
        }
    }
    flat
}

/// Builds the statements at `indent` from `index` on, with their bodies.
fn block(
    flats: &[Flat],
    index: &mut usize,
    indent: usize,
    problems: &mut Vec<Problem>,
) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    while let Some(flat) = flats.get(*index) {
        if flat.indent < indent {
            break;
        }
        if flat.indent > indent {
            problems.push(Problem {
                line: flat.first,
                kind: ProblemKind::Indent,
            });
        }
        *index += 1;
        let mut stmt = Stmt {
            kind: flat.kind,
            text: flat.text.clone(),
            first: flat.first,
            last: flat.last,
            end: flat.last,
            indent: flat.indent,
            indent_text: flat.indent_text.clone(),
            inline: flat.inline,
            inline_body: flat.inline_body,
            body: Vec::new(),
        };
        if flat.inline_body {
            stmt.body = flat
                .inline_stmts
                .iter()
                .map(|s| Stmt {
                    kind: s.kind,
                    text: s.text.clone(),
                    first: s.first,
                    last: s.last,
                    end: s.last,
                    indent: s.indent,
                    indent_text: s.indent_text.clone(),
                    inline: true,
                    inline_body: false,
                    body: Vec::new(),
                })
                .collect();
        } else if flat.kind.is_compound() {
            match flats.get(*index) {
                Some(next) if next.indent > flat.indent => {
                    let inner = next.indent;
                    stmt.body = block(flats, index, inner, problems);
                }
                _ => problems.push(Problem {
                    line: flat.last,
                    kind: ProblemKind::EmptyBody,
                }),
            }
        }
        stmt.end = stmt.body.last().map_or(stmt.last, |s| s.end).max(stmt.last);
        out.push(stmt);
    }
    out
}

/// The byte index of a compound header's closing `:`: the first one outside
/// brackets and strings that is not `:=` and does not belong to a `lambda`.
pub fn header_colon(text: &str) -> Option<usize> {
    let mut lambdas = 0usize;
    let mut found = None;
    walk(text, |i, c, depth| {
        if depth != 0 {
            return true;
        }
        if c == ':' {
            if text[i + 1..].starts_with('=') {
                return true;
            }
            if lambdas > 0 {
                lambdas -= 1;
                return true;
            }
            found = Some(i);
            return false;
        }
        if c == 'l' && word_at(text, i) == Some("lambda") {
            lambdas += 1;
        }
        true
    });
    found
}

/// Splits `text` at `sep` outside brackets and strings.
pub fn split_top(text: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    walk(text, |i, c, depth| {
        if depth == 0 && c == sep {
            parts.push(&text[start..i]);
            start = i + c.len_utf8();
        }
        true
    });
    parts.push(&text[start..]);
    parts
}

/// Calls `visit` with every character outside strings and comments, its
/// byte index and the bracket depth around it (an opening or closing
/// bracket itself is reported at the outer depth). Stops when `visit`
/// returns false.
pub fn walk(text: &str, mut visit: impl FnMut(usize, char, usize) -> bool) {
    let mut depth = 0usize;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' | '\'' => {
                let triple = text[i..].starts_with(&c.to_string().repeat(3));
                if triple {
                    chars.next();
                    chars.next();
                }
                while let Some((j, d)) = chars.next() {
                    if d == '\\' {
                        chars.next();
                    } else if d == c {
                        if !triple {
                            break;
                        }
                        if text[j..].starts_with(&c.to_string().repeat(3)) {
                            chars.next();
                            chars.next();
                            break;
                        }
                    } else if d == '\n' && !triple {
                        break;
                    }
                }
            }
            '#' => {
                // A comment runs to the end of its line.
                for (_, d) in chars.by_ref() {
                    if d == '\n' {
                        break;
                    }
                }
            }
            '(' | '[' | '{' => {
                if !visit(i, c, depth) {
                    return;
                }
                depth += 1;
            }
            ')' | ']' | '}' => {
                depth = depth.saturating_sub(1);
                if !visit(i, c, depth) {
                    return;
                }
            }
            _ => {
                if !visit(i, c, depth) {
                    return;
                }
            }
        }
    }
}

/// The whole word (letters, digits, `_`) starting at byte `i`, if a word
/// starts there.
fn word_at(text: &str, i: usize) -> Option<&str> {
    if i > 0 {
        let before = text[..i].chars().next_back()?;
        if is_word(before) {
            return None;
        }
    }
    let rest = &text[i..];
    let len = rest
        .char_indices()
        .find(|&(_, c)| !is_word(c))
        .map_or(rest.len(), |(j, _)| j);
    (len > 0).then(|| &rest[..len])
}

pub(crate) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn first_word(text: &str) -> &str {
    let len = text
        .char_indices()
        .find(|&(_, c)| !is_word(c))
        .map_or(text.len(), |(j, _)| j);
    &text[..len]
}

/// `match x:` and `case 1:` are headers; `match = 3` or `match(x)` alone are
/// not.
fn soft_keyword_header(text: &str) -> bool {
    let rest = text
        .split_once(|c: char| !is_word(c))
        .map_or("", |(_, r)| r);
    let rest = rest.trim_start();
    !rest.is_empty()
        && !rest.starts_with('=')
        && !rest.starts_with('.')
        && header_colon(text).is_some()
}

/// Width of indentation in columns, tabs to the next multiple of 8.
pub(crate) fn width(indent: &str) -> usize {
    indent.chars().fold(0, |w, c| match c {
        '\t' => (w / 8 + 1) * 8,
        _ => w + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(stmts: &[Stmt]) -> Vec<(Kind, &str)> {
        stmts.iter().map(|s| (s.kind, s.text.as_str())).collect()
    }

    #[test]
    fn reads_blocks_by_indentation() {
        let p = parse("a = 1\nif a > 0:\n    print(a)\n    b = 2\nelse:\n    pass\nprint('son')\n");
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        assert_eq!(
            kinds(&p.body),
            [
                (Kind::Simple, "a = 1"),
                (Kind::If, "if a > 0"),
                (Kind::Else, "else"),
                (Kind::Simple, "print('son')"),
            ]
        );
        assert_eq!(
            kinds(&p.body[1].body),
            [(Kind::Simple, "print(a)"), (Kind::Simple, "b = 2")]
        );
        assert_eq!((p.body[1].first, p.body[1].end), (1, 3));
        assert_eq!(p.body[1].body[0].indent_text, "    ");
    }

    #[test]
    fn joins_lines_in_brackets_strings_and_after_backslash() {
        let source = "toplam = (1 +\n          2)\nmetin = \"\"\"bir\niki\"\"\"\nx = 1 + \\\n    2\nprint('a#b')  # yorum\n";
        let p = parse(source);
        assert!(p.problems.is_empty(), "{:?}", p.problems);
        let lines: Vec<_> = p.body.iter().map(|s| (s.first, s.last)).collect();
        assert_eq!(lines, [(0, 1), (2, 3), (4, 5), (6, 6)]);
        assert_eq!(p.body[3].text, "print('a#b')");
        assert_eq!(p.body[2].text, "x = 1 +\n    2");
    }

    #[test]
    fn splits_semicolons_and_inline_bodies() {
        let p = parse("a = 1; b = 2\nif a: print(a); print(b)\nwhile x := f(): pass\n");
        assert_eq!(
            kinds(&p.body),
            [
                (Kind::Simple, "a = 1"),
                (Kind::Simple, "b = 2"),
                (Kind::If, "if a"),
                (Kind::While, "while x := f()"),
            ]
        );
        assert!(p.body[1].inline);
        assert!(p.body[2].inline_body);
        assert_eq!(
            kinds(&p.body[2].body),
            [(Kind::Simple, "print(a)"), (Kind::Simple, "print(b)")]
        );
        assert_eq!(kinds(&p.body[3].body), [(Kind::Simple, "pass")]);
    }

    #[test]
    fn colons_in_lambdas_dicts_and_slices_are_not_the_header_colon() {
        assert_eq!(header_colon("if f(lambda x: x) or d[1:2]:"), Some(27));
        assert_eq!(header_colon("def f(a: int) -> int:"), Some(20));
        assert_eq!(header_colon("if x"), None);
    }

    #[test]
    fn half_typed_code_is_read_with_problems() {
        let p = parse("if x > 1\n    print(x\n");
        assert!(
            p.problems
                .iter()
                .any(|q| q.kind == ProblemKind::MissingColon)
        );
        assert!(p.problems.iter().any(|q| q.kind == ProblemKind::Unclosed));

        let p = parse("for i in range(3):\nprint(i)\n");
        assert_eq!(
            p.problems,
            [Problem {
                line: 0,
                kind: ProblemKind::EmptyBody
            }]
        );

        let p = parse("a = 1\n    b = 2\n");
        assert_eq!(
            p.problems,
            [Problem {
                line: 1,
                kind: ProblemKind::Indent
            }]
        );
        assert_eq!(p.body.len(), 2);

        let p = parse("print('yarım\n");
        assert_eq!(
            p.problems,
            [Problem {
                line: 0,
                kind: ProblemKind::Unclosed
            }]
        );
    }

    #[test]
    fn soft_keywords_are_names_unless_they_start_a_block() {
        let p = parse("match = 3\nmatch komut:\n    case 'a':\n        pass\n");
        assert_eq!(p.body[0].kind, Kind::Simple);
        assert_eq!(p.body[1].kind, Kind::Match);
        assert_eq!(p.body[1].body[0].kind, Kind::Case);
    }

    #[test]
    fn nested_blocks_end_at_the_right_line() {
        let source = "def f(n):\n    for i in range(n):\n        if i:\n            return i\n    return 0\n\nprint(f(3))\n";
        let p = parse(source);
        assert!(p.problems.is_empty());
        assert_eq!(p.body[0].end, 4);
        assert_eq!(p.body[0].body[0].end, 3);
        assert_eq!(p.body[1].first, 6);
    }
}
