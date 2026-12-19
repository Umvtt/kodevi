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
    ("buyuk_harf", &["oneri"]),
    ("ad_listesi", &["eksikler"]),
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
    ("turkce_anahtar", &["ad", "dogru"]),
    ("anahtar_degisken", &["ad"]),
    ("diger_dil_isaret", &["isaret", "dogru"]),
    ("else_if", &[]),
    ("kosul_satiri", &[]),
    ("rakamla_ad", &["ad"]),
    ("buyuk_anahtar", &["ad", "dogru"]),
    ("else_yalniz", &["ad"]),
];

pub fn run(name: &str, s: &Situation<'_>) -> Option<HashMap<String, String>> {
    let found = match name {
        "benzer_isim" => benzer_isim(s),
        "buyuk_harf" => buyuk_harf(s),
        "ad_listesi" => ad_listesi(s),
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
        "turkce_anahtar" => turkce_anahtar(s),
        "anahtar_degisken" => anahtar_degisken(s),
        "diger_dil_isaret" => diger_dil_isaret(s),
        "else_if" => else_if(s),
        "kosul_satiri" => kosul_satiri(s),
        "rakamla_ad" => rakamla_ad(s),
        "buyuk_anahtar" => buyuk_anahtar(s),
        "else_yalniz" => else_yalniz(s),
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

/// The nearest name differs only in upper and lower case (`Print`,
/// `Toplam`): a card of its own says just that.
fn buyuk_harf(s: &Situation<'_>) -> Found {
    let wrong = captured(s, "ad")?;
    let found = benzer_isim(s)?;
    let suggestion = &found.first()?.1;
    (suggestion.to_lowercase() == wrong.to_lowercase()).then_some(found)
}

/// Python's English list of names (`'a' and 'b'`, `'a', 'b', and 'c'`) in
/// Turkish: `'a' ve 'b'`, `'a', 'b' ve 'c'`.
fn ad_listesi(s: &Situation<'_>) -> Found {
    let names = captured(s, "adlar")?;
    let parts: Vec<&str> = names
        .split(", ")
        .flat_map(|part| part.split(" and "))
        .map(|part| part.strip_prefix("and ").unwrap_or(part).trim())
        .filter(|part| !part.is_empty())
        .collect();
    let joined = match parts.split_last()? {
        (last, []) => (*last).to_string(),
        (last, rest) => format!("{} ve {last}", rest.join(", ")),
    };
    Some(vec![("eksikler", joined)])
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
    ("tanımla", "def"),
    ("tanimla", "def"),
    ("dene", "try"),
];

/// Words from other programming languages.
const OTHER_LANGUAGES: &[(&str, &str)] = &[
    ("null", "None"),
    ("true", "True"),
    ("false", "False"),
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

/// The line Python stopped at, from the student's source: for a syntax
/// error there is no frame, only the error's own line.
fn error_line<'a>(s: &Situation<'a>) -> Option<&'a str> {
    let line = s.frame.map_or(s.error.line, |f| f.line);
    s.source?
        .lines()
        .nth(usize::try_from(line).ok()?.checked_sub(1)?)
}

/// The first word of the error's line, after its indent.
fn first_word<'a>(s: &Situation<'a>) -> Option<&'a str> {
    let line = error_line(s)?.trim_start();
    let end = line
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(line.len());
    (end > 0).then(|| &line[..end])
}

/// `eğer x > 0:`: a Turkish word where a Python keyword starts the line.
fn turkce_anahtar(s: &Situation<'_>) -> Found {
    let wrong = first_word(s)?;
    let (_, right) = TURKISH.iter().find(|(word, _)| *word == wrong)?;
    Some(vec![
        ("ad", wrong.to_string()),
        ("dogru", (*right).to_string()),
    ])
}

/// Python's words that start a line, which a beginner may write with a
/// capital letter: `If`, `For`, `Else`.
pub(crate) const LINE_KEYWORDS: &[&str] = &[
    "if", "elif", "else", "for", "while", "def", "return", "import", "from", "try", "except",
    "finally", "break", "continue", "pass", "class", "with",
];

/// `If x > 0:`: a line that starts with one of Python's words written with
/// capital letters.
fn buyuk_anahtar(s: &Situation<'_>) -> Found {
    let wrong = first_word(s)?;
    let right = wrong.to_lowercase();
    (wrong != right && LINE_KEYWORDS.contains(&right.as_str()))
        .then(|| vec![("ad", wrong.to_string()), ("dogru", right)])
}

/// `else:` or `elif x:` with no `if` block right above it.
fn else_yalniz(s: &Situation<'_>) -> Found {
    let word = first_word(s)?;
    if !matches!(word, "else" | "elif") {
        return None;
    }
    let rest = error_line(s)?.trim_start()[word.len()..].trim_start();
    // `else if x:` has a rule of its own.
    if rest.starts_with("if ") {
        return None;
    }
    Some(vec![("ad", word.to_string())])
}

/// Python's own words that a beginner tries as a variable name.
const KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// `class = 5`: the line assigns to one of Python's own words.
fn anahtar_degisken(s: &Situation<'_>) -> Found {
    let word = first_word(s)?;
    if !KEYWORDS.contains(&word) {
        return None;
    }
    let rest = error_line(s)?.trim_start()[word.len()..].trim_start();
    (rest.starts_with('=') && !rest.starts_with("==")).then(|| vec![("ad", word.to_string())])
}

/// Signs from other languages: `&&`, `||`, `++`, `--`.
const OTHER_SIGNS: &[(&str, &str)] = &[("&&", "and"), ("||", "or"), ("++", "+= 1"), ("--", "-= 1")];

fn diger_dil_isaret(s: &Situation<'_>) -> Found {
    let line = error_line(s)?;
    // Signs inside a string or a comment are not code.
    let code = code_part(line);
    let (sign, right) = OTHER_SIGNS.iter().find(|(sign, _)| code.contains(sign))?;
    Some(vec![
        ("isaret", (*sign).to_string()),
        ("dogru", (*right).to_string()),
    ])
}

/// `else if x:` where Python wants `elif x:`.
fn else_if(s: &Situation<'_>) -> Found {
    let rest = error_line(s)?.trim_start().strip_prefix("else")?;
    let is_else_if = rest.starts_with(char::is_whitespace) && rest.trim_start().starts_with("if");
    is_else_if.then(Vec::new)
}

/// The error's line is a condition: `if`, `elif` or `while`.
fn kosul_satiri(s: &Situation<'_>) -> Found {
    matches!(first_word(s)?, "if" | "elif" | "while").then(Vec::new)
}

/// `1inci = 5`: a name that starts with a digit, which Python reads as a
/// number followed by something else.
fn rakamla_ad(s: &Situation<'_>) -> Found {
    let line = error_line(s)?.trim_start();
    let end = line
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(line.len());
    let name = &line[..end];
    let starts_with_digit = name.starts_with(|c: char| c.is_ascii_digit());
    let has_letter = name.chars().any(char::is_alphabetic);
    (starts_with_digit && has_letter).then(|| vec![("ad", name.to_string())])
}

/// The line without its strings and comment, roughly: enough to tell code
/// signs from text.
fn code_part(line: &str) -> String {
    let mut out = String::new();
    let mut quote: Option<char> = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '\'' || c == '"' => quote = Some(c),
            None if c == '#' => break,
            None => out.push(c),
        }
    }
    out
}
