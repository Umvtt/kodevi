//! Turkish-aware upper and lower case.
//!
//! Rust's `to_uppercase` follows the default Unicode rules, which are wrong
//! for Turkish: `i` must become `İ` (dotted capital) and `ı` (dotless) must
//! become `I`. Use these helpers for every case change the student sees.

/// Converts text to upper case with Turkish rules (`i` → `İ`, `ı` → `I`).
pub fn tr_upper(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            'i' => out.push('İ'),
            'ı' => out.push('I'),
            _ => out.extend(c.to_uppercase()),
        }
    }
    out
}

/// Converts text to lower case with Turkish rules (`I` → `ı`, `İ` → `i`).
pub fn tr_lower(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        out.push(tr_lower_char(c));
    }
    out
}

/// Lower-cases one character with Turkish rules.
///
/// Returns a single `char`: every letter used in Turkish lower-cases to one
/// character. For the rare characters that would expand to several
/// characters, the first one is kept, which is enough for search and sorting.
pub fn tr_lower_char(c: char) -> char {
    match c {
        'I' => 'ı',
        'İ' => 'i',
        _ => c.to_lowercase().next().unwrap_or(c),
    }
}

/// Upper-cases the first letter and keeps the rest unchanged ("ılık" → "Ilık").
pub fn tr_capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut out = tr_upper(first.encode_utf8(&mut [0; 4]));
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

/// Folds text for case-insensitive search with Turkish rules.
///
/// `"İSTANBUL"` and `"istanbul"` fold to the same text, while `"ılık"` and
/// `"ilik"` stay different, as they are different words in Turkish.
pub fn fold_case(text: &str) -> String {
    tr_lower(text)
}

/// Folds text loosely, for forgiving search such as the command palette.
///
/// On top of [`fold_case`], it maps each Turkish letter to its plain Latin
/// look-alike (`ş` → `s`, `ı` → `i`, `ğ` → `g` ...) and drops the circumflex
/// (`â` → `a`). This way a student without a Turkish keyboard who types
/// `ogrenci` still finds `Öğrenci`.
pub fn fold_loose(text: &str) -> String {
    text.chars().map(|c| loose_char(tr_lower_char(c))).collect()
}

fn loose_char(c: char) -> char {
    match c {
        'ç' => 'c',
        'ğ' => 'g',
        'ı' => 'i',
        'ö' => 'o',
        'ş' => 's',
        'ü' => 'u',
        'â' => 'a',
        'î' => 'i',
        'û' => 'u',
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_uses_dotted_capital_i() {
        assert_eq!(tr_upper("istanbul"), "İSTANBUL");
        assert_eq!(tr_upper("ılık"), "ILIK");
        assert_eq!(tr_upper("çğöşü"), "ÇĞÖŞÜ");
        assert_eq!(tr_upper("Dosyalar"), "DOSYALAR");
        assert_eq!(tr_upper("ayarlar"), "AYARLAR");
    }

    #[test]
    fn lower_uses_dotless_small_i() {
        assert_eq!(tr_lower("ISPARTA"), "ısparta");
        assert_eq!(tr_lower("İZMİR"), "izmir");
        assert_eq!(tr_lower("ÇĞÖŞÜ"), "çğöşü");
        // No combining dot is left behind, unlike `str::to_lowercase`.
        assert_eq!(tr_lower("İ").chars().count(), 1);
    }

    #[test]
    fn round_trip_keeps_turkish_letters() {
        for word in ["ılık", "ilik", "ışık", "iğne", "kız", "Kİ", "ödev"] {
            let lower = tr_lower(word);
            assert_eq!(tr_lower(&tr_upper(&lower)), lower, "word: {word}");
        }
    }

    #[test]
    fn capitalize_first_letter_only() {
        assert_eq!(tr_capitalize("ilk adım"), "İlk adım");
        assert_eq!(tr_capitalize("ılık"), "Ilık");
        assert_eq!(tr_capitalize(""), "");
    }

    #[test]
    fn loose_fold_matches_plain_latin() {
        assert_eq!(fold_loose("Öğrenci Şube"), "ogrenci sube");
        assert_eq!(fold_loose("İÇİN"), "icin");
        assert_eq!(fold_loose("kâr"), "kar");
        assert_eq!(fold_case("İSTANBUL"), fold_case("istanbul"));
        assert_ne!(fold_case("ılık"), fold_case("ilik"));
    }
}
