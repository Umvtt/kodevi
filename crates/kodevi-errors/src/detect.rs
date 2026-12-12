//! Checks that need real logic, named by rules (`detector = "..."`). Each
//! adds placeholders, or returns `None` when it is not sure, and then the
//! rule does not apply: a wrong hint is worse than none.

use std::collections::HashMap;
use std::path::Path;

use kodevi_runner::Variable;

use crate::Situation;
use crate::similar;

type Found = Option<Vec<(&'static str, String)>>;

/// Every detector and the placeholders it adds.
pub const DETECTORS: &[(&str, &[&str])] = &[
    ("benzer_isim", &["oneri"]),
    ("turkce_kelime", &["dogru"]),
    ("diger_dil", &["dogru"]),
    ("liste_sinir", &["liste", "uzunluk", "son", "istenen"]),
    ("bos_liste", &["liste"]),
    ("sifir_bolen", &["bolen"]),
    ("virgullu_sayi", &["duzgun"]),
    ("sozluk_adi", &["sozluk"]),
    ("metot_oner", &["oneri"]),
    ("golge_modul", &["dosya_adi"]),
    ("calisma_klasoru", &["klasor"]),
    ("cift_uzanti", &["klasor", "gercek_ad"]),
    ("golge_yerlesik", &["ad"]),
];

pub fn run(name: &str, s: &Situation<'_>) -> Option<HashMap<String, String>> {
    let found = match name {
        "benzer_isim" => benzer_isim(s),
        "turkce_kelime" => word(s, TURKISH),
        "diger_dil" => word(s, OTHER_LANGUAGES),
        "liste_sinir" => liste_sinir(s, false),
        "bos_liste" => liste_sinir(s, true),
        "sifir_bolen" => sifir_bolen(s),
        "virgullu_sayi" => virgullu_sayi(s),
        "sozluk_adi" => subscript(s).map(|(name, _)| vec![("sozluk", name)]),
        "metot_oner" => metot_oner(s),
        "golge_modul" => golge_modul(s),
        "calisma_klasoru" => folder(s).map(|f| vec![("klasor", f)]),
        "cift_uzanti" => cift_uzanti(s),
        "golge_yerlesik" => golge_yerlesik(s),
        _ => None,
    }?;
    Some(
        found
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn captured<'a>(s: &'a Situation<'_>, name: &str) -> Option<&'a str> {
    s.captures.get(name).map(String::as_str)
}

/// The program's own names: its variables and the names in its source.
fn own_names<'a>(s: &'a Situation<'_>) -> Vec<&'a str> {
    let mut names: Vec<&str> = s
        .error
        .frames
        .iter()
        .flat_map(|f| f.variables.iter().map(|v| v.name.as_str()))
        .collect();
    if let Some(source) = s.source {
        let mut state = kodevi_python::highlight::LineState::Normal;
        for line in source.lines() {
            let (tokens, next) = kodevi_python::highlight::highlight_line(line, state);
            state = next;
            for token in tokens {
                use kodevi_python::highlight::TokenKind;
                if matches!(token.kind, TokenKind::Plain | TokenKind::Function) {
                    let text = &line[token.start..token.end];
                    for word in text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                        if !word.is_empty() && !word.starts_with(|c: char| c.is_ascii_digit()) {
                            names.push(word);
                        }
                    }
                }
            }
        }
    }
    names.sort_unstable();
    names.dedup();
    names
}

fn benzer_isim(s: &Situation<'_>) -> Found {
    let wrong = captured(s, "ad")?;
    let own = own_names(s);
    let own: Vec<&str> = own.into_iter().filter(|n| *n != wrong).collect();
    let suggestion = similar::suggest(wrong, &own)?;
    Some(vec![("oneri", suggestion.to_string())])
}

/// Turkish words written where Python expects its own (English) word.
const TURKISH: &[(&str, &str)] = &[
    ("yazdır", "print"),
    ("yazdir", "print"),
    ("yaz", "print"),
    ("girdi", "input"),
    ("eğer", "if"),
    ("eger", "if"),
    ("değilse", "else"),
    ("degilse", "else"),
    ("için", "for"),
    ("icin", "for"),
    ("iken", "while"),
    ("doğru", "True"),
    ("dogru", "True"),
    ("yanlış", "False"),
    ("yanlis", "False"),
    ("uzunluk", "len"),
    ("aralık", "range"),
    ("aralik", "range"),
    ("tamsayı", "int"),
    ("tamsayi", "int"),
    ("döndür", "return"),
    ("dondur", "return"),
    ("boş", "None"),
];

/// Words from other programming languages.
const OTHER_LANGUAGES: &[(&str, &str)] = &[
    ("null", "None"),
    ("nil", "None"),
    ("undefined", "None"),
    ("string", "str"),
    ("String", "str"),
    ("boolean", "bool"),
    ("Int", "int"),
    ("integer", "int"),
    ("console", "print"),
    ("System", "print"),
    ("cout", "print"),
    ("echo", "print"),
    ("printf", "print"),
    ("println", "print"),
    ("puts", "print"),
    ("alert", "print"),
    ("length", "len"),
];

fn word(s: &Situation<'_>, table: &[(&str, &'static str)]) -> Found {
    let wrong = captured(s, "ad")?;
    let (_, right) = table.iter().find(|(word, _)| *word == wrong)?;
    Some(vec![("dogru", (*right).to_string())])
}

/// The failing part of the line, as `NAME[INDEX]`: the name and the index
/// text.
fn subscript(s: &Situation<'_>) -> Option<(String, String)> {
    let expression = s.expression.as_deref()?.trim();
    let open = expression.find('[')?;
    let name = expression[..open].trim();
    let index = expression[open + 1..].strip_suffix(']')?.trim();
    let is_name = !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.');
    is_name.then(|| (name.to_string(), index.to_string()))
}

fn variable<'a>(s: &'a Situation<'_>, name: &str) -> Option<&'a Variable> {
    s.frame?.variables.iter().find(|v| v.name == name)
}

/// The value of a simple index: a number, a variable holding one, or
/// `len(x)`.
fn index_value(s: &Situation<'_>, text: &str) -> Option<i64> {
    if let Ok(number) = text.parse::<i64>() {
        return Some(number);
    }
    if let Some(inner) = text.strip_prefix("len(").and_then(|t| t.strip_suffix(')')) {
        return variable(s, inner.trim())?
            .length
            .and_then(|l| i64::try_from(l).ok());
    }
    let held = variable(s, text)?;
    (held.kind == "int")
        .then(|| held.value.parse().ok())
        .flatten()
}

fn liste_sinir(s: &Situation<'_>, empty: bool) -> Found {
    let (name, index) = subscript(s)?;
    let held = variable(s, &name)?;
    if !matches!(held.kind.as_str(), "list" | "tuple" | "str" | "range") {
        return None;
    }
    let length = held.length?;
    if empty {
        return (length == 0).then(|| vec![("liste", name)]);
    }
    if length == 0 {
        return None;
    }
    let asked = index_value(s, &index)?;
    Some(vec![
        ("liste", name),
        ("uzunluk", length.to_string()),
        ("son", (length - 1).to_string()),
        ("istenen", asked.to_string()),
    ])
}

fn sifir_bolen(s: &Situation<'_>) -> Found {
    let expression = s.expression.as_deref()?;
    // The right side of the last division at the top level.
    let mut depth = 0i32;
    let mut cut = None;
    let chars: Vec<(usize, char)> = expression.char_indices().collect();
    for (i, (at, c)) in chars.iter().enumerate() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '/' | '%' if depth == 0 => {
                let next = chars.get(i + 1).map(|(_, c)| *c);
                if *c == '/' && next == Some('/') {
                    continue;
                }
                if next == Some('=') {
                    continue;
                }
                cut = Some(at + c.len_utf8());
            }
            _ => {}
        }
    }
    let right = expression[cut?..].trim();
    (!right.is_empty()).then(|| vec![("bolen", right.to_string())])
}

fn virgullu_sayi(s: &Situation<'_>) -> Found {
    let value = captured(s, "deger")?.trim_matches(['\'', '"']);
    let (whole, part) = value.trim().split_once(',')?;
    let digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    let whole_digits = whole.strip_prefix('-').unwrap_or(whole);
    (digits(whole_digits) && digits(part)).then(|| vec![("duzgun", format!("{whole}.{part}"))])
}

const LIST_METHODS: &[&str] = &[
    "append", "extend", "insert", "remove", "pop", "clear", "index", "count", "sort", "reverse",
    "copy",
];
const STR_METHODS: &[&str] = &[
    "upper",
    "lower",
    "strip",
    "lstrip",
    "rstrip",
    "split",
    "join",
    "replace",
    "find",
    "count",
    "startswith",
    "endswith",
    "isdigit",
    "isalpha",
    "title",
    "capitalize",
    "format",
    "index",
];
const DICT_METHODS: &[&str] = &[
    "keys",
    "values",
    "items",
    "get",
    "pop",
    "update",
    "clear",
    "copy",
    "setdefault",
];

fn metot_oner(s: &Situation<'_>) -> Found {
    let kind = captured(s, "tur")?;
    let wrong = captured(s, "ad")?;
    let methods = match kind {
        "list" => LIST_METHODS,
        "str" => STR_METHODS,
        "dict" => DICT_METHODS,
        _ => return None,
    };
    // Only the type's own methods: no built-in names here.
    let folded = similar::fold(wrong);
    let best = methods
        .iter()
        .map(|m| (similar::distance(&similar::fold(m), &folded), *m))
        .filter(|(d, _)| *d > 0 && *d <= 2)
        .min()?;
    Some(vec![("oneri", best.1.to_string())])
}

/// The folder the program runs in: its file's folder.
fn folder(s: &Situation<'_>) -> Option<String> {
    let file = &s.error.frames.first()?.file;
    Some(Path::new(file).parent()?.to_string_lossy().into_owned())
}

fn golge_modul(s: &Situation<'_>) -> Found {
    let module = captured(s, "modul")?;
    let folder = folder(s)?;
    let own = format!("{module}.py");
    Path::new(&folder)
        .join(&own)
        .is_file()
        .then(|| vec![("dosya_adi", own)])
}

fn cift_uzanti(s: &Situation<'_>) -> Found {
    let wanted = captured(s, "yol")?;
    let folder = folder(s)?;
    let base = Path::new(&folder).join(wanted);
    for extra in [".txt", ".csv"] {
        let mut doubled = base.clone().into_os_string();
        doubled.push(extra);
        let doubled = std::path::PathBuf::from(doubled);
        if doubled.is_file() {
            let name = doubled.file_name()?.to_string_lossy().into_owned();
            return Some(vec![("klasor", folder), ("gercek_ad", name)]);
        }
    }
    None
}

/// A built-in function the program replaced with a value of its own, as
/// in `print = 5` and later `print("a")`.
fn golge_yerlesik(s: &Situation<'_>) -> Found {
    let expression = s.expression.as_deref()?;
    let name = expression.split('(').next()?.trim();
    if !similar::BUILTINS.contains(&name) {
        return None;
    }
    s.error
        .frames
        .iter()
        .any(|f| f.variables.iter().any(|v| v.name == name))
        .then(|| vec![("ad", name.to_string())])
}
