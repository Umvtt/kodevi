//! What a symbol says: the Python text on one line, and the same step in
//! the words Turkish textbooks use ("Oku: ad", "Yaz: toplam",
//! "toplam ← toplam + i", "sayi ≥ 50 ?").
//!
//! The Turkish style changes only what it is sure about (operators,
//! `True`, the shapes of `input`, `print`, `range`); everything else is
//! shown as written.

use kodevi_i18n::t;

use crate::parse::{is_word, split_top, walk};

/// `text` on one line: line breaks and the indentation after them become
/// one space, and no space is left just inside brackets.
pub fn one_line(text: &str) -> String {
    let mut out = String::new();
    for (i, line) in text.split('\n').enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if i > 0
            && !out.is_empty()
            && !out.ends_with(['(', '[', '{'])
            && !line.starts_with([')', ']', '}'])
        {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

/// Pieces of `text`: string literals (true) and code between them (false).
pub(crate) fn segments(text: &str) -> Vec<(bool, &str)> {
    let mut out = Vec::new();
    let mut code_start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c != '"' && c != '\'' {
            continue;
        }
        // A prefix like f, r, b, rb belongs to the string.
        let mut start = i;
        while start > code_start {
            let prev = text[..start].chars().next_back().expect("start > 0");
            if matches!(prev, 'f' | 'F' | 'r' | 'R' | 'b' | 'B' | 'u' | 'U')
                && !text[..start - 1].chars().next_back().is_some_and(is_word)
            {
                start -= 1;
            } else {
                break;
            }
        }
        let triple = text[i..].starts_with(&c.to_string().repeat(3));
        if triple {
            chars.next();
            chars.next();
        }
        let mut end = text.len();
        while let Some((j, d)) = chars.next() {
            if d == '\\' {
                chars.next();
            } else if d == c {
                if !triple {
                    end = j + 1;
                    break;
                }
                if text[j..].starts_with(&c.to_string().repeat(3)) {
                    chars.next();
                    chars.next();
                    end = j + 3;
                    break;
                }
            }
        }
        if start > code_start {
            out.push((false, &text[code_start..start]));
        }
        out.push((true, &text[start..end]));
        code_start = end;
    }
    if code_start < text.len() {
        out.push((false, &text[code_start..]));
    }
    out
}

/// An expression in textbook notation: `==` becomes `=`, `>=` `≥`, `and`
/// `ve`, `True` `Doğru` and so on. Strings stay as written.
pub fn turkish_expr(expr: &str) -> String {
    let mut out = String::new();
    for (is_string, part) in segments(expr) {
        if is_string {
            out.push_str(part);
            continue;
        }
        let mut chars = part.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            let rest = &part[i..];
            let two = rest.get(..2).unwrap_or("");
            let symbol = match two {
                "==" => Some("="),
                "!=" => Some("≠"),
                ">=" => Some("≥"),
                "<=" => Some("≤"),
                "**" => Some("^"),
                _ => None,
            };
            if let Some(symbol) = symbol {
                out.push_str(symbol);
                chars.next();
                continue;
            }
            if c == '%' && !rest.starts_with("%=") {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push_str(t!("diyagram.ifade.mod"));
                if !rest[1..].starts_with(' ') && rest.len() > 1 {
                    out.push(' ');
                }
                continue;
            }
            let at_word_start = is_word(c) && !part[..i].chars().next_back().is_some_and(is_word);
            if at_word_start {
                let len = rest
                    .char_indices()
                    .find(|&(_, d)| !is_word(d))
                    .map_or(rest.len(), |(j, _)| j);
                let word = &rest[..len];
                let replaced = match word {
                    "and" => Some(t!("diyagram.ifade.ve")),
                    "or" => Some(t!("diyagram.ifade.veya")),
                    "not" => Some(t!("diyagram.ifade.degil")),
                    "True" => Some(t!("diyagram.ifade.dogru")),
                    "False" => Some(t!("diyagram.ifade.yanlis")),
                    "None" => Some(t!("diyagram.ifade.yok")),
                    _ => None,
                };
                out.push_str(replaced.unwrap_or(word));
                for _ in word.chars().skip(1) {
                    chars.next();
                }
                continue;
            }
            out.push(c);
        }
    }
    out
}

/// The byte index of an assignment's `=` (not `==`, `<=`, `:=`, and not a
/// keyword argument inside brackets), and the operator before it for `+=`
/// and the like.
pub fn assignment(text: &str) -> Option<(usize, &str)> {
    let mut found = None;
    walk(text, |i, c, depth| {
        if depth != 0 || c != '=' {
            return true;
        }
        let next = text[i + 1..].chars().next();
        let prev = text[..i].chars().next_back();
        if next == Some('=') {
            return true;
        }
        match prev {
            Some('=' | '!' | '<' | '>' | ':') => {
                // `<<=` and `>>=` are assignments, `<=` is not.
                let before = text[..i].strip_suffix(['<', '>']).unwrap_or("");
                if (prev == Some('<') && before.ends_with('<'))
                    || (prev == Some('>') && before.ends_with('>'))
                {
                    found = Some(i);
                    return false;
                }
                true
            }
            _ => {
                found = Some(i);
                false
            }
        }
    });
    let at = found?;
    let head = &text[..at];
    let op_len = [
        "**", "//", ">>", "<<", "+", "-", "*", "/", "%", "&", "|", "^", "@",
    ]
    .iter()
    .find(|op| head.ends_with(*op))
    .map_or(0, |op| op.len());
    Some((at, &head[at - op_len..]))
}

/// The arguments of a call `name(...)` that makes up the whole of `text`.
pub fn call_args<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(name)?.trim_start();
    let inner = rest.strip_prefix('(')?;
    let close = matching_close(rest)?;
    if !rest[close + 1..].trim().is_empty() {
        return None;
    }
    Some(&inner[..close - 1])
}

/// The byte index of the bracket closing the one `text` starts with.
pub fn matching_close(text: &str) -> Option<usize> {
    let mut found = None;
    walk(text, |i, c, depth| {
        if depth == 0 && i > 0 && matches!(c, ')' | ']' | '}') {
            found = Some(i);
            return false;
        }
        true
    });
    found
}

/// A letter, digit or `_`: a character of a Python name.
pub fn is_name_char(c: char) -> bool {
    is_word(c)
}

/// Whether `text` is a Python name (Turkish letters allowed, as in Python).
pub fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_alphabetic() || first == '_') && chars.all(is_word) && !is_keyword(text)
}

pub fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "False"
            | "None"
            | "True"
            | "and"
            | "as"
            | "assert"
            | "async"
            | "await"
            | "break"
            | "class"
            | "continue"
            | "def"
            | "del"
            | "elif"
            | "else"
            | "except"
            | "finally"
            | "for"
            | "from"
            | "global"
            | "if"
            | "import"
            | "in"
            | "is"
            | "lambda"
            | "nonlocal"
            | "not"
            | "or"
            | "pass"
            | "raise"
            | "return"
            | "try"
            | "while"
            | "with"
            | "yield"
    )
}

/// What an `input(...)` statement reads: the names it fills, the question it
/// asks (as written, with quotes) and the number type it is turned into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputShape {
    pub targets: String,
    pub question: Option<String>,
    pub number: Option<NumberKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberKind {
    Int,
    Float,
}

/// Recognises `x = input("?")`, `x = int(input("?"))`, `float(...)` and a
/// bare `input("?")`. Other uses of `input` (`.split()`, `map`) give `None`.
pub fn input_shape(text: &str) -> Option<InputShape> {
    let (targets, value) = match assignment(text) {
        Some((at, "")) => (text[..at].trim(), text[at + 1..].trim()),
        Some(_) => return None,
        None => ("", text.trim()),
    };
    let (number, inner) = if let Some(args) = call_args(value, "int") {
        (Some(NumberKind::Int), args.trim())
    } else if let Some(args) = call_args(value, "float") {
        (Some(NumberKind::Float), args.trim())
    } else {
        (None, value)
    };
    let args = call_args(inner, "input")?.trim();
    let question = if args.is_empty() {
        None
    } else {
        let parts = segments(args);
        // Only a plain string literal is shown as the question.
        match parts.as_slice() {
            [(true, s)] => Some((*s).to_string()),
            _ => Some(one_line(args)),
        }
    };
    Some(InputShape {
        targets: annotation_free(targets).to_string(),
        question,
        number,
    })
}

/// `x: int` → `x`.
pub fn annotation_free(target: &str) -> &str {
    match split_top(target, ':').as_slice() {
        [name, _] => name.trim(),
        _ => target.trim(),
    }
}

/// Whether `text` contains a call to `input` outside strings.
pub fn mentions_input(text: &str) -> bool {
    let mut found = false;
    walk(text, |i, c, _| {
        if c == 'i'
            && text[i..].starts_with("input")
            && !text[..i]
                .chars()
                .next_back()
                .is_some_and(|p| is_word(p) || p == '.')
            && text[i + 5..].trim_start().starts_with('(')
        {
            found = true;
            return false;
        }
        true
    });
    found
}

/// The name of the function `text` calls, when the statement is just a
/// call (`f(x)`) or an assignment of one (`y = f(x)`).
pub fn called_function(text: &str) -> Option<&str> {
    let value = match assignment(text) {
        Some((at, "")) => text[at + 1..].trim(),
        Some(_) => return None,
        None => text.trim(),
    };
    let name_len = value
        .char_indices()
        .find(|&(_, c)| !is_word(c))
        .map_or(value.len(), |(j, _)| j);
    let name = &value[..name_len];
    (is_name(name) && call_args(value, name).is_some()).then_some(name)
}

/// The words of a `for` header: `for i in range(1, n + 1)` → `("i", "range(1, n + 1)")`.
pub fn for_parts(header: &str) -> Option<(&str, &str)> {
    let rest = header.strip_prefix("async").map_or(header, str::trim_start);
    let rest = rest.strip_prefix("for")?;
    let mut split = None;
    walk(rest, |i, c, depth| {
        if depth == 0
            && c == 'i'
            && rest[i..].starts_with("in")
            && rest[..i].ends_with(char::is_whitespace)
            && rest[i + 2..].starts_with(char::is_whitespace)
        {
            split = Some(i);
            return false;
        }
        true
    });
    let at = split?;
    Some((rest[..at].trim(), rest[at + 2..].trim()))
}

/// The arguments of `range(...)`, split at top-level commas.
pub fn range_args(iterable: &str) -> Option<Vec<&str>> {
    let args = call_args(iterable, "range")?;
    let parts: Vec<&str> = split_top(args, ',').into_iter().map(str::trim).collect();
    (1..=3).contains(&parts.len()).then_some(parts)
}

/// `end - 1`, written simply: `11` → `10`, `n + 1` → `n`, `n` → `n - 1`.
pub fn minus_one(end: &str) -> String {
    if let Ok(number) = end.parse::<i64>() {
        return (number - 1).to_string();
    }
    for suffix in [" + 1", "+1", " +1", "+ 1"] {
        if let Some(base) = end.strip_suffix(suffix)
            && !base.trim().is_empty()
        {
            return base.trim().to_string();
        }
    }
    if end.chars().all(|c| is_word(c) || c == '.') {
        format!("{end} - 1")
    } else {
        format!("({end}) - 1")
    }
}

/// `end + 1`, written simply: `10` → `11`, `n - 1` → `n`, `n` → `n + 1`.
pub fn plus_one(end: &str) -> String {
    if let Ok(number) = end.parse::<i64>() {
        return (number + 1).to_string();
    }
    for suffix in [" - 1", "-1", " -1", "- 1"] {
        if let Some(base) = end.strip_suffix(suffix)
            && !base.trim().is_empty()
        {
            return base.trim().to_string();
        }
    }
    if end.chars().all(|c| is_word(c) || c == '.') {
        format!("{end} + 1")
    } else {
        format!("({end}) + 1")
    }
}

/// Wraps `text` into lines of at most `width` characters, breaking at
/// spaces where possible; at most `max_lines` lines, the last ending in `…`
/// if text was left out.
pub fn wrap(text: &str, width: usize, max_lines: usize) -> Vec<String> {
    let width = width.max(4);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_len = 0;
    for word in text.split(' ') {
        let len = word.chars().count();
        if current_len > 0 && current_len + 1 + len > width {
            lines.push(std::mem::take(&mut current));
            current_len = 0;
        }
        if current_len > 0 {
            current.push(' ');
            current_len += 1;
        }
        // A word longer than a line is cut into pieces.
        let mut rest: Vec<char> = word.chars().collect();
        while current_len + rest.len() > width {
            let take = width - current_len;
            current.extend(rest.drain(..take));
            lines.push(std::mem::take(&mut current));
            current_len = 0;
        }
        current_len += rest.len();
        current.extend(rest);
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        let last = lines.last_mut().expect("max_lines > 0");
        let keep: String = last.chars().take(width.saturating_sub(1)).collect();
        *last = format!("{}…", keep.trim_end());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions_read_like_the_textbook() {
        assert_eq!(
            turkish_expr("notu >= 50 and ad == \"Ali\""),
            "notu ≥ 50 ve ad = \"Ali\""
        );
        assert_eq!(turkish_expr("sayi % 2 != 0"), "sayi mod 2 ≠ 0");
        assert_eq!(
            turkish_expr("x == True or not bitti"),
            "x = Doğru veya değil bitti"
        );
        assert_eq!(
            turkish_expr("print('a == b and c')"),
            "print('a == b and c')"
        );
        assert_eq!(turkish_expr("android or notlar"), "android veya notlar");
    }

    #[test]
    fn finds_assignments() {
        assert_eq!(assignment("x = 1"), Some((2, "")));
        assert_eq!(assignment("toplam += i"), Some((8, "+")));
        assert_eq!(assignment("a //= 2"), Some((4, "//")));
        assert_eq!(assignment("print(a, sep='')"), None);
        assert_eq!(assignment("a == b"), None);
        assert_eq!(assignment("a <= b"), None);
        assert_eq!(assignment("x <<= 1"), Some((4, "<<")));
    }

    #[test]
    fn reads_input_statements() {
        assert_eq!(
            input_shape("sayi = int(input(\"Bir sayı yaz: \"))"),
            Some(InputShape {
                targets: "sayi".into(),
                question: Some("\"Bir sayı yaz: \"".into()),
                number: Some(NumberKind::Int),
            })
        );
        assert_eq!(
            input_shape("ad = input()"),
            Some(InputShape {
                targets: "ad".into(),
                question: None,
                number: None
            })
        );
        assert_eq!(
            input_shape("input('Devam için Enter')").unwrap().targets,
            ""
        );
        assert_eq!(input_shape("a, b = input().split()"), None);
        assert!(mentions_input("a, b = input().split()"));
        assert!(!mentions_input("print('input(')"));
        assert!(!mentions_input("x = my_input(3)"));
    }

    #[test]
    fn reads_for_headers_and_ranges() {
        assert_eq!(
            for_parts("for i in range(1, n + 1)"),
            Some(("i", "range(1, n + 1)"))
        );
        assert_eq!(
            for_parts("for harf in \"in a in\""),
            Some(("harf", "\"in a in\""))
        );
        assert_eq!(range_args("range(1, n + 1)"), Some(vec!["1", "n + 1"]));
        assert_eq!(minus_one("n + 1"), "n");
        assert_eq!(minus_one("11"), "10");
        assert_eq!(minus_one("len(x)"), "(len(x)) - 1");
        assert_eq!(plus_one("10"), "11");
        assert_eq!(plus_one("n"), "n + 1");
    }

    #[test]
    fn finds_called_functions() {
        assert_eq!(called_function("sonuc = asal_mi(sayi)"), Some("asal_mi"));
        assert_eq!(called_function("ciz()"), Some("ciz"));
        assert_eq!(called_function("x = f(1) + 2"), None);
        assert_eq!(called_function("liste.append(3)"), None);
    }

    #[test]
    fn wraps_text() {
        assert_eq!(
            wrap("toplam ← toplam + i", 10, 3),
            ["toplam ←", "toplam + i"]
        );
        assert_eq!(
            wrap("çokçokçokuzunbirkelime", 8, 2),
            ["çokçokço", "kuzunbi…"]
        );
        assert_eq!(wrap("", 8, 2), [""]);
    }

    #[test]
    fn joins_lines() {
        assert_eq!(one_line("toplam = (1 +\n    2\n)"), "toplam = (1 + 2)");
        assert_eq!(one_line("f(\n  a,\n  b)"), "f(a, b)");
    }
}
