//! Changing the code from the flowchart: add a step on an arrow, change a
//! symbol's text, delete a symbol.
//!
//! Every change is one plain text edit of whole lines, so it keeps the
//! student's other lines (comments, blank lines) exactly as they were, and
//! one Geri al (Ctrl+Z) takes it back.

use crate::chart::{Slot, Target};
use crate::label::{
    InputShape, NumberKind, assignment, call_args, for_parts, input_shape, is_name, plus_one,
    range_args, segments,
};
use crate::parse::{Kind, split_top, walk};

/// One text change: replace the characters `start..end` with `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    /// Character (not byte) positions.
    pub start: usize,
    pub end: usize,
    pub text: String,
    /// The line the changed statement starts on after the edit.
    pub line: usize,
}

impl TextEdit {
    /// The source after the edit (for tests and previews).
    pub fn apply(&self, source: &str) -> String {
        let start = byte_of(source, self.start);
        let end = byte_of(source, self.end);
        format!("{}{}{}", &source[..start], self.text, &source[end..])
    }
}

/// A step as the forms show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// `ad = input("Adın? ")`, `x = int(input(...))`.
    Input {
        var: String,
        /// The question, without quotes.
        question: String,
        number: Option<NumberKind>,
    },
    /// `print("Toplam:", toplam)`: words to show as they are, then a value.
    Output { words: String, value: String },
    /// `toplam = toplam + i`.
    Assign { var: String, value: String },
    /// `if koşul:`.
    If { cond: String },
    /// `while koşul:`.
    While { cond: String },
    /// `for i in range(from, to + 1):`, counting from `from` to `to`.
    Count {
        var: String,
        from: String,
        to: String,
    },
    /// `for x in items:`.
    Each { var: String, items: String },
    /// Any line of Python.
    Code { line: String },
    /// Several lines at once (a ready-made template), each level of
    /// indentation written as four spaces.
    Lines { lines: Vec<String> },
}

/// What is wrong with a form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// The named field is not a valid variable name.
    Name(Field),
    /// The named field is empty.
    Empty(Field),
    /// Brackets or quotes are not closed in the named field.
    Unbalanced(Field),
    /// A condition compares with one `=`, which gives a value (D-138).
    SingleEquals(Field),
    /// A condition joins with a Turkish word: `ve`, `veya` or `değil`,
    /// given with its Python word (D-138).
    TurkishWord(Field, &'static str, &'static str),
}

/// The fields of the forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Var,
    Question,
    Words,
    Value,
    Cond,
    From,
    To,
    Items,
    Line,
}

impl Step {
    /// Whether this step has a body (a decision or a loop).
    pub fn is_block(&self) -> bool {
        matches!(
            self,
            Step::If { .. } | Step::While { .. } | Step::Count { .. } | Step::Each { .. }
        )
    }

    /// Checks the fields before anything is written.
    pub fn check(&self) -> Result<(), Invalid> {
        fn name(text: &str, field: Field) -> Result<(), Invalid> {
            if text.trim().is_empty() {
                Err(Invalid::Empty(field))
            } else if is_targets(text.trim()) {
                Ok(())
            } else {
                Err(Invalid::Name(field))
            }
        }
        fn expr(text: &str, field: Field) -> Result<(), Invalid> {
            if text.trim().is_empty() {
                Err(Invalid::Empty(field))
            } else if balanced(text) {
                Ok(())
            } else {
                Err(Invalid::Unbalanced(field))
            }
        }
        match self {
            Step::Input { var, .. } => name(var, Field::Var),
            Step::Output { words, value } => {
                if words.trim().is_empty() && value.trim().is_empty() {
                    Err(Invalid::Empty(Field::Words))
                } else if !value.trim().is_empty() {
                    expr(value, Field::Value)
                } else {
                    Ok(())
                }
            }
            Step::Assign { var, value } => name(var, Field::Var).and(expr(value, Field::Value)),
            Step::If { cond } | Step::While { cond } => {
                expr(cond, Field::Cond).and_then(|()| condition(cond, Field::Cond))
            }
            Step::Count { var, from, to } => name(var, Field::Var)
                .and(expr(from, Field::From))
                .and(expr(to, Field::To)),
            Step::Each { var, items } => name(var, Field::Var).and(expr(items, Field::Items)),
            Step::Code { line } => expr(line, Field::Line),
            Step::Lines { .. } => Ok(()),
        }
    }

    /// The statement, or a block's header without its `:`.
    pub fn code(&self) -> String {
        match self {
            Step::Input {
                var,
                question,
                number,
            } => {
                let call = if question.is_empty() {
                    "input()".to_string()
                } else {
                    format!("input({})", quote(question))
                };
                let value = match number {
                    Some(NumberKind::Int) => format!("int({call})"),
                    Some(NumberKind::Float) => format!("float({call})"),
                    None => call,
                };
                if var.trim().is_empty() {
                    value
                } else {
                    format!("{} = {value}", var.trim())
                }
            }
            Step::Output { words, value } => {
                let mut parts = Vec::new();
                if !words.is_empty() {
                    parts.push(quote(words));
                }
                if !value.trim().is_empty() {
                    parts.push(value.trim().to_string());
                }
                format!("print({})", parts.join(", "))
            }
            Step::Assign { var, value } => format!("{} = {}", var.trim(), value.trim()),
            Step::If { cond } => format!("if {}", cond.trim()),
            Step::While { cond } => format!("while {}", cond.trim()),
            Step::Count { var, from, to } => {
                let (from, to) = (from.trim(), to.trim());
                let end = plus_one(to);
                if from == "0" {
                    format!("for {} in range({end})", var.trim())
                } else {
                    format!("for {} in range({from}, {end})", var.trim())
                }
            }
            Step::Each { var, items } => format!("for {} in {}", var.trim(), items.trim()),
            Step::Code { line } => line.trim().to_string(),
            Step::Lines { lines } => lines.join("\n"),
        }
    }

    /// Reads a statement back into its form; [`Step::Code`] when it does not
    /// fit one.
    pub fn read(code: &str, kind: Kind) -> Step {
        let code = code.trim();
        let fallback = || Step::Code {
            line: code.to_string(),
        };
        match kind {
            Kind::If | Kind::Elif => {
                let word = if kind == Kind::If { "if" } else { "elif" };
                return match code.strip_prefix(word) {
                    Some(cond) => Step::If {
                        cond: cond.trim().to_string(),
                    },
                    None => fallback(),
                };
            }
            Kind::While => {
                return match code.strip_prefix("while") {
                    Some(cond) => Step::While {
                        cond: cond.trim().to_string(),
                    },
                    None => fallback(),
                };
            }
            Kind::For => {
                let Some((var, iterable)) = for_parts(code) else {
                    return fallback();
                };
                if let Some(args) = range_args(iterable) {
                    return match args.as_slice() {
                        [end] => Step::Count {
                            var: var.to_string(),
                            from: "0".into(),
                            to: crate::label::minus_one(end),
                        },
                        [start, end] => Step::Count {
                            var: var.to_string(),
                            from: (*start).to_string(),
                            to: crate::label::minus_one(end),
                        },
                        _ => Step::Each {
                            var: var.to_string(),
                            items: iterable.to_string(),
                        },
                    };
                }
                return Step::Each {
                    var: var.to_string(),
                    items: iterable.to_string(),
                };
            }
            Kind::Simple => {}
            _ => return fallback(),
        }
        if let Some(InputShape {
            targets,
            question,
            number,
        }) = input_shape(code)
        {
            let question = match question {
                None => Some(String::new()),
                Some(q) => unquote(&q),
            };
            if let Some(question) = question
                && (targets.is_empty() || is_targets(&targets))
            {
                return Step::Input {
                    var: targets,
                    question,
                    number,
                };
            }
            return fallback();
        }
        if let Some(args) = call_args(code, "print") {
            let parts: Vec<&str> = split_top(args, ',').into_iter().map(str::trim).collect();
            return match parts.as_slice() {
                [""] => Step::Output {
                    words: String::new(),
                    value: String::new(),
                },
                [one] => match unquote(one) {
                    Some(words) => Step::Output {
                        words,
                        value: String::new(),
                    },
                    None if !one.contains('=') => Step::Output {
                        words: String::new(),
                        value: (*one).to_string(),
                    },
                    None => fallback(),
                },
                [first, second] if !second.contains('=') => match unquote(first) {
                    Some(words) if unquote(second).is_none() => Step::Output {
                        words,
                        value: (*second).to_string(),
                    },
                    _ => fallback(),
                },
                _ => fallback(),
            };
        }
        if let Some((at, "")) = assignment(code) {
            let var = code[..at].trim();
            if is_name(var) {
                return Step::Assign {
                    var: var.to_string(),
                    value: code[at + 1..].trim().to_string(),
                };
            }
        }
        fallback()
    }

    /// The lines a new step writes, without the base indentation: a block
    /// gets `pass` in its body, to be replaced by its first step.
    fn lines(&self, unit: &str) -> Vec<String> {
        if let Step::Lines { lines } = self {
            // Four spaces per level, written in the file's own unit.
            return lines
                .iter()
                .map(|line| {
                    let body = line.trim_start_matches(' ');
                    let level = (line.len() - body.len()) / 4;
                    format!("{}{body}", unit.repeat(level))
                })
                .collect();
        }
        if self.is_block() {
            vec![format!("{}:", self.code()), format!("{unit}pass")]
        } else {
            vec![self.code()]
        }
    }
}

/// Adds `step` at `slot`.
pub fn insert(source: &str, slot: &Slot, step: &Step, unit: &str) -> TextEdit {
    let starts = line_starts(source);
    let total = source.chars().count();
    let mut text = String::new();
    let mut line = slot.line;
    if let Some(indent) = &slot.open_else {
        text.push_str(indent);
        text.push_str("else:\n");
        line += 1;
    }
    for l in step.lines(unit) {
        text.push_str(&slot.indent);
        text.push_str(&l);
        text.push('\n');
    }
    if slot.replace {
        let start = starts[slot.line.min(starts.len() - 1)];
        let end = line_end_with_newline(&starts, total, slot.line);
        return TextEdit {
            start,
            end,
            text: if end == total && !source.ends_with('\n') {
                text.trim_end_matches('\n').to_string()
            } else {
                text
            },
            line,
        };
    }
    // The `else:` written first, if any, comes before the step.
    let else_line = line - slot.line;
    let (start, mut first) = if slot.line < starts.len() {
        (starts[slot.line], slot.line)
    } else {
        // After the end (an empty file's slot is on line 1): the new code
        // goes on the last line, which is empty.
        (total, starts.len() - 1)
    };
    if start == total && !source.is_empty() && !source.ends_with('\n') {
        text.insert(0, '\n');
        // The new code starts on the line after the last.
        first = starts.len();
    }
    line = first + else_line;
    TextEdit {
        start,
        end: start,
        text,
        line,
    }
}

/// Writes `step` in place of the statement (or, for a block, its header).
pub fn replace(source: &str, target: &Target, step: &Step) -> TextEdit {
    let starts = line_starts(source);
    let total = source.chars().count();
    let mut code = step.code();
    if target.kind == Kind::Elif
        && let Some(cond) = code.strip_prefix("if ")
    {
        code = format!("elif {cond}");
    }
    if target.kind.is_compound() {
        code.push(':');
    }
    let start = starts[target.first];
    let end = line_end(&starts, total, source, target.last);
    TextEdit {
        start,
        end,
        text: format!("{}{code}", target.indent),
        line: target.first,
    }
}

/// Removes the statement with everything under it. A block left empty
/// gets `pass`, so the code stays valid.
pub fn delete(source: &str, target: &Target) -> TextEdit {
    let starts = line_starts(source);
    let total = source.chars().count();
    let start = starts[target.first];
    let end = line_end_with_newline(&starts, total, target.end);
    if target.alone && !target.indent.is_empty() {
        let newline = if end == total && !source.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        return TextEdit {
            start,
            end,
            text: format!("{}pass{newline}", target.indent),
            line: target.first,
        };
    }
    // The last lines of a file without a final newline: take the newline
    // before them instead.
    let start = if end == total && !source.ends_with('\n') && start > 0 {
        start - 1
    } else {
        start
    };
    TextEdit {
        start,
        end,
        text: String::new(),
        line: target.first.saturating_sub(usize::from(
            end == total && target.first > 0 && !source.ends_with('\n'),
        )),
    }
}

/// The character position where each line starts.
fn line_starts(source: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, c) in source.chars().enumerate() {
        if c == '\n' {
            starts.push(i + 1);
        }
    }
    starts
}

/// The end of `line`'s text (before its newline).
fn line_end(starts: &[usize], total: usize, source: &str, line: usize) -> usize {
    match starts.get(line + 1) {
        Some(next) => {
            // Keep a `\r` of a Windows line ending.
            let end = next - 1;
            let before: Option<char> = source.chars().nth(end.saturating_sub(1));
            if end > starts[line] && before == Some('\r') {
                end - 1
            } else {
                end
            }
        }
        None => total,
    }
}

/// The start of the line after `line` (its end, newline included).
fn line_end_with_newline(starts: &[usize], total: usize, line: usize) -> usize {
    starts.get(line + 1).copied().unwrap_or(total)
}

fn byte_of(source: &str, chars: usize) -> usize {
    source
        .char_indices()
        .nth(chars)
        .map_or(source.len(), |(i, _)| i)
}

/// `"..."` with `\` and `"` escaped.
fn quote(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// The text of a plain string literal (`"abc"`, `'abc'`), `None` for
/// anything else (f-strings, escapes, expressions).
fn unquote(literal: &str) -> Option<String> {
    let literal = literal.trim();
    let parts = segments(literal);
    if parts.len() != 1 || !parts[0].0 {
        return None;
    }
    let quote = literal.chars().next()?;
    if !matches!(quote, '"' | '\'') || literal.len() < 2 || !literal.ends_with(quote) {
        return None;
    }
    let inner = &literal[1..literal.len() - 1];
    if inner.contains('\\') || inner.starts_with(quote) {
        return None;
    }
    Some(inner.to_string())
}

/// One name or several separated by commas (`a, b`).
fn is_targets(text: &str) -> bool {
    text.split(',').all(|part| is_name(part.trim()))
}

/// Brackets closed in order and no string left open.
/// The two slips a beginner makes in a condition, outside strings: one
/// `=` for "is equal", and the Turkish `ve`, `veya` or `değil` for
/// `and`, `or` or `not`.
fn condition(text: &str, field: Field) -> Result<(), Invalid> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut single = false;
    walk(text, |i, c, depth| {
        if c == '=' && depth == 0 {
            let at = chars.iter().position(|&(j, _)| j == i).unwrap_or(0);
            let before = at.checked_sub(1).map(|k| chars[k].1);
            let after = chars.get(at + 1).map(|&(_, c)| c);
            if !matches!(before, Some('=' | '!' | '<' | '>' | ':')) && after != Some('=') {
                single = true;
                return false;
            }
        }
        true
    });
    if single {
        return Err(Invalid::SingleEquals(field));
    }
    for (is_string, piece) in segments(text) {
        if is_string {
            continue;
        }
        for word in piece.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            let (turkish, python) = match word {
                "ve" => ("ve", "and"),
                "veya" => ("veya", "or"),
                "değil" => ("değil", "not"),
                _ => continue,
            };
            return Err(Invalid::TurkishWord(field, turkish, python));
        }
    }
    Ok(())
}

fn balanced(text: &str) -> bool {
    let mut stack = Vec::new();
    let mut ok = true;
    walk(text, |_, c, _| {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let open = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                if stack.pop() != Some(open) {
                    ok = false;
                    return false;
                }
            }
            _ => {}
        }
        true
    });
    // An open string runs to the end: the segment reader sees it as one
    // string that never closes.
    let strings_closed = segments(text).iter().all(|(is_string, s)| {
        if !is_string {
            return true;
        }
        let body = s.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let q = body.chars().next().unwrap_or('"');
        let triple = body.starts_with(&q.to_string().repeat(3));
        if triple {
            body.len() >= 6 && body.ends_with(&q.to_string().repeat(3))
        } else {
            body.len() >= 2 && body.ends_with(q) && !body.ends_with(&format!("\\{q}"))
        }
    });
    ok && stack.is_empty() && strings_closed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::{Chart, Role, chart};

    fn slots(chart: &Chart) -> &[Slot] {
        &chart.diagrams[0].slots
    }

    fn node(chart: &Chart, role: Role) -> Target {
        chart.diagrams[0]
            .nodes
            .iter()
            .find(|n| n.role == role)
            .and_then(|n| n.target.clone())
            .expect("node")
    }

    #[test]
    fn the_first_step_of_an_empty_file_is_on_its_first_line() {
        let chart = chart("");
        let step = Step::Code {
            line: "x = 1".into(),
        };
        let edit = insert("", &slots(&chart)[0], &step, "    ");
        assert_eq!((edit.apply(""), edit.line), ("x = 1\n".to_string(), 0));
        // After code without a final newline: on the next line.
        let chart = chart_of("a = 0");
        let edit = insert("a = 0", slots(&chart).last().unwrap(), &step, "    ");
        assert_eq!(
            (edit.apply("a = 0"), edit.line),
            ("a = 0\nx = 1\n".to_string(), 1)
        );
    }

    fn chart_of(source: &str) -> Chart {
        chart(source)
    }

    #[test]
    fn a_template_goes_in_with_the_files_own_indentation() {
        let source = "if x:\n\tpass\n";
        let chart = chart(source);
        // The `pass` in the body: the template replaces it.
        let slot = slots(&chart)
            .iter()
            .find(|s| s.replace)
            .expect("the body's slot");
        let template = Step::Lines {
            lines: vec![
                "i = 1".into(),
                "while i <= 3:".into(),
                "    print(i)".into(),
                "    i = i + 1".into(),
            ],
        };
        let edit = insert(source, slot, &template, &chart.indent_unit);
        assert_eq!(
            edit.apply(source),
            "if x:\n\ti = 1\n\twhile i <= 3:\n\t\tprint(i)\n\t\ti = i + 1\n"
        );
        assert_eq!(edit.line, 1);
    }

    #[test]
    fn steps_write_python() {
        let input = Step::Input {
            var: "sayi".into(),
            question: "Bir sayı yaz: ".into(),
            number: Some(NumberKind::Int),
        };
        assert_eq!(input.code(), "sayi = int(input(\"Bir sayı yaz: \"))");
        let output = Step::Output {
            words: "Toplam:".into(),
            value: "toplam".into(),
        };
        assert_eq!(output.code(), "print(\"Toplam:\", toplam)");
        let count = Step::Count {
            var: "i".into(),
            from: "1".into(),
            to: "n".into(),
        };
        assert_eq!(count.code(), "for i in range(1, n + 1)");
        let count = Step::Count {
            var: "i".into(),
            from: "0".into(),
            to: "9".into(),
        };
        assert_eq!(count.code(), "for i in range(10)");
        let quoted = Step::Output {
            words: "Adı \"Ali\"".into(),
            value: String::new(),
        };
        assert_eq!(quoted.code(), "print(\"Adı \\\"Ali\\\"\")");
    }

    #[test]
    fn steps_read_back_what_they_write() {
        let steps = [
            (
                Step::Input {
                    var: "ad".into(),
                    question: "Adın? ".into(),
                    number: None,
                },
                Kind::Simple,
            ),
            (
                Step::Input {
                    var: "x".into(),
                    question: String::new(),
                    number: Some(NumberKind::Float),
                },
                Kind::Simple,
            ),
            (
                Step::Output {
                    words: "Merhaba".into(),
                    value: "ad".into(),
                },
                Kind::Simple,
            ),
            (
                Step::Output {
                    words: String::new(),
                    value: "toplam / n".into(),
                },
                Kind::Simple,
            ),
            (
                Step::Assign {
                    var: "toplam".into(),
                    value: "toplam + i".into(),
                },
                Kind::Simple,
            ),
            (
                Step::If {
                    cond: "not >= 50".into(),
                },
                Kind::If,
            ),
            (
                Step::While {
                    cond: "tahmin != sayi".into(),
                },
                Kind::While,
            ),
            (
                Step::Count {
                    var: "i".into(),
                    from: "1".into(),
                    to: "10".into(),
                },
                Kind::For,
            ),
            (
                Step::Each {
                    var: "harf".into(),
                    items: "kelime".into(),
                },
                Kind::For,
            ),
            (
                Step::Code {
                    line: "liste.append(3)".into(),
                },
                Kind::Simple,
            ),
        ];
        for (step, kind) in steps {
            assert_eq!(Step::read(&step.code(), kind), step, "{}", step.code());
        }
    }

    #[test]
    fn forms_are_checked() {
        let bad = Step::Assign {
            var: "2x".into(),
            value: "1".into(),
        };
        assert_eq!(bad.check(), Err(Invalid::Name(Field::Var)));
        let bad = Step::If {
            cond: "(a > b".into(),
        };
        assert_eq!(bad.check(), Err(Invalid::Unbalanced(Field::Cond)));
        let bad = Step::If {
            cond: "sayi = 0".into(),
        };
        assert_eq!(bad.check(), Err(Invalid::SingleEquals(Field::Cond)));
        let bad = Step::While {
            cond: "sayi > 0 ve sayi < 10".into(),
        };
        assert_eq!(
            bad.check(),
            Err(Invalid::TurkishWord(Field::Cond, "ve", "and"))
        );
        // Comparisons, a keyword inside brackets and Turkish in a text
        // are all fine.
        for cond in [
            "sayi == 0",
            "a != b and a <= b or a >= c",
            "max(a, key=len) > 0",
            "ad == 've veya değil = '",
            "vergi > 0",
            "n := len(liste)",
        ] {
            let ok = Step::If { cond: cond.into() };
            assert_eq!(ok.check(), Ok(()), "{cond}");
        }
        let bad = Step::Output {
            words: String::new(),
            value: "'yarım".into(),
        };
        assert_eq!(bad.check(), Err(Invalid::Unbalanced(Field::Value)));
        let ok = Step::Assign {
            var: "öğrenci_sayısı".into(),
            value: "len(liste)".into(),
        };
        assert_eq!(ok.check(), Ok(()));
    }

    #[test]
    fn adds_steps_on_arrows() {
        let source = "ad = input()\nprint(ad)\n";
        let c = chart(source);
        // Between the two steps.
        let step = Step::Assign {
            var: "ad".into(),
            value: "ad.upper()".into(),
        };
        let edit = insert(source, &slots(&c)[1], &step, &c.indent_unit);
        assert_eq!(
            edit.apply(source),
            "ad = input()\nad = ad.upper()\nprint(ad)\n"
        );
        assert_eq!(edit.line, 1);
        // After the last, in a file without a final newline.
        let source = "print(1)";
        let c = chart(source);
        let edit = insert(source, slots(&c).last().unwrap(), &step, &c.indent_unit);
        assert_eq!(edit.apply(source), "print(1)\nad = ad.upper()\n");
        assert_eq!(edit.line, 1);
        // Into an empty program.
        let c = chart("");
        let edit = insert(
            "",
            &slots(&c)[0],
            &Step::If {
                cond: "x > 0".into(),
            },
            &c.indent_unit,
        );
        assert_eq!(edit.apply(""), "if x > 0:\n    pass\n");
    }

    #[test]
    fn a_new_step_replaces_pass_and_opens_else() {
        let source = "if x > 0:\n\tpass\nprint(x)\n";
        let c = chart(source);
        let step = Step::Output {
            words: "pozitif".into(),
            value: String::new(),
        };
        // Slots: before the if, the Evet branch (pass), the Hayır branch, after.
        let yes = slots(&c).iter().find(|s| s.replace).unwrap();
        let edit = insert(source, yes, &step, &c.indent_unit);
        assert_eq!(
            edit.apply(source),
            "if x > 0:\n\tprint(\"pozitif\")\nprint(x)\n"
        );
        let no = slots(&c).iter().find(|s| s.open_else.is_some()).unwrap();
        let edit = insert(source, no, &step, &c.indent_unit);
        assert_eq!(
            edit.apply(source),
            "if x > 0:\n\tpass\nelse:\n\tprint(\"pozitif\")\nprint(x)\n"
        );
        assert_eq!(edit.line, 3);
    }

    #[test]
    fn changes_and_deletes_keep_the_code_valid() {
        let source = "for i in range(3):\n    if i == 1:  # bir\n        print(i)\n    elif i == 2:\n        print('iki')\nprint('son')\n";
        let c = chart(source);
        let elif = node(&c, Role::Elif);
        let edit = replace(
            source,
            &elif,
            &Step::If {
                cond: "i > 1".into(),
            },
        );
        assert!(edit.apply(source).contains("    elif i > 1:\n"));
        let loop_ = node(&c, Role::For);
        let edit = replace(
            source,
            &loop_,
            &Step::Count {
                var: "i".into(),
                from: "1".into(),
                to: "5".into(),
            },
        );
        assert!(
            edit.apply(source)
                .starts_with("for i in range(1, 6):\n    if i == 1:")
        );
        // The `if` is alone in the loop: deleting it leaves `pass`.
        let if_ = node(&c, Role::If);
        let edit = delete(source, &if_);
        assert_eq!(
            edit.apply(source),
            "for i in range(3):\n    pass\nprint('son')\n"
        );
        // Deleting the last line of a file without a final newline.
        let source = "a = 1\nb = 2";
        let c = chart(source);
        let b = c.diagrams[0]
            .nodes
            .iter()
            .rev()
            .find_map(|n| n.target.clone())
            .unwrap();
        let edit = delete(source, &b);
        assert_eq!(edit.apply(source), "a = 1");
    }

    #[test]
    fn windows_line_endings_are_kept() {
        let source = "a = 1\r\nb = 2\r\n";
        let c = chart(source);
        let a = c.diagrams[0]
            .nodes
            .iter()
            .find_map(|n| n.target.clone())
            .unwrap();
        let edit = replace(
            source,
            &a,
            &Step::Assign {
                var: "a".into(),
                value: "3".into(),
            },
        );
        assert_eq!(edit.apply(source), "a = 3\r\nb = 2\r\n");
    }
}
