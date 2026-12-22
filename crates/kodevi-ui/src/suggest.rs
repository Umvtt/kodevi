//! Kod önerileri: what the word being typed may become, with one Turkish
//! line on what each does (D-166).
//!
//! Suggestions come from Python Rehberi, a fixed list of module members
//! (`oneriler.toml`) and the names the student's own program defines.
//! Nothing is run, and nothing leaves the computer.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::OnceLock;

use kodevi_i18n::{fold_loose, t};
use kodevi_python::highlight::{LineState, TokenKind, highlight_line};
use kodevi_python::names::{Name, NameKind, Value, masked, value_of};
use serde::Deserialize;

use crate::guide;

const DATA: &str = include_str!("../oneriler.toml");

/// How many suggestions the list shows at once.
pub const VISIBLE: usize = 6;
/// How many it holds; ↓ reaches the rest.
const MOST: usize = 30;
/// Letters typed before the list opens by itself.
const LETTERS: usize = 2;
/// Letters of a Turkish word ("yaz" for `print`) before it counts.
const TURKISH_LETTERS: usize = 3;

/// The words a beginner uses most, in this order.
const COMMON: [&str; 20] = [
    "print", "input", "int", "if", "else", "elif", "for", "range", "while", "len", "str", "float",
    "import", "def", "return", "True", "False", "in", "and", "not",
];

/// Keywords that finish their line, and what they are finished with.
const ENDINGS: [(&str, &str); 3] = [("else", ":"), ("try", ":"), ("finally", ":")];
/// Keywords that can stand alone.
const ALONE: [&str; 7] = [
    "break", "continue", "pass", "True", "False", "None", "return",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Keyword,
    Function,
    Module,
    /// A method after a dot.
    Method,
    /// A kind of error, after `except`.
    Error,
    /// The student's own.
    OwnVariable,
    OwnFunction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    /// How it is written: `range(başlangıç, bitiş, adım)`.
    pub usage: String,
    pub about: String,
    /// The Turkish word it was found by: "yazdır".
    pub turkish: Option<String>,
    /// What comes after the name when it is picked, and how many
    /// characters of that end up after the cursor.
    pub tail: &'static str,
    pub back: usize,
}

/// What is typed on a line, around the cursor.
#[derive(Debug, Clone, Copy)]
pub struct Around<'a> {
    pub before: &'a str,
    pub after: &'a str,
    pub state: LineState,
    /// A line of the program, not a field of a flowchart form.
    pub program: bool,
}

/// How suggestions are made.
#[derive(Debug, Clone, Copy)]
pub struct Options<'a> {
    /// The cursor's line (from 0), for names that stay in a function.
    pub line: usize,
    /// Names picked lately, newest first.
    pub recent: &'a [String],
    pub auto_close: bool,
    /// Asked for with Ctrl+Space: one letter, or none, is enough.
    pub forced: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub items: Vec<Item>,
    /// The part of the word already typed, which a pick replaces.
    pub typed: String,
    /// What is typed is already a whole word that can end a line, so Enter
    /// means a new line.
    pub whole: bool,
}

// ---- The lists -----------------------------------------------------------

#[derive(Deserialize)]
struct Data {
    modul: BTreeMap<String, Vec<(String, String)>>,
    deger: BTreeMap<String, Vec<(String, String)>>,
    hata: BTreeMap<String, Vec<(String, String)>>,
}

struct Lists {
    modules: BTreeMap<String, Vec<Item>>,
    text: Vec<Item>,
    list: Vec<Item>,
    dict: Vec<Item>,
    set: Vec<Item>,
    errors: Vec<Item>,
    /// Keywords and built-in functions, with their Turkish words.
    words: Vec<(Item, Vec<String>)>,
}

/// The name at the start of `sqrt(sayı)`.
fn head(usage: &str) -> &str {
    usage.split('(').next().unwrap_or(usage)
}

/// The brackets a name written like `usage` is given.
fn brackets(usage: &str) -> (&'static str, usize) {
    match usage.find('(') {
        None => ("", 0),
        Some(open) if usage[open..].starts_with("()") => ("()", 0),
        Some(_) => ("()", 1),
    }
}

fn member(usage: &str, about: &str, owner: &str, kind: Kind) -> Item {
    let (tail, back) = brackets(usage);
    Item {
        name: head(usage).to_string(),
        kind,
        usage: if owner.is_empty() {
            usage.to_string()
        } else {
            format!("{owner}.{usage}")
        },
        about: about.to_string(),
        turkish: None,
        tail,
        back,
    }
}

fn lists() -> &'static Lists {
    static LISTS: OnceLock<Lists> = OnceLock::new();
    LISTS.get_or_init(|| {
        let data = toml::from_str::<Data>(DATA).unwrap_or(Data {
            modul: BTreeMap::new(),
            deger: BTreeMap::new(),
            hata: BTreeMap::new(),
        });
        // Rehber's methods of one kind of value, then the extra ones.
        let methods = |kind: &str, owner: &str, extra: &str| {
            let mut items: Vec<Item> = guide::entries()
                .iter()
                .filter(|e| e.tur == kind)
                .map(|e| {
                    let (tail, back) = brackets(&e.kullanim[e.kullanim.rfind('.').unwrap_or(0)..]);
                    Item {
                        name: e.ad.clone(),
                        kind: Kind::Method,
                        usage: e.kullanim.clone(),
                        about: e.ozet.clone(),
                        turkish: None,
                        tail,
                        back,
                    }
                })
                .collect();
            for (usage, about) in data.deger.get(extra).into_iter().flatten() {
                items.push(member(usage, about, owner, Kind::Method));
            }
            items
        };
        let words = guide::entries()
            .iter()
            .filter_map(|e| {
                let (kind, tail, back) = match e.tur.as_str() {
                    "anahtar kelime" => {
                        let tail = ENDINGS
                            .iter()
                            .find(|(word, _)| *word == e.ad)
                            .map(|(_, end)| *end)
                            .unwrap_or(if ALONE.contains(&e.ad.as_str()) {
                                ""
                            } else {
                                " "
                            });
                        (Kind::Keyword, tail, 0)
                    }
                    "fonksiyon" | "tür" => (Kind::Function, "()", 1),
                    _ => return None,
                };
                let item = Item {
                    name: e.ad.clone(),
                    kind,
                    usage: e.kullanim.clone(),
                    about: e.ozet.clone(),
                    turkish: None,
                    tail,
                    back,
                };
                Some((item, e.aranan.clone()))
            })
            .collect();
        Lists {
            modules: data
                .modul
                .iter()
                .map(|(module, members)| {
                    let items = members
                        .iter()
                        .map(|(usage, about)| member(usage, about, module, Kind::Method))
                        .collect();
                    (module.clone(), items)
                })
                .collect(),
            text: methods("metin metodu", "metin", "metin"),
            list: methods("liste metodu", "liste", "liste"),
            dict: methods("sözlük metodu", "sozluk", "sozluk"),
            set: methods("küme metodu", "kume", "kume"),
            errors: data
                .hata
                .values()
                .flatten()
                .map(|(name, about)| member(name, about, "", Kind::Error))
                .collect(),
            words,
        }
    })
}

// ---- Where the cursor is -------------------------------------------------

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The bytes of the word that ends at the end of `text`.
fn last_word(text: &str) -> &str {
    let start = text
        .char_indices()
        .rev()
        .take_while(|(_, c)| word_char(*c))
        .last()
        .map_or(text.len(), |(i, _)| i);
    &text[start..]
}

#[derive(Debug, PartialEq, Eq)]
enum Place<'a> {
    /// A word on its own; `first` when it starts the line.
    Word { first: bool },
    /// After a dot: what stands before it.
    Dot(&'a str),
    /// After `import` or `from`: a module.
    Import,
    /// After `from modül import`.
    From(&'a str),
    /// After `except`.
    Except,
}

/// Whether the end of `before` is in a text, a comment or a number.
fn in_text(before: &str, after: &str, state: LineState) -> bool {
    let line = format!("{before}{after}");
    let at = before.len();
    let (tokens, _) = highlight_line(&line, state);
    let Some(token) = tokens.iter().find(|t| t.start < at && at <= t.end) else {
        return state != LineState::Normal && at == 0;
    };
    match token.kind {
        TokenKind::Comment | TokenKind::Number => true,
        // Just after a closing quote is outside the text again.
        TokenKind::String => {
            let text = &line[token.start..token.end];
            let quotes = text.chars().filter(|c| matches!(c, '"' | '\'')).count();
            at < token.end || quotes < 2 || !text.ends_with(['"', '\''])
        }
        _ => false,
    }
}

/// The value that ends just before the dot, such as `adlar` or
/// `input("")`: back to a space or an open bracket outside brackets.
fn owner(code: &str) -> &str {
    let mut depth = 0;
    for (i, c) in code.char_indices().rev() {
        match c {
            ')' | ']' | '}' => depth += 1,
            '(' | '[' | '{' if depth == 0 => return &code[i + 1..],
            '(' | '[' | '{' => depth -= 1,
            ' ' | '=' | ',' | ':' | '+' | '-' | '*' | '/' | '%' | '<' | '>' if depth == 0 => {
                return &code[i + c.len_utf8()..];
            }
            _ => {}
        }
    }
    code
}

/// Where the word that starts after `code` (masked, up to the word) stands,
/// or `None` where a new name is being made up.
fn place(code: &str) -> Option<Place<'_>> {
    if let Some(left) = code.strip_suffix('.') {
        return Some(Place::Dot(owner(left)));
    }
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return Some(Place::Word { first: true });
    }
    let first = trimmed.split(|c| !word_char(c)).next().unwrap_or_default();
    let previous = last_word(trimmed);
    if matches!(previous, "def" | "class" | "as" | "lambda") || matches!(first, "def" | "class") {
        return None;
    }
    if first == "for" && !trimmed.contains(" in ") && !trimmed.ends_with(" in") {
        // `for sayi in`: the second word is `in`.
        if previous == "for" || trimmed.ends_with(',') {
            return None;
        }
    }
    let after_word = previous == first && trimmed.len() == first.len();
    match first {
        "import" if after_word || trimmed.ends_with(',') => return Some(Place::Import),
        "from" if after_word => return Some(Place::Import),
        "from" => {
            if let Some((module, _)) = trimmed["from".len()..].split_once(" import") {
                return Some(Place::From(module.trim()));
            }
        }
        "except" if after_word || trimmed.contains('(') => return Some(Place::Except),
        _ => {}
    }
    Some(Place::Word { first: false })
}

// ---- Making the list -----------------------------------------------------

/// How well a word fits: the best first.
fn fit(name: &str, typed: &str, own: bool) -> Option<u8> {
    let folded = fold_loose(name);
    if folded.starts_with(typed) {
        Some(0)
    } else if own && typed.chars().count() >= TURKISH_LETTERS && folded.contains(typed) {
        // `sayi` finds the student's own `en_buyuk_sayi`.
        Some(1)
    } else {
        None
    }
}

fn own_item(name: &Name) -> Option<Item> {
    let (kind, usage, about, brackets) = match &name.kind {
        NameKind::Variable | NameKind::Attribute => (
            Kind::OwnVariable,
            name.name.clone(),
            t!("oneri.senin-degiskenin"),
            None,
        ),
        NameKind::Function(list) | NameKind::Method(list) => (
            Kind::OwnFunction,
            format!("{}({list})", name.name),
            t!("oneri.senin-fonksiyonun"),
            Some(list.is_empty()),
        ),
        NameKind::Class => (
            Kind::OwnFunction,
            format!("{}()", name.name),
            t!("oneri.senin-sinifin"),
            Some(false),
        ),
        NameKind::Module(module) => (
            Kind::Module,
            format!("{}.", name.name),
            guide::find(module).map_or(t!("oneri.modul"), |i| guide::entries()[i].ozet.as_str()),
            None,
        ),
        NameKind::Member(module) => {
            let known = lists().modules.get(module)?;
            let found = known.iter().find(|i| i.name == name.name)?;
            return Some(Item {
                usage: found
                    .usage
                    .split_once('.')
                    .map_or(found.usage.clone(), |(_, rest)| rest.to_string()),
                ..found.clone()
            });
        }
    };
    let (tail, back) = match brackets {
        None => ("", 0),
        Some(true) => ("()", 0),
        Some(false) => ("()", 1),
    };
    Some(Item {
        name: name.name.clone(),
        kind,
        usage,
        about: about.to_string(),
        turkish: None,
        tail,
        back,
    })
}

fn sees(name: &Name, line: usize) -> bool {
    name.scope.as_ref().is_none_or(|s| s.contains(&line))
}

/// What a dot after `owner` gives: the items, and whether the owner is
/// known (so the list can open right after the dot).
fn after_dot(owner: &str, names: &[Name], line: usize) -> (Vec<Item>, bool) {
    let lists = lists();
    let attributes = || {
        names
            .iter()
            .filter(|n| matches!(n.kind, NameKind::Attribute | NameKind::Method(_)))
            .filter_map(own_item)
            .collect::<Vec<_>>()
    };
    if owner == "self" {
        return (attributes(), true);
    }
    let last = owner.rsplit('.').next().unwrap_or(owner);
    // The latest line that tells what it is.
    let mut known = names
        .iter()
        .rev()
        .filter(|n| n.name == last && sees(n, line))
        .peekable();
    if let Some(module) = known.clone().find_map(|n| match &n.kind {
        NameKind::Module(module) => Some(module.as_str()),
        _ => None,
    }) {
        return (lists.modules.get(module).cloned().unwrap_or_default(), true);
    }
    let own = known.peek().is_some();
    if !own && let Some(members) = lists.modules.get(owner) {
        return (members.clone(), true);
    }
    match known.find_map(|n| n.value).or_else(|| value_of(owner)) {
        Some(Value::Text) => (lists.text.clone(), true),
        Some(Value::List) => (lists.list.clone(), true),
        Some(Value::Dict) => (lists.dict.clone(), true),
        Some(Value::Set) => (lists.set.clone(), true),
        Some(Value::Turtle) => (
            lists.modules.get("turtle").cloned().unwrap_or_default(),
            true,
        ),
        Some(Value::Number) => (Vec::new(), true),
        None => {
            let mut all = attributes();
            for items in [&lists.list, &lists.text, &lists.dict, &lists.set] {
                all.extend(items.iter().cloned());
            }
            (all, false)
        }
    }
}

/// The suggestions at the cursor, best first, or `None` when there are
/// none. `names` gives the names the line can use; it is asked only when
/// they are needed.
pub fn suggest(
    around: Around<'_>,
    options: Options<'_>,
    names: impl FnOnce() -> Rc<Vec<Name>>,
) -> Option<Found> {
    let Around { before, after, .. } = around;
    // In the middle of a word, or typing a number: nothing to finish.
    if after.chars().next().is_some_and(word_char) || in_text(before, after, around.state) {
        return None;
    }
    let typed = last_word(before);
    if typed.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let start = before.len() - typed.len();
    let (code, _) = masked(&before[..start], around.state);
    let place = place(&code)?;
    let count = typed.chars().count();
    let special = !matches!(place, Place::Word { .. } | Place::Dot(_));
    let needed = if options.forced || special || matches!(place, Place::Dot(_)) {
        0
    } else {
        LETTERS
    };
    // After `except ` and `import ` the list waits for one letter, so that
    // `except:` stays a quick thing to type.
    if count < needed || (special && count == 0 && !options.forced) {
        return None;
    }
    let names = names();
    let folded = fold_loose(typed);
    let lists = lists();

    // Rank, then the order they were added in.
    let mut scored: Vec<((u8, u8, usize, usize), Item)> = Vec::new();
    let mut add = |item: Item, fit: u8, group: u8, order: usize| {
        let recent = options
            .recent
            .iter()
            .position(|r| *r == item.name)
            .unwrap_or(usize::MAX);
        scored.push(((fit, group, recent, order), item));
    };
    let mut whole = false;
    match &place {
        Place::Dot(owner) => {
            let (items, known) = after_dot(owner, &names, options.line);
            if count == 0 && !known && !options.forced {
                return None;
            }
            for (order, item) in items.into_iter().enumerate() {
                if let Some(fit) = fit(&item.name, &folded, false) {
                    add(item, fit, 0, order);
                } else if count >= TURKISH_LETTERS
                    && let Some(word) = turkish_word(&item.name, &folded)
                {
                    let turkish = Some(word);
                    add(Item { turkish, ..item }, 2, 0, order);
                }
            }
        }
        Place::Import => {
            for (order, module) in lists.modules.keys().enumerate() {
                if let Some(fit) = fit(module, &folded, false) {
                    let about = guide::find(module)
                        .map_or(t!("oneri.modul"), |i| guide::entries()[i].ozet.as_str());
                    let item = Item {
                        name: module.clone(),
                        kind: Kind::Module,
                        usage: format!("import {module}"),
                        about: about.to_string(),
                        turkish: None,
                        tail: "",
                        back: 0,
                    };
                    add(item, fit, 0, order);
                }
            }
        }
        Place::From(module) => {
            for (order, item) in lists.modules.get(*module).into_iter().flatten().enumerate() {
                if let Some(fit) = fit(&item.name, &folded, false) {
                    // Only its name is imported, without brackets.
                    let item = Item {
                        tail: "",
                        back: 0,
                        ..item.clone()
                    };
                    add(item, fit, 0, order);
                }
            }
        }
        Place::Except => {
            for (order, item) in lists.errors.iter().enumerate() {
                if let Some(fit) = fit(&item.name, &folded, false) {
                    add(item.clone(), fit, 0, order);
                }
            }
        }
        Place::Word { first } => {
            let mut own: Vec<&str> = Vec::new();
            for (order, name) in names.iter().enumerate() {
                let inside = matches!(name.kind, NameKind::Attribute | NameKind::Method(_));
                if inside || !sees(name, options.line) || own.contains(&name.name.as_str()) {
                    continue;
                }
                own.push(&name.name);
                if name.name == typed {
                    whole = true;
                }
                if let Some(fit) = fit(&name.name, &folded, true)
                    && let Some(item) = own_item(name)
                {
                    add(item, fit, 0, order);
                }
            }
            for (order, (item, turkish)) in lists.words.iter().enumerate() {
                if own.contains(&item.name.as_str()) {
                    continue;
                }
                let needs_more = item.kind == Kind::Keyword && item.tail == " ";
                if item.name == typed && !needs_more {
                    whole = true;
                }
                let place = COMMON.iter().position(|c| *c == item.name);
                let (group, order) = place.map_or((2, order), |place| (1, place));
                if let Some(fit) = fit(&item.name, &folded, false) {
                    add(item.clone(), fit, group, order);
                    continue;
                }
                // Turkish words. At the start of a line only those that can
                // start one: a new name such as `toplam` is typed there.
                let starts = item.kind == Kind::Keyword || item.name == "print";
                if *first && !starts {
                    continue;
                }
                let exact = turkish.iter().find(|w| fold_loose(w) == folded);
                let begun = turkish
                    .iter()
                    .find(|w| count >= TURKISH_LETTERS && fold_loose(w).starts_with(&folded));
                if let Some(word) = exact.or(begun) {
                    let fit = if exact.is_some() { 2 } else { 3 };
                    let turkish = Some(word.clone());
                    let item = item.clone();
                    add(Item { turkish, ..item }, fit, group, order);
                }
            }
            // The student's own name, typed in full, is not Turkish for
            // something else.
            if own.contains(&typed) {
                scored.retain(|((fit, ..), _)| *fit < 2);
            }
        }
    }
    scored.sort_by_key(|(rank, _)| *rank);
    let mut items: Vec<Item> = Vec::new();
    for (_, item) in scored {
        // A word that is already there in full, and that a pick would only
        // give a space or a colon, is not worth a line.
        let done = item.name == typed && item.tail != "()";
        if done && item.tail != " " {
            whole = true;
        }
        if !done && !items.iter().any(|i| i.name == item.name) {
            items.push(item);
        }
    }
    items.truncate(MOST);
    for item in &mut items {
        fit_tail(item, after, options.auto_close, around.program);
    }
    (!items.is_empty()).then(|| Found {
        items,
        typed: typed.to_string(),
        whole,
    })
}

/// The Turkish word of a method's Rehber entry that starts with `folded`.
fn turkish_word(name: &str, folded: &str) -> Option<String> {
    let entry = &guide::entries()[guide::find(name)?];
    entry
        .aranan
        .iter()
        .find(|w| fold_loose(w).starts_with(folded))
        .cloned()
}

/// Leaves out of the tail what is already there after the cursor.
fn fit_tail(item: &mut Item, after: &str, auto_close: bool, program: bool) {
    let next = after.chars().next();
    let drop = match item.tail {
        "()" => next == Some('('),
        tail => {
            tail.chars().next().is_some_and(|c| next == Some(c))
                // A flowchart field holds no line of its own to finish.
                || (!program && tail == ":")
        }
    };
    if drop {
        item.tail = "";
        item.back = 0;
    } else if item.tail == "()" && item.back == 1 && !auto_close {
        item.tail = "(";
        item.back = 0;
    }
}

// ---- The call being typed ------------------------------------------------

/// How the function whose brackets the cursor is in is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The byte of its open bracket in the line.
    pub open: usize,
    pub usage: String,
    pub about: String,
}

/// The call around the cursor, if its function is one that can be
/// explained.
///
/// `known` gives the answer for the call whose bracket is at this byte, if
/// it was found before: it does not change while its values are typed.
pub fn call(
    around: Around<'_>,
    line: usize,
    known: impl FnOnce(usize) -> Option<Call>,
    names: impl FnOnce() -> Rc<Vec<Name>>,
) -> Option<Call> {
    let (code, _) = masked(around.before, around.state);
    let mut depth = 0;
    let open = code.char_indices().rev().find_map(|(i, c)| match c {
        ')' | ']' | '}' => {
            depth += 1;
            None
        }
        '(' | '[' | '{' if depth == 0 => Some((i, c)),
        '(' | '[' | '{' => {
            depth -= 1;
            None
        }
        _ => None,
    });
    let (open, '(') = open? else { return None };
    if let Some(call) = known(open) {
        return Some(call);
    }
    let left = &code[..open];
    let name = last_word(left);
    if name.is_empty() || first_is_def(&code) {
        return None;
    }
    let names = names();
    let left = &left[..left.len() - name.len()];
    let item = if let Some(left) = left.strip_suffix('.') {
        let (items, _) = after_dot(owner(left), &names, line);
        items.into_iter().find(|i| i.name == name)?
    } else if let Some(own) = names.iter().find(|n| {
        n.name == name
            && sees(n, line)
            && !matches!(n.kind, NameKind::Attribute | NameKind::Method(_))
    }) {
        own_item(own)?
    } else {
        lists()
            .words
            .iter()
            .map(|(item, _)| item)
            .find(|i| i.name == name && i.kind == Kind::Function)?
            .clone()
    };
    // Nothing to say about brackets that stay empty, or about a usage
    // written another way (`[eleman, ...]` for list).
    let shows = item.usage.contains(&format!("{name}(")) && !item.usage.ends_with("()");
    shows.then_some(Call {
        open,
        usage: item.usage,
        about: item.about,
    })
}

fn first_is_def(code: &str) -> bool {
    let code = code.trim_start();
    code.starts_with("def ") || code.starts_with("class ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::borrow::Cow;

    /// The suggestions where `|` stands in the program.
    fn at(code: &str, forced: bool) -> Option<Found> {
        at_with(code, forced, &[])
    }

    fn at_with(code: &str, forced: bool, recent: &[String]) -> Option<Found> {
        let caret = code.find('|').unwrap();
        let line = code[..caret].matches('\n').count();
        let clean = code.replacen('|', "", 1);
        let start = code[..caret].rfind('\n').map_or(0, |i| i + 1);
        let end = clean[caret..].find('\n').map_or(clean.len(), |i| caret + i);
        suggest(
            Around {
                before: &clean[start..caret],
                after: &clean[caret..end],
                state: LineState::Normal,
                program: true,
            },
            Options {
                line,
                recent,
                auto_close: true,
                forced,
            },
            || {
                Rc::new(kodevi_python::names::names(
                    clean.lines().map(Cow::from),
                    Some(line),
                ))
            },
        )
    }

    fn names_at(code: &str) -> Vec<String> {
        at(code, false)
            .map(|f| f.items.into_iter().map(|i| i.name).collect())
            .unwrap_or_default()
    }

    #[test]
    fn in_gives_int_and_input() {
        let names = names_at("in|");
        assert!(names.contains(&"int".to_string()), "{names:?}");
        assert!(names.contains(&"input".to_string()), "{names:?}");
        assert_eq!(names_at("sayi = in|")[..2], ["input", "int"]);
        assert_eq!(names_at("pr|")[0], "print");
        assert_eq!(names_at("PRİ|")[0], "print", "capitals are fine");
        assert_eq!(names_at("tru|")[0], "True");
        assert!(names_at("p|").is_empty(), "one letter is too early");
        assert!(names_at("xq|").is_empty());
        let item = &at("pr|", false).unwrap().items[0];
        assert_eq!((item.tail, item.back), ("()", 1));
        assert!(!item.about.is_empty());
    }

    #[test]
    fn nothing_in_texts_comments_numbers_or_new_names() {
        for code in [
            "print(\"in|\")",
            "print(\"in|",
            "# in|",
            "x = 5  # in|",
            "3in|",
            "x = 3.in|",
            "def in|",
            "def topla(in|",
            "for in|",
            "for a, in|",
            "import random as in|",
            "class in|",
            "pr|int",
        ] {
            assert_eq!(at(code, true), None, "{code}");
        }
        // After a finished text it is code again.
        assert_eq!(names_at("x = \"a\" + st|")[0], "str");
        assert_eq!(names_at("for i i|"), Vec::<String>::new());
        assert_eq!(names_at("for i in ra|")[0], "range");
        // Inside a triple-quoted text that started on an earlier line.
        let inside = suggest(
            Around {
                before: "in",
                after: "",
                state: LineState::InTripleString(b'"'),
                program: true,
            },
            Options {
                line: 1,
                recent: &[],
                auto_close: true,
                forced: true,
            },
            Rc::default,
        );
        assert_eq!(inside, None);
    }

    #[test]
    fn the_students_own_names_come_first() {
        let code = "sayilar = [1]\nsayi = 5\nprint(say|)";
        assert_eq!(names_at(code)[..2], ["sayilar", "sayi"]);
        // Without Turkish letters too, and inside a longer name.
        assert_eq!(names_at("yaş = 5\nprint(yas|)")[0], "yaş");
        assert_eq!(names_at("en_buyuk_sayi = 5\nx = sayi|")[0], "en_buyuk_sayi");
        // The word being typed is not its own suggestion.
        assert!(names_at("kedi|").is_empty());
        // A name of the student's own hides the built-in one.
        let own = at("max = 5\nx = ma|", false).unwrap();
        let max: Vec<&Item> = own.items.iter().filter(|i| i.name == "max").collect();
        assert_eq!(max.len(), 1);
        assert_eq!(max[0].kind, Kind::OwnVariable);
    }

    #[test]
    fn a_functions_names_are_offered_only_inside_it() {
        let code = "def alan(uzun_kenar):\n    return uz|\n";
        assert_eq!(names_at(code)[0], "uzun_kenar");
        let outside = "def alan(uzun_kenar):\n    return 1\n\nx = uz|\n";
        assert!(!names_at(outside).contains(&"uzun_kenar".to_string()));
        let own = at("def alan(en, boy):\n    pass\nprint(al|)", false).unwrap();
        assert_eq!(own.items[0].usage, "alan(en, boy)");
        assert_eq!((own.items[0].tail, own.items[0].back), ("()", 1));
    }

    #[test]
    fn a_dot_gives_what_belongs_to_it() {
        assert_eq!(names_at("import math\nx = math.|")[0], "sqrt");
        assert_eq!(names_at("import random as r\nx = r.ra|")[0], "randint");
        assert_eq!(names_at("import math\nx = math.sq|"), ["sqrt"]);
        assert!(names_at("adlar = []\nadlar.|").contains(&"append".to_string()));
        assert!(!names_at("adlar = []\nadlar.|").contains(&"upper".to_string()));
        assert_eq!(names_at("ad = input(\"Ad: \")\nprint(ad.up|)"), ["upper"]);
        assert_eq!(names_at("\"a\".up|"), ["upper"]);
        assert!(names_at("yas = int(input())\nyas.|").is_empty());
        // An unknown value: only once a letter is typed.
        assert!(names_at("x.|").is_empty());
        assert_eq!(names_at("x.app|"), ["append"]);
        // Turkish words for methods.
        let ekle = at("adlar = []\nadlar.ekl|", false).unwrap();
        assert_eq!(ekle.items[0].name, "append");
        assert_eq!(ekle.items[0].turkish.as_deref(), Some("ekle"));
        let t = "import turtle\nk = turtle.Turtle()\nk.for|";
        assert_eq!(names_at(t), ["forward"]);
        // Constants get no brackets, empty brackets keep the cursor out.
        let pi = at("import math\nmath.pi|", true);
        assert_eq!(pi, None, "already complete");
        let up = at("\"a\".up|", false).unwrap();
        assert_eq!((up.items[0].tail, up.items[0].back), ("()", 0));
        let code = "class Kedi:\n    def __init__(self):\n        self.renk = 1\n        self.re|";
        assert_eq!(names_at(code), ["renk"]);
    }

    #[test]
    fn imports_and_errors_have_their_own_lists() {
        assert_eq!(names_at("import ra|"), ["random"]);
        assert_eq!(names_at("from ma|"), ["math"]);
        assert_eq!(names_at("from math import sq|"), ["sqrt"]);
        assert_eq!(at("from math import sq|", false).unwrap().items[0].tail, "");
        assert_eq!(names_at("from math import sqrt\nx = sq|"), ["sqrt"]);
        assert_eq!(names_at("except Val|"), ["ValueError"]);
    }

    #[test]
    fn turkish_words_find_the_python_word() {
        for (typed, python) in [
            ("yaz|", "print"),
            ("eğer|", "if"),
            ("eger|", "if"),
            ("değilse|", "else"),
            ("x = değil|", "not"),
            ("x = a ve|", "and"),
            ("x = uzun|", "len"),
            ("x = rastg|", ""),
            ("x = oku|", "input"),
        ] {
            let found = at(typed, false);
            let first = found.as_ref().map_or("", |f| f.items[0].name.as_str());
            assert_eq!(first, python, "{typed}");
        }
        assert!(at("yaz|", false).unwrap().items[0].turkish.is_some());
        // A new name at the start of a line is left in peace, and so is
        // the student's own name.
        assert!(names_at("topla|").is_empty());
        assert_eq!(names_at("x = topla|")[0], "sum");
        assert!(names_at("toplam = 0\nx = toplam|").is_empty());
    }

    #[test]
    fn a_whole_word_leaves_enter_alone() {
        assert!(names_at("break|").is_empty());
        assert!(names_at("else|").is_empty());
        assert!(at("sayi = 1\nsayilar = 2\nx = sayi|", false).unwrap().whole);
        assert!(at("print|", false).unwrap().whole);
        let code = "class A:\n    def f(self):\n        self.ad = 1\n        self.adres = 2\n        x = self.ad|";
        let found = at(code, false).unwrap();
        assert_eq!(found.items[0].name, "adres");
        assert!(found.whole, "self.ad is a name of its own");
        // `in` cannot end a line, so there Enter still picks.
        assert!(!at("x = in|", false).unwrap().whole);
        assert!(!at("pri|", false).unwrap().whole);
        assert_eq!(at("els|", false).unwrap().items[0].tail, ":");
        assert_eq!(at("whi|", false).unwrap().items[0].tail, " ");
        assert_eq!(at("bre|", false).unwrap().items[0].tail, "");
    }

    #[test]
    fn what_is_already_there_is_not_written_twice() {
        let there = at("pri|(5)", false).unwrap();
        assert_eq!((there.items[0].tail, there.items[0].back), ("", 0));
        assert_eq!(at("whi| x:", false).unwrap().items[0].tail, "");
        assert_eq!(at("els|:", false).unwrap().items[0].tail, "");
        let mut item = at("pri|", false).unwrap().items[0].clone();
        fit_tail(&mut item, "", false, true);
        assert_eq!((item.tail, item.back), ("(", 0));
    }

    #[test]
    fn lately_picked_words_move_up() {
        let recent = ["int".to_string()];
        let found = at_with("x = in|", false, &recent).unwrap();
        assert_eq!(found.items[0].name, "int");
        // Ctrl+Space with nothing typed: the common words, own ones first.
        let all = at("sayi = 1\nx = |", true).unwrap();
        assert_eq!(all.items[0].name, "sayi");
        assert!(all.items[1..3].iter().any(|i| i.name == "print"));
        assert!(all.items.len() > VISIBLE);
    }

    #[test]
    fn the_open_call_is_explained() {
        let call_at = |code: &str| {
            let before = code.lines().last().unwrap_or_default();
            let line = code.lines().count() - 1;
            call(
                Around {
                    before,
                    after: "",
                    state: LineState::Normal,
                    program: true,
                },
                line,
                |_| None,
                || {
                    Rc::new(kodevi_python::names::names(
                        code.lines().map(Cow::from),
                        None,
                    ))
                },
            )
            .map(|c| c.usage)
        };
        assert_eq!(
            call_at("for i in range(").as_deref(),
            Some("range(başlangıç, bitiş, adım)")
        );
        assert_eq!(call_at("print(int(").as_deref(), Some("int(değer)"));
        assert_eq!(
            call_at("print(int(\"5\"), ").as_deref(),
            Some("print(değer, ...)")
        );
        assert_eq!(call_at("print(\"(\")"), None);
        assert_eq!(call_at("print(\"a\")"), None);
        assert_eq!(call_at("x = (5 + "), None);
        assert_eq!(call_at("def alan("), None);
        assert_eq!(
            call_at("def alan(en, boy):\n    pass\nalan(").as_deref(),
            Some("alan(en, boy)")
        );
        assert_eq!(
            call_at("import random\nrandom.randint(").as_deref(),
            Some("random.randint(a, b)")
        );
    }

    /// Every name in `oneriler.toml` exists in the Python that runs the
    /// students' programs.
    #[test]
    fn every_listed_name_exists_in_python() {
        let data: Data = toml::from_str(DATA).unwrap();
        let mut program = String::from("import builtins\n");
        let mut check = |owner: &str, usage: &str| {
            let name = head(usage);
            program.push_str(&format!("if not hasattr({owner}, {name:?}): "));
            program.push_str(&format!("print({owner:?}, {name:?})\n"));
        };
        for (kind, value) in [
            ("metin", "str"),
            ("liste", "list"),
            ("sozluk", "dict"),
            ("kume", "set"),
        ] {
            for (usage, _) in &data.deger[kind] {
                check(value, usage);
            }
        }
        for (name, _) in &data.hata["hatalar"] {
            check("builtins", name);
        }
        for (module, members) in &data.modul {
            // Python on Linux test machines may come without tkinter.
            program.push_str(&format!(
                "try:\n    import {module}\nexcept ImportError:\n    {module} = None\n"
            ));
            for (usage, about) in members {
                assert!(about.ends_with(['.', '"']), "{module}.{usage}: {about}");
                let name = head(usage);
                program.push_str(&format!(
                    "if {module} and not hasattr({module}, {name:?}): print({module:?}, {name:?})\n"
                ));
            }
        }
        let python = kodevi_errors::check::python().expect("this test needs Python");
        let out = std::process::Command::new(python)
            .args(["-I", "-X", "utf8", "-c", &program])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        let problems = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success() && problems.is_empty(), "{problems}");
        assert_eq!(text.trim(), "", "not in Python");
    }

    /// A key in a 5,000-line program: made ready well inside a 16 ms frame.
    /// The first word on a line reads the program's names. Run with `cargo test --release -p
    /// kodevi-ui suggestions_are_quick -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing, run by hand in release"]
    fn suggestions_are_quick_in_a_long_program() {
        use crate::document::Document;
        use crate::suggesting::Suggesting;

        let block = "def hesapla(en, boy):\n    sonuc = en * boy\n    if sonuc > 10:\n\
                     \x20       print(\"büyük\", sonuc)\n    return sonuc\n";
        let mut doc = Document::new(1, "uzun.kdv".into(), &block.repeat(1000));
        let mut suggesting = Suggesting::default();
        doc.editor.set_cursor(doc.editor.len_chars());
        let mut worst = std::time::Duration::ZERO;
        let mut total = std::time::Duration::ZERO;
        let keys = "x = hesapla(hes) + bilinmeyen(sonu, hes, prin";
        for c in keys.chars() {
            doc.editor.type_char(c);
            doc.refresh();
            let start = std::time::Instant::now();
            suggesting.typed(&doc, &c.to_string());
            let took = start.elapsed();
            worst = worst.max(took);
            total += took;
        }
        println!(
            "a key: {:.2} ms on average, {:.2} ms at worst",
            total.as_secs_f64() * 1000.0 / keys.chars().count() as f64,
            worst.as_secs_f64() * 1000.0
        );
        assert!(worst.as_millis() < 16, "{worst:?}");
    }
}
