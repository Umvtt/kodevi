//! "Bunu mu demek istedin?": the closest known name to a misspelled one.

/// Python's keywords and the built-in names a beginner uses.
pub const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

pub const BUILTINS: &[&str] = &[
    "abs",
    "all",
    "any",
    "ascii",
    "bin",
    "bool",
    "bytes",
    "callable",
    "chr",
    "dict",
    "dir",
    "divmod",
    "enumerate",
    "eval",
    "exit",
    "filter",
    "float",
    "format",
    "frozenset",
    "getattr",
    "hasattr",
    "hash",
    "help",
    "hex",
    "id",
    "input",
    "int",
    "isinstance",
    "issubclass",
    "iter",
    "len",
    "list",
    "map",
    "max",
    "min",
    "next",
    "object",
    "oct",
    "open",
    "ord",
    "pow",
    "print",
    "quit",
    "range",
    "repr",
    "reversed",
    "round",
    "set",
    "setattr",
    "slice",
    "sorted",
    "str",
    "sum",
    "super",
    "tuple",
    "type",
    "vars",
    "zip",
];

/// Turkish letters replaced by their closest Latin ones, lower case.
pub fn fold(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'ı' | 'İ' | 'I' => 'i',
            'ş' | 'Ş' => 's',
            'ğ' | 'Ğ' => 'g',
            'ü' | 'Ü' => 'u',
            'ö' | 'Ö' => 'o',
            'ç' | 'Ç' => 'c',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

/// Edits to turn `a` into `b`: insert, delete, change, or swap two
/// neighbors (optimal string alignment).
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let width = b.len() + 1;
    let mut d = vec![0usize; (a.len() + 1) * width];
    for i in 0..=a.len() {
        d[i * width] = i;
    }
    for (j, cell) in d.iter_mut().enumerate().take(width) {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[(i - 1) * width + j] + 1)
                .min(d[i * width + j - 1] + 1)
                .min(d[(i - 1) * width + j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[(i - 2) * width + j - 2] + 1);
            }
            d[i * width + j] = best;
        }
    }
    d[a.len() * width + b.len()]
}

/// The most likely meant name among `own` (the program's names) and
/// Python's, or `None` when nothing is close enough to be sure.
pub fn suggest<'a>(wrong: &str, own: &[&'a str]) -> Option<&'a str> {
    let folded = fold(wrong);
    let length = wrong.chars().count();
    // Short names allow one edit, longer ones two.
    let allowed = if length <= 3 {
        0
    } else if length <= 5 {
        1
    } else {
        2
    };
    let mut best: Option<(usize, usize, &'a str)> = None;
    let python = BUILTINS.iter().chain(KEYWORDS).copied();
    for (from_python, name) in own
        .iter()
        .map(|n| (false, *n))
        .chain(python.map(|n| (true, n)))
    {
        if name == wrong {
            continue;
        }
        // 0: only upper or lower case differs; 1: Turkish letters differ;
        // then the edit distance.
        let score = if name.to_lowercase() == wrong.to_lowercase() {
            0
        } else if fold(name) == folded {
            1
        } else {
            let edits = distance(&fold(name), &folded);
            if edits == 0 || edits > allowed {
                continue;
            }
            1 + edits
        };
        let rank = (score, usize::from(from_python), name);
        if best.is_none_or(|b| (rank.0, rank.1) < (b.0, b.1)) {
            best = Some(rank);
        }
    }
    best.map(|(_, _, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances() {
        assert_eq!(distance("toplm", "toplam"), 1);
        assert_eq!(distance("pirnt", "print"), 1, "a swap is one edit");
        assert_eq!(distance("lenght", "length"), 1);
        assert_eq!(distance("abc", "xyz"), 3);
    }

    #[test]
    fn the_closest_name_wins() {
        let own = ["toplam", "sayi", "ogrenci_sayisi"];
        assert_eq!(suggest("toplm", &own), Some("toplam"));
        assert_eq!(suggest("Print", &own), Some("print"));
        assert_eq!(suggest("pirnt", &own), Some("print"));
        assert_eq!(suggest("sayı", &own), Some("sayi"));
        assert_eq!(suggest("true", &own), Some("True"));
        assert_eq!(suggest("lenn", &own), Some("len"));
        // Too far from anything: no guess.
        assert_eq!(suggest("kalem", &own), None);
        assert_eq!(suggest("xy", &own), None);
    }
}
