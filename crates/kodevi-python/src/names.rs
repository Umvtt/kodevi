//! The names a program defines, for Kod önerileri: variables, functions
//! with their parameters, imported modules, and what a class keeps in
//! `self`.
//!
//! It reads line by line and never fails: while a student types, the
//! program is broken most of the time. It is a guess that is right for
//! ordinary programs, not a Python parser.

use std::borrow::Cow;
use std::ops::Range;

use crate::highlight::{LineState, TokenKind, highlight_line};

/// What a name stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameKind {
    Variable,
    /// With its parameters as written: `en, boy`.
    Function(String),
    Class,
    /// The module it stands for: `random` for both `random` and `import
    /// random as r`.
    Module(String),
    /// Something taken out of a module: `from math import sqrt`.
    Member(String),
    /// Kept in an object: `self.ad`.
    Attribute,
    /// A method of the student's own class, with its parameters.
    Method(String),
}

/// What kind of value a name holds, as far as one line tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Text,
    List,
    Dict,
    Set,
    Number,
    Turtle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub name: String,
    pub kind: NameKind,
    pub value: Option<Value>,
    /// The line (from 0) that defines it.
    pub line: usize,
    /// The lines that can use it; `None` is the whole program.
    pub scope: Option<Range<usize>>,
}

/// A line with its strings turned into `"` and its comment cut off, byte
/// for byte, so brackets and `=` in texts do not count.
pub fn masked(line: &str, state: LineState) -> (Cow<'_, str>, LineState) {
    // Most lines have no text and no comment, and stay as they are.
    if state == LineState::Normal && !line.bytes().any(|b| matches!(b, b'"' | b'\'' | b'#')) {
        return (Cow::Borrowed(line), state);
    }
    let (tokens, next) = highlight_line(line, state);
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    for token in tokens {
        out.push_str(&line[at..token.start]);
        match token.kind {
            TokenKind::Comment => {
                at = line.len();
                break;
            }
            TokenKind::String => out.extend(std::iter::repeat_n('"', token.end - token.start)),
            _ => out.push_str(&line[token.start..token.end]),
        }
        at = token.end;
    }
    out.push_str(&line[at..]);
    (Cow::Owned(out), next)
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `text` is one whole name.
pub fn is_name(text: &str) -> bool {
    text.chars().next().is_some_and(|c| !c.is_ascii_digit()) && text.chars().all(word_char)
}

fn first_word(code: &str) -> &str {
    let end = code.find(|c| !word_char(c)).unwrap_or(code.len());
    &code[..end]
}

/// What a (masked) piece of code gives, when it is easy to tell.
pub fn value_of(code: &str) -> Option<Value> {
    let code = code.trim();
    let last_method = code
        .strip_suffix(')')
        .and_then(|c| c.rfind('(').map(|open| &c[..open]))
        .and_then(|c| c.rfind('.').map(|dot| &c[dot + 1..]));
    match last_method {
        Some("split" | "splitlines" | "copy") => return Some(Value::List),
        Some("strip" | "upper" | "lower" | "title" | "capitalize" | "replace" | "join") => {
            return Some(Value::Text);
        }
        Some("Turtle" | "Screen") => return Some(Value::Turtle),
        _ => {}
    }
    let start = code.chars().next()?;
    Some(match start {
        '"' => Value::Text,
        '[' => Value::List,
        '{' if code.contains(':') || code.trim_end_matches('}').trim() == "{" => Value::Dict,
        '{' => Value::Set,
        '0'..='9' => Value::Number,
        '-' => return value_of(&code[1..]).filter(|v| *v == Value::Number),
        _ => {
            let word = first_word(code);
            if !code[word.len()..].starts_with('(') {
                return None;
            }
            match word {
                "input" | "str" | "chr" => Value::Text,
                "list" | "sorted" => Value::List,
                "dict" => Value::Dict,
                "set" => Value::Set,
                "int" | "float" | "len" | "round" | "sum" | "abs" | "ord" => Value::Number,
                "Turtle" => Value::Turtle,
                _ => return None,
            }
        }
    })
}

/// The places of `=` that assign: outside brackets, and not part of `==`,
/// `<=`, `+=` and the like.
fn assignments(code: &str) -> Vec<usize> {
    let bytes = code.as_bytes();
    let mut depth = 0i32;
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b'=' if bytes.get(i + 1) == Some(&b'=') => i += 1,
            b'=' if depth <= 0 && (i == 0 || !b"=!<>+-*/%&|^:@".contains(&bytes[i - 1])) => {
                found.push(i);
            }
            _ => {}
        }
        i += 1;
    }
    found
}

/// The parameters of a `def` line, as written between the brackets.
fn parameters(code: &str) -> &str {
    let Some(open) = code.find('(') else {
        return "";
    };
    let inner = &code[open + 1..];
    let mut depth = 0;
    for (i, c) in inner.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' if depth == 0 => return &inner[..i],
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    inner
}

/// A block whose names stay inside it.
struct Block {
    indent: usize,
    class: bool,
    /// Where its own names start in the list, and its first line.
    names: usize,
    line: usize,
}

#[derive(Default)]
struct Scan {
    names: Vec<Name>,
    blocks: Vec<Block>,
    /// Only names this line can use are kept.
    at: Option<usize>,
}

impl Scan {
    fn add(&mut self, name: &str, kind: NameKind, value: Option<Value>, line: usize) {
        if is_name(name) {
            self.names.push(Name {
                name: name.to_string(),
                kind,
                value,
                line,
                scope: None,
            });
        }
    }

    /// Closes the blocks a line indented by `indent` is no longer in.
    fn close(&mut self, indent: usize, line: usize) {
        while let Some(block) = self.blocks.pop_if(|b| indent <= b.indent) {
            if block.class {
                continue;
            }
            let everywhere =
                |name: &Name| matches!(name.kind, NameKind::Attribute | NameKind::Method(_));
            if self.at.is_some_and(|at| !(block.line..line).contains(&at)) {
                let mut own = self.names.split_off(block.names);
                own.retain(everywhere);
                self.names.append(&mut own);
                continue;
            }
            for name in &mut self.names[block.names..] {
                if name.scope.is_none() && !everywhere(name) {
                    name.scope = Some(block.line..line);
                }
            }
        }
    }

    fn line(&mut self, code: &str, number: usize) {
        let indent = code.len() - code.trim_start().len();
        let code = code.trim();
        if code.is_empty() {
            return;
        }
        self.close(indent, number);
        let word = first_word(code);
        let rest = code[word.len()..].trim_start();
        match word {
            "def" => {
                let name = first_word(rest);
                let list = parameters(rest);
                let in_class = self.blocks.last().is_some_and(|b| b.class);
                let kind = if in_class {
                    let own = list.trim_start().strip_prefix("self").unwrap_or(list);
                    NameKind::Method(own.trim_start_matches([',', ' ']).trim().to_string())
                } else {
                    NameKind::Function(list.trim().to_string())
                };
                self.add(name, kind, None, number);
                self.blocks.push(Block {
                    indent,
                    class: false,
                    names: self.names.len(),
                    line: number,
                });
                for part in list.split(',') {
                    let part = part.trim().trim_start_matches('*');
                    self.add(first_word(part), NameKind::Variable, None, number);
                }
            }
            "class" => {
                self.add(first_word(rest), NameKind::Class, None, number);
                self.blocks.push(Block {
                    indent,
                    class: true,
                    names: self.names.len(),
                    line: number,
                });
            }
            "for" => {
                let targets = rest.split(" in ").next().unwrap_or(rest);
                for part in targets.split(',') {
                    let part = part.trim_matches(|c| c == ' ' || c == '(' || c == ')');
                    self.add(part, NameKind::Variable, None, number);
                }
            }
            "import" => {
                for part in rest.split(',') {
                    let (module, name) = match part.split_once(" as ") {
                        Some((module, name)) => (module.trim(), name.trim()),
                        None => (part.trim(), part.trim()),
                    };
                    self.add(name, NameKind::Module(module.to_string()), None, number);
                }
            }
            "from" => {
                let Some((module, list)) = rest.split_once(" import ") else {
                    return;
                };
                for part in list.split(',') {
                    let part = part.trim_matches(|c| c == ' ' || c == '(' || c == ')');
                    let name = part
                        .split_once(" as ")
                        .map_or(part, |(_, name)| name.trim());
                    let kind = NameKind::Member(module.trim().to_string());
                    self.add(name, kind, None, number);
                }
            }
            "with" | "except" => {
                if let Some((_, name)) = rest.rsplit_once(" as ") {
                    self.add(first_word(name.trim()), NameKind::Variable, None, number);
                }
            }
            "if" | "elif" | "while" | "return" | "print" | "else" | "assert" | "global" => {}
            _ => self.assignment(code, number),
        }
    }

    fn assignment(&mut self, code: &str, number: usize) {
        let signs = assignments(code);
        let Some(&last) = signs.last() else { return };
        let value = value_of(&code[last + 1..]);
        let mut start = 0;
        for sign in signs {
            let targets = &code[start..sign];
            let several = targets.contains(',');
            for target in targets.split(',') {
                // `x: int = 5` names x.
                let target = target.split(':').next().unwrap_or(target);
                let target =
                    target.trim_matches(|c| matches!(c, ' ' | '(' | ')' | '[' | ']' | '*'));
                let value = value.filter(|_| !several);
                match target.strip_prefix("self.") {
                    Some(name) => self.add(name, NameKind::Attribute, value, number),
                    None => self.add(target, NameKind::Variable, value, number),
                }
            }
            start = sign + 1;
        }
    }
}

/// Every name the program defines, in the order it defines them. With `at`,
/// only those that line can use, without the ones it makes itself: it is
/// being typed.
pub fn names<'a>(lines: impl Iterator<Item = Cow<'a, str>>, at: Option<usize>) -> Vec<Name> {
    let mut scan = Scan {
        at,
        ..Scan::default()
    };
    let mut state = LineState::Normal;
    let mut count = 0;
    for (number, line) in lines.enumerate() {
        let inside_text = state != LineState::Normal;
        let line = line.trim_end_matches(['\n', '\r']);
        let (code, next) = masked(line, state);
        state = next;
        count = number + 1;
        if inside_text {
            continue;
        }
        if at == Some(number) {
            // An empty line belongs to the block its spaces reach into.
            scan.close(code.len() - code.trim_start().len(), number);
        } else {
            scan.line(&code, number);
        }
    }
    scan.close(0, count + 1);
    scan.names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(code: &str) -> Vec<Name> {
        names(code.lines().map(Cow::from), None)
    }

    fn visible(code: &str, line: usize) -> Vec<String> {
        of(code)
            .into_iter()
            .filter(|n| n.scope.as_ref().is_none_or(|s| s.contains(&line)))
            .map(|n| n.name)
            .collect()
    }

    #[test]
    fn it_finds_what_a_student_defines() {
        let code = "import random as r\nfrom math import sqrt, pi\nadlar = []\na, b = 1, 2\n\
                    x = y = \"a = b\"\nfor i in range(3):\n    toplam = i\nif a == b:\n    pass\n\
                    print(\"z = 1\", end=\"\")  # q = 5\nwith open(\"a\") as dosya:\n    pass\n";
        let found: Vec<String> = of(code).into_iter().map(|n| n.name).collect();
        assert_eq!(
            found,
            [
                "r", "sqrt", "pi", "adlar", "a", "b", "x", "y", "i", "toplam", "dosya"
            ]
        );
        assert_eq!(of(code)[0].kind, NameKind::Module("random".into()));
        assert_eq!(of(code)[3].value, Some(Value::List));
    }

    #[test]
    fn a_functions_names_stay_inside_it() {
        let code = "def alan(en, boy=2):\n    sonuc = en * boy\n    return sonuc\n\nkenar = 5\n";
        assert_eq!(visible(code, 1), ["alan", "en", "boy", "sonuc", "kenar"]);
        assert_eq!(visible(code, 4), ["alan", "kenar"]);
        assert_eq!(of(code)[0].kind, NameKind::Function("en, boy=2".into()));
        // The last function of a file reaches its end.
        let last = "def f(a):\n    b = a\n    ";
        assert_eq!(visible(last, 2), ["f", "a", "b"]);
    }

    #[test]
    fn a_class_keeps_its_attributes() {
        let code = "class Kedi:\n    def __init__(self, ad):\n        self.ad = ad\n\
                    \x20   def miyavla(self):\n        print(self.ad)\n";
        let found = of(code);
        let kind = |name: &str| {
            found
                .iter()
                .find(|n| n.name == name)
                .map(|n| n.kind.clone())
        };
        assert_eq!(kind("Kedi"), Some(NameKind::Class));
        assert_eq!(kind("miyavla"), Some(NameKind::Method(String::new())));
        assert!(
            found
                .iter()
                .any(|n| n.name == "ad" && n.kind == NameKind::Attribute)
        );
    }

    #[test]
    fn a_line_being_typed_gets_only_what_it_can_use() {
        let at = |code: &str, line: usize| -> Vec<String> {
            names(code.lines().map(Cow::from), Some(line))
                .into_iter()
                .map(|n| n.name)
                .collect()
        };
        // Its own word is not a name yet.
        assert_eq!(at("say = 1\nsayi = 2", 0), ["sayi"]);
        let code = "def alan(en):\n    iki = 2\n    x\n\ny\nz = 1";
        assert_eq!(at(code, 2), ["alan", "en", "iki", "z"]);
        assert_eq!(at(code, 4), ["alan", "z"]);
        // The end of the program, inside and after the function.
        assert_eq!(at("def f(a):\n    b = a\n    c", 2), ["f", "a", "b"]);
        assert_eq!(at("def f(a):\n    b = a\nc", 2), ["f"]);
        assert_eq!(at("def f(a):\n    b = a\n    \n", 2), ["f", "a", "b"]);
    }

    #[test]
    fn it_guesses_simple_values() {
        for (code, value) in [
            ("[1, 2]", Some(Value::List)),
            ("\"\"\"\"", Some(Value::Text)),
            ("input(\"\"\")", Some(Value::Text)),
            ("input(\"\").split()", Some(Value::List)),
            ("int(input())", Some(Value::Number)),
            ("{}", Some(Value::Dict)),
            ("{1, 2}", Some(Value::Set)),
            ("turtle.Turtle()", Some(Value::Turtle)),
            ("-5", Some(Value::Number)),
            ("a + b", None),
            ("", None),
        ] {
            assert_eq!(value_of(code), value, "{code}");
        }
    }

    #[test]
    fn broken_and_turkish_code_is_fine() {
        for code in [
            "def", "def (", "for", "import", "x =", "= 5", "class", "ş = 'ğ", "a, = [",
        ] {
            let _ = of(code);
        }
        assert_eq!(of("şehir_adı = 'İzmir'")[0].name, "şehir_adı");
    }
}
