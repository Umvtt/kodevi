//! "Düzelt": one-line fixes for the errors whose fix is certain.
//!
//! A fix is offered only when exactly one change makes sense: a missing
//! `:`, `=` in a condition, an indent, a bracket, a quote or a name that
//! differs from a defined one only in upper and lower case. Anything less
//! sure gets no fix, only the card's advice; a wrong fix teaches the wrong
//! thing.

use crate::Card;

/// A change to one line of the student's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    /// The line, counted from 1.
    pub line: u32,
    /// The line as it is now and as it will be, without the line break.
    pub before: String,
    pub after: String,
}

/// The fix for `card`'s error in `source`, the text of the failing file
/// (as it was when the program ran), if one is certain.
pub fn fix(card: &Card, source: &str) -> Option<Fix> {
    let lines: Vec<&str> = source.lines().collect();
    let index = usize::try_from(card.line).ok()?.checked_sub(1)?;
    let line = *lines.get(index)?;
    let after = match card.rule.as_str() {
        "sozdizimi/iki-nokta-eksik" => colon(line),
        "sozdizimi/else-if" => else_if(line),
        "sozdizimi/esittir-karsilastirma" | "sozdizimi/esittir-kosulda" => double_equals(line),
        "sozdizimi/girinti-bekleniyor" => indent_block(&lines, index),
        "sozdizimi/beklenmeyen-girinti" => unindent(&lines, index),
        "sozdizimi/parantez-kapanmadi" => close_bracket(line, card.column),
        "sozdizimi/parantez-fazla" => drop_closer(line, card.column),
        "sozdizimi/parantez-uyusmuyor" => swap_closer(line, card.column),
        "sozdizimi/tirnak-kapanmadi" => close_quote(line),
        "sozdizimi/print-parantez" => print_call(line),
        "sozdizimi/kivrik-tirnak" => straight_quotes(line),
        "sozdizimi/diger-dil-isaret" => python_signs(line),
        "sozdizimi/turkce-anahtar" => python_keyword(line),
        "sozdizimi/def-parantez" => def_parens(line),
        "sozdizimi/anahtar-buyuk-harf" => lower_keyword(line),
        "calisma-zamani/isim-buyuk-harf" => name_case(line, card),
        _ => None,
    }?;
    (after != line).then(|| Fix {
        line: card.line,
        before: line.to_string(),
        after,
    })
}

/// What the scanner knows about one character of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Code,
    /// Inside a string, its quotes included.
    Text,
    Comment,
}

/// Each character of `line` and whether it is code, text or comment. The
/// second value is the quote of a string still open at the end of the line.
fn scan(line: &str) -> (Vec<(char, Part)>, Option<char>) {
    let mut out = Vec::with_capacity(line.len());
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut comment = false;
    for c in line.chars() {
        if comment {
            out.push((c, Part::Comment));
            continue;
        }
        match quote {
            Some(q) => {
                out.push((c, Part::Text));
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                out.push((c, Part::Text));
            }
            None if c == '#' => {
                comment = true;
                out.push((c, Part::Comment));
            }
            None => out.push((c, Part::Code)),
        }
    }
    (out, quote)
}

/// The line split into its code (without trailing spaces) and the rest:
/// the spaces and comment after it. `None` when a string is left open or
/// a triple quote is in the line, which the scanner does not follow.
fn code_and_comment(line: &str) -> Option<(String, String)> {
    if line.contains("'''") || line.contains("\"\"\"") {
        return None;
    }
    let (parts, open) = scan(line);
    if open.is_some() {
        return None;
    }
    let end = parts
        .iter()
        .position(|(_, p)| *p == Part::Comment)
        .unwrap_or(parts.len());
    let code: String = parts[..end].iter().map(|(c, _)| c).collect();
    let rest: String = parts[end..].iter().map(|(c, _)| c).collect();
    let trimmed = code.trim_end();
    let spaces = &code[trimmed.len()..];
    Some((trimmed.to_string(), format!("{spaces}{rest}")))
}

/// The opening bracket each code bracket of `parts` leaves open, in order;
/// `None` when a closer has no opener or the wrong one.
fn open_brackets(parts: &[(char, Part)]) -> Option<Vec<char>> {
    let mut stack = Vec::new();
    for (c, part) in parts {
        if *part != Part::Code {
            continue;
        }
        match c {
            '(' | '[' | '{' => stack.push(*c),
            ')' | ']' | '}' if stack.pop() != Some(opener(*c)) => return None,
            _ => {}
        }
    }
    Some(stack)
}

fn opener(closer: char) -> char {
    match closer {
        ')' => '(',
        ']' => '[',
        _ => '{',
    }
}

fn closer(opener: char) -> char {
    match opener {
        '(' => ')',
        '[' => ']',
        _ => '}',
    }
}

fn indent(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

fn first_word(line: &str) -> &str {
    let line = line.trim_start();
    let end = line
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(line.len());
    &line[..end]
}

/// Lines that start a block and end in `:`.
const BLOCK_WORDS: &[&str] = &[
    "if", "elif", "else", "for", "while", "def", "class", "try", "except", "finally", "with",
];

/// `if x > 5` → `if x > 5:`
fn colon(line: &str) -> Option<String> {
    if !BLOCK_WORDS.contains(&first_word(line)) {
        return None;
    }
    let (code, rest) = code_and_comment(line)?;
    let (parts, _) = scan(&code);
    let balanced = open_brackets(&parts)?.is_empty();
    (balanced && !code.ends_with(':') && !code.ends_with('\\')).then(|| format!("{code}:{rest}"))
}

/// `else if x:` → `elif x:`
fn else_if(line: &str) -> Option<String> {
    let start = indent(line);
    let rest = line.trim_start().strip_prefix("else")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let condition = rest.trim_start().strip_prefix("if")?;
    if !condition.starts_with(char::is_whitespace) {
        return None;
    }
    let fixed = format!("{start}elif{condition}");
    // Often the colon is missing too.
    Some(colon(&fixed).unwrap_or(fixed))
}

/// `if x = 5:` → `if x == 5:`, when the line has one single `=`.
fn double_equals(line: &str) -> Option<String> {
    if !matches!(first_word(line), "if" | "elif" | "while") {
        return None;
    }
    let (parts, open) = scan(line);
    if open.is_some() {
        return None;
    }
    let chars: Vec<char> = parts.iter().map(|(c, _)| *c).collect();
    let mut found = None;
    for (i, (c, part)) in parts.iter().enumerate() {
        if *c != '=' || *part != Part::Code {
            continue;
        }
        let before = i.checked_sub(1).map(|j| chars[j]);
        let after = chars.get(i + 1).copied();
        let joined = matches!(
            before,
            Some('=' | '<' | '>' | '!' | ':' | '+' | '-' | '*' | '/')
        ) || after == Some('=');
        if joined {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(i);
    }
    let at = found?;
    let mut out: String = chars[..at].iter().collect();
    out.push_str("==");
    out.extend(&chars[at + 1..]);
    Some(out)
}

/// The last line before `index` that holds code, with its index.
fn previous_code<'a>(lines: &[&'a str], index: usize) -> Option<(usize, &'a str)> {
    (0..index).rev().map(|i| (i, lines[i])).find(|(_, l)| {
        let t = l.trim_start();
        !t.is_empty() && !t.starts_with('#')
    })
}

/// The unit one level of indent takes in this file: a tab if the file
/// indents with tabs, else four spaces.
fn indent_unit(lines: &[&str]) -> &'static str {
    let tabs = lines.iter().filter(|l| l.starts_with('\t')).count();
    let spaces = lines.iter().filter(|l| l.starts_with(' ')).count();
    if tabs > spaces { "\t" } else { "    " }
}

/// The first line of a block, not indented: one level deeper than the line
/// that opened the block.
fn indent_block(lines: &[&str], index: usize) -> Option<String> {
    let (_, header) = previous_code(lines, index)?;
    let (code, _) = code_and_comment(header)?;
    if !code.ends_with(':') {
        return None;
    }
    let line = lines[index];
    if indent(line).len() > indent(header).len() {
        return None;
    }
    Some(format!(
        "{}{}{}",
        indent(header),
        indent_unit(lines),
        line.trim_start()
    ))
}

/// A line indented for no reason: as far in as the line above it.
fn unindent(lines: &[&str], index: usize) -> Option<String> {
    let (_, above) = previous_code(lines, index)?;
    let (code, _) = code_and_comment(above)?;
    if code.ends_with(':') || code.ends_with('\\') {
        return None;
    }
    let (parts, _) = scan(&code);
    if !open_brackets(&parts)?.is_empty() {
        return None;
    }
    Some(format!("{}{}", indent(above), lines[index].trim_start()))
}

/// `print("a"` → `print("a")`: the line's only unclosed bracket, the one
/// Python pointed at, closed at the end of the code (before a final `:`).
fn close_bracket(line: &str, column: u32) -> Option<String> {
    let (code, rest) = code_and_comment(line)?;
    let (parts, _) = scan(&code);
    let open = open_brackets(&parts)?;
    let [bracket] = open.as_slice() else {
        return None;
    };
    let at = usize::try_from(column).ok()?.checked_sub(1)?;
    if parts.get(at).map(|(c, _)| *c) != Some(*bracket) {
        return None;
    }
    let close = closer(*bracket);
    Some(match code.strip_suffix(':') {
        Some(head) if BLOCK_WORDS.contains(&first_word(line)) => {
            format!("{}{close}:{rest}", head.trim_end())
        }
        _ => format!("{code}{close}{rest}"),
    })
}

/// The line without the character at `column` (from 1), if the line is
/// then balanced.
fn without(line: &str, column: u32) -> Option<String> {
    let at = usize::try_from(column).ok()?.checked_sub(1)?;
    let out: String = line
        .chars()
        .enumerate()
        .filter(|(i, _)| *i != at)
        .map(|(_, c)| c)
        .collect();
    Some(out)
}

fn balanced(line: &str) -> bool {
    let (parts, open) = scan(line);
    open.is_none() && open_brackets(&parts).is_some_and(|s| s.is_empty())
}

/// `print("a"))` → `print("a")`
fn drop_closer(line: &str, column: u32) -> Option<String> {
    let at = usize::try_from(column).ok()?.checked_sub(1)?;
    let (parts, _) = scan(line);
    let (c, part) = *parts.get(at)?;
    if part != Part::Code || !matches!(c, ')' | ']' | '}') {
        return None;
    }
    let out = without(line, column)?;
    balanced(&out).then_some(out)
}

/// `[1, 2)` → `[1, 2]`, if the line is then balanced.
fn swap_closer(line: &str, column: u32) -> Option<String> {
    let at = usize::try_from(column).ok()?.checked_sub(1)?;
    let (parts, _) = scan(line);
    let (c, part) = *parts.get(at)?;
    if part != Part::Code || !matches!(c, ')' | ']' | '}') {
        return None;
    }
    let open = open_brackets(&parts[..at])?;
    let close = closer(*open.last()?);
    let out: String = parts
        .iter()
        .enumerate()
        .map(|(i, (ch, _))| if i == at { close } else { *ch })
        .collect();
    balanced(&out).then_some(out)
}

/// `print("Merhaba)` → `print("Merhaba")`: the quote goes before the
/// brackets that close the line, else at the end. Only when the line has
/// no other quote at all, so it is clear where the text ends.
fn close_quote(line: &str) -> Option<String> {
    if line.contains("'''") || line.contains("\"\"\"") || line.contains('#') {
        return None;
    }
    let (parts, open) = scan(line);
    let quote = open?;
    let quotes = line.chars().filter(|c| *c == '\'' || *c == '"').count();
    if quotes != 1 {
        return None;
    }
    let start = parts.iter().position(|(c, _)| *c == quote)?;
    let before = open_brackets(&parts[..start])?;
    let text: String = parts[start + 1..].iter().map(|(c, _)| c).collect();
    let text = text.trim_end();
    // The closers at the very end that match the brackets still open.
    let mut tail = 0;
    let mut expected = before.iter().rev().map(|b| closer(*b));
    let tail_chars: Vec<char> = text.chars().rev().collect();
    for c in &tail_chars {
        if c.is_whitespace() {
            tail += 1;
            continue;
        }
        if Some(*c) == expected.next() {
            tail += 1;
        } else {
            break;
        }
    }
    let body: String = text.chars().take(text.chars().count() - tail).collect();
    let closers: String = text.chars().skip(text.chars().count() - tail).collect();
    if body.contains([')', ']', '}']) {
        return None;
    }
    let head: String = parts[..=start].iter().map(|(c, _)| c).collect();
    let out = format!("{head}{body}{quote}{closers}");
    balanced(&out).then_some(out)
}

/// `print "a"` → `print("a")`
fn print_call(line: &str) -> Option<String> {
    let (code, rest) = code_and_comment(line)?;
    let args = code.trim_start().strip_prefix("print")?;
    if !args.starts_with(char::is_whitespace) {
        return None;
    }
    let args = args.trim();
    if args.is_empty() || args.ends_with(',') || args.starts_with(">>") {
        return None;
    }
    Some(format!("{}print({args}){rest}", indent(line)))
}

/// Word's and phones' curly quotes → `"` and `'`.
fn straight_quotes(line: &str) -> Option<String> {
    if line.contains(['«', '»']) {
        return None;
    }
    let out: String = line
        .chars()
        .map(|c| match c {
            '“' | '”' | '„' => '"',
            '‘' | '’' => '\'',
            c => c,
        })
        .collect();
    balanced(&out).then_some(out)
}

/// `&&` → `and`, `||` → `or`, and `i++` / `i--` on a line of their own.
fn python_signs(line: &str) -> Option<String> {
    let (code, rest) = code_and_comment(line)?;
    let body = code.trim_start();
    for (sign, step) in [("++", "+="), ("--", "-=")] {
        if let Some(name) = body.strip_suffix(sign) {
            let simple = !name.is_empty()
                && !name.starts_with(|c: char| c.is_ascii_digit())
                && name.chars().all(|c| c.is_alphanumeric() || c == '_');
            if simple {
                return Some(format!("{}{name} {step} 1{rest}", indent(line)));
            }
        }
    }
    let (parts, _) = scan(&code);
    let mut out = String::new();
    let mut i = 0;
    let mut changed = false;
    while i < parts.len() {
        let (c, part) = parts[i];
        let next = parts.get(i + 1).map(|(n, _)| *n);
        let word = match (c, next, part) {
            ('&', Some('&'), Part::Code) => Some("and"),
            ('|', Some('|'), Part::Code) => Some("or"),
            _ => None,
        };
        match word {
            Some(word) => {
                let trimmed = out.trim_end().len();
                out.truncate(trimmed);
                out.push(' ');
                out.push_str(word);
                out.push(' ');
                i += 2;
                while parts.get(i).is_some_and(|(c, _)| *c == ' ') {
                    i += 1;
                }
                changed = true;
            }
            None => {
                out.push(c);
                i += 1;
            }
        }
    }
    changed.then(|| format!("{out}{rest}"))
}

/// Turkish words for Python's block keywords.
const KEYWORDS: &[(&str, &str)] = &[
    ("eğer", "if"),
    ("eger", "if"),
    ("değilse", "else"),
    ("degilse", "else"),
    ("için", "for"),
    ("icin", "for"),
    ("iken", "while"),
    ("tanımla", "def"),
    ("tanimla", "def"),
    ("dene", "try"),
];

/// `eğer x > 5:` → `if x > 5:`
fn python_keyword(line: &str) -> Option<String> {
    let word = first_word(line);
    let (_, right) = KEYWORDS.iter().find(|(w, _)| *w == word)?;
    let rest = &line.trim_start()[word.len()..];
    Some(format!("{}{right}{rest}", indent(line)))
}

/// `If x > 5:` → `if x > 5:`
fn lower_keyword(line: &str) -> Option<String> {
    let word = first_word(line);
    let right = word.to_lowercase();
    if word == right || !crate::detect::LINE_KEYWORDS.contains(&right.as_str()) {
        return None;
    }
    let rest = &line.trim_start()[word.len()..];
    Some(format!("{}{right}{rest}", indent(line)))
}

/// `Print("a")` → `print("a")`: the failing name, and only it, written
/// like the defined name that differs from it only in upper and lower case.
fn name_case(line: &str, card: &Card) -> Option<String> {
    let right = card.suggestion.as_deref()?;
    let start = usize::try_from(card.column).ok()?.checked_sub(1)?;
    let end = usize::try_from(card.end_column).ok()?.checked_sub(1)?;
    let chars: Vec<char> = line.chars().collect();
    let wrong: String = chars.get(start..end)?.iter().collect();
    // Python's columns must point at exactly that name.
    let alone = |i: Option<&char>| i.is_none_or(|c| !(c.is_alphanumeric() || *c == '_'));
    let sure = wrong != right
        && wrong.to_lowercase() == right.to_lowercase()
        && alone(start.checked_sub(1).and_then(|i| chars.get(i)))
        && alone(chars.get(end));
    sure.then(|| {
        let before: String = chars[..start].iter().collect();
        let after: String = chars[end..].iter().collect();
        format!("{before}{right}{after}")
    })
}

/// `def selam:` → `def selam():`
fn def_parens(line: &str) -> Option<String> {
    let (code, rest) = code_and_comment(line)?;
    let name = code
        .trim_start()
        .strip_prefix("def")?
        .strip_suffix(':')?
        .trim();
    let simple = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    simple.then(|| format!("{}def {name}():{rest}", indent(line)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(rule: &str, line: u32, column: u32) -> Card {
        Card {
            rule: rule.into(),
            severity: crate::Severity::Hata,
            title: String::new(),
            ne_oldu: String::new(),
            neden: String::new(),
            ne_yapmali: Vec::new(),
            yanlis: None,
            dogru: None,
            generic: false,
            file: String::new(),
            file_path: String::new(),
            line,
            column,
            end_column: column,
            path: None,
            suggestion: None,
        }
    }

    fn fixed(rule: &str, source: &str, line: u32, column: u32) -> Option<String> {
        fix(&card(rule, line, column), source).map(|f| f.after)
    }

    #[test]
    fn colons() {
        let r = "sozdizimi/iki-nokta-eksik";
        assert_eq!(fixed(r, "if x > 5\n", 1, 9).as_deref(), Some("if x > 5:"));
        assert_eq!(
            fixed(r, "  for i in range(3)  # say\n", 1, 0).as_deref(),
            Some("  for i in range(3):  # say")
        );
        assert_eq!(fixed(r, "x = 5 if y\n", 1, 0), None);
        assert_eq!(fixed(r, "if (x > 5\n", 1, 0), None);
    }

    #[test]
    fn else_if_becomes_elif() {
        let r = "sozdizimi/else-if";
        assert_eq!(fixed(r, "else if x:\n", 1, 0).as_deref(), Some("elif x:"));
        assert_eq!(
            fixed(r, "    else if x > 2\n", 1, 0).as_deref(),
            Some("    elif x > 2:")
        );
    }

    #[test]
    fn equals_in_conditions() {
        let r = "sozdizimi/esittir-karsilastirma";
        assert_eq!(fixed(r, "if a = 5:\n", 1, 0).as_deref(), Some("if a == 5:"));
        assert_eq!(
            fixed(r, "while c = \"a=b\":\n", 1, 0).as_deref(),
            Some("while c == \"a=b\":")
        );
        assert_eq!(fixed(r, "if a = 5 and b = 6:\n", 1, 0), None);
        assert_eq!(fixed(r, "x = 5\n", 1, 0), None);
        assert_eq!(
            fixed("sozdizimi/esittir-kosulda", "if n % 2 = 0:\n", 1, 0).as_deref(),
            Some("if n % 2 == 0:")
        );
    }

    #[test]
    fn indents() {
        let r = "sozdizimi/girinti-bekleniyor";
        assert_eq!(
            fixed(r, "if x:\nprint(1)\n", 2, 0).as_deref(),
            Some("    print(1)")
        );
        assert_eq!(
            fixed(r, "def f():\n\tif x:\n\t# not\n\tprint(1)\n", 4, 0).as_deref(),
            Some("\t\tprint(1)")
        );
        let r = "sozdizimi/beklenmeyen-girinti";
        assert_eq!(
            fixed(r, "a = 1\n    b = 2\n", 2, 0).as_deref(),
            Some("b = 2")
        );
        assert_eq!(fixed(r, "a = (1,\n    2)\n", 2, 0), None);
    }

    #[test]
    fn brackets() {
        let r = "sozdizimi/parantez-kapanmadi";
        assert_eq!(
            fixed(r, "y = int(input(\"Y: \")\n", 1, 8).as_deref(),
            Some("y = int(input(\"Y: \"))")
        );
        assert_eq!(
            fixed(r, "if (x > 3:\n", 1, 4).as_deref(),
            Some("if (x > 3):")
        );
        assert_eq!(fixed(r, "a = [(1, 2\n", 1, 5), None);
        let r = "sozdizimi/parantez-fazla";
        assert_eq!(
            fixed(r, "print(\"a\"))\n", 1, 11).as_deref(),
            Some("print(\"a\")")
        );
        let r = "sozdizimi/parantez-uyusmuyor";
        assert_eq!(
            fixed(r, "x = [1, 2)\n", 1, 10).as_deref(),
            Some("x = [1, 2]")
        );
        assert_eq!(fixed(r, "len([1, 2)])\n", 1, 10), None);
    }

    #[test]
    fn quotes() {
        let r = "sozdizimi/tirnak-kapanmadi";
        assert_eq!(
            fixed(r, "print(\"Merhaba)\n", 1, 7).as_deref(),
            Some("print(\"Merhaba\")")
        );
        assert_eq!(fixed(r, "ad = 'Ece\n", 1, 6).as_deref(), Some("ad = 'Ece'"));
        assert_eq!(
            fixed(r, "ad = input(\"Adın ne?)\n", 1, 12).as_deref(),
            Some("ad = input(\"Adın ne?\")")
        );
        assert_eq!(fixed(r, "print('Ali'nin')\n", 1, 0), None);
        assert_eq!(fixed(r, "print(\"Selam')\n", 1, 0), None);
        let r = "sozdizimi/kivrik-tirnak";
        assert_eq!(
            fixed(r, "print(“A”)\n", 1, 7).as_deref(),
            Some("print(\"A\")")
        );
    }

    #[test]
    fn words_and_signs() {
        assert_eq!(
            fixed("sozdizimi/print-parantez", "print \"a\", b  # x\n", 1, 0).as_deref(),
            Some("print(\"a\", b)  # x")
        );
        let r = "sozdizimi/diger-dil-isaret";
        assert_eq!(
            fixed(r, "if a && b || c:\n", 1, 0).as_deref(),
            Some("if a and b or c:")
        );
        assert_eq!(fixed(r, "if a&&b:\n", 1, 0).as_deref(), Some("if a and b:"));
        assert_eq!(fixed(r, "    i++\n", 1, 0).as_deref(), Some("    i += 1"));
        assert_eq!(fixed(r, "print(\"&&\")\n", 1, 0), None);
        assert_eq!(
            fixed("sozdizimi/turkce-anahtar", "eğer x > 1:\n", 1, 0).as_deref(),
            Some("if x > 1:")
        );
        assert_eq!(fixed("sozdizimi/turkce-anahtar", "yaz x\n", 1, 0), None);
        let r = "sozdizimi/anahtar-buyuk-harf";
        assert_eq!(fixed(r, "If x > 1:\n", 1, 0).as_deref(), Some("if x > 1:"));
        assert_eq!(
            fixed(r, "    ELSE:  # x\n", 1, 0).as_deref(),
            Some("    else:  # x")
        );
        assert_eq!(fixed(r, "Print(x)\n", 1, 0), None);
        let named = |source: &str, column: u32, end: u32, right: &str| {
            let mut c = card("calisma-zamani/isim-buyuk-harf", 1, column);
            c.end_column = end;
            c.suggestion = Some(right.into());
            fix(&c, source).map(|f| f.after)
        };
        assert_eq!(
            named("x = Toplam + Toplam\n", 5, 11, "toplam").as_deref(),
            Some("x = toplam + Toplam")
        );
        assert_eq!(
            named("Print(\"Print\")\n", 1, 6, "print").as_deref(),
            Some("print(\"Print\")")
        );
        // The columns do not point at the whole name: no fix.
        assert_eq!(named("Printer(1)\n", 1, 6, "print"), None);
        assert_eq!(named("x = toplm\n", 5, 10, "toplam"), None);
        assert_eq!(
            fixed("sozdizimi/def-parantez", "def menu:\n", 1, 0).as_deref(),
            Some("def menu():")
        );
    }

    #[test]
    fn other_rules_get_no_fix() {
        assert_eq!(
            fixed("sozdizimi/virgul-eksik", "print(\"a\" b)\n", 1, 0),
            None
        );
        assert_eq!(fixed("calisma-zamani/sifira-bolme", "1/0\n", 1, 0), None);
    }
}
