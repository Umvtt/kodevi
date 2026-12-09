//! Turkish alphabetical order for file lists and other sorted lists.
//!
//! Plain Unicode order puts `ç`, `ğ`, `ı`, `ö`, `ş` and `ü` after `z`, which
//! looks broken to a Turkish student. This module sorts by the Turkish
//! alphabet instead (a b c ç d e f g ğ h ı i j k l m n o ö p r s ş t u ü v y z),
//! ignores case first, and compares runs of digits as numbers, so that
//! `ödev 2` comes before `ödev 10`, like in Windows Explorer.
//!
//! This is a small hand-written collation, not a full ICU one. It is exact for
//! Turkish letters, digits and common punctuation, which is what file names
//! and command names contain.

use std::cmp::Ordering;

use crate::case::tr_lower_char;

/// The Turkish alphabet, with `q`, `w` and `x` placed as in the Latin alphabet
/// because they appear in file names and in code.
const ALPHABET: &str = "abcçdefgğhıijklmnoöpqrsştuüvwxyz";

/// Compares two texts in Turkish alphabetical order.
pub fn compare(a: &str, b: &str) -> Ordering {
    let primary = compare_keys(a, b);
    if primary != Ordering::Equal {
        return primary;
    }
    // Same letters: put lower case first ("ali" before "Ali"), then fall back
    // to the raw text so the order is always total and stable.
    compare_case(a, b).then_with(|| a.cmp(b))
}

/// Sorts a list of texts in place in Turkish alphabetical order.
pub fn sort<S: AsRef<str>>(items: &mut [S]) {
    items.sort_by(|a, b| compare(a.as_ref(), b.as_ref()));
}

/// One unit of the sort key: either a number or a single character.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum KeyPart {
    /// Spaces, punctuation and symbols sort before digits and letters.
    Symbol(char),
    /// A run of digits, compared by value. Leading zeros are kept as a tie
    /// breaker so `01` and `1` are not equal.
    Number { value: u128, digits: usize },
    /// A letter of the Turkish alphabet, by its position.
    Letter(usize),
    /// Any other letter (Greek, Cyrillic ...), after the Turkish letters.
    OtherLetter(char),
}

fn compare_keys(a: &str, b: &str) -> Ordering {
    let mut left = KeyIter::new(a);
    let mut right = KeyIter::new(b);
    loop {
        match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => match x.cmp(&y) {
                Ordering::Equal => continue,
                other => return other,
            },
        }
    }
}

fn compare_case(a: &str, b: &str) -> Ordering {
    let lower_first = |c: char| if c.is_uppercase() { 1u8 } else { 0u8 };
    a.chars().map(lower_first).cmp(b.chars().map(lower_first))
}

struct KeyIter<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> KeyIter<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            chars: text.chars().peekable(),
        }
    }
}

impl Iterator for KeyIter<'_> {
    type Item = KeyPart;

    fn next(&mut self) -> Option<KeyPart> {
        let c = self.chars.next()?;
        if let Some(first) = c.to_digit(10) {
            let mut value = u128::from(first);
            let mut digits = 1;
            while let Some(d) = self.chars.peek().and_then(|c| c.to_digit(10)) {
                // Saturate instead of overflowing on absurdly long numbers.
                value = value.saturating_mul(10).saturating_add(u128::from(d));
                digits += 1;
                self.chars.next();
            }
            return Some(KeyPart::Number { value, digits });
        }
        let lower = strip_circumflex(tr_lower_char(c));
        if let Some(index) = ALPHABET.chars().position(|l| l == lower) {
            Some(KeyPart::Letter(index))
        } else if lower.is_alphabetic() {
            Some(KeyPart::OtherLetter(lower))
        } else {
            Some(KeyPart::Symbol(lower))
        }
    }
}

/// `â`, `î` and `û` are used in Turkish words such as "kâr" and "hâlâ". They
/// sort with their plain letter.
fn strip_circumflex(c: char) -> char {
    match c {
        'â' => 'a',
        'î' => 'i',
        'û' => 'u',
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(items: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = items.iter().map(|s| s.to_string()).collect();
        sort(&mut v);
        v
    }

    #[test]
    fn follows_turkish_alphabet() {
        assert_eq!(
            sorted(&[
                "ü", "u", "ş", "s", "ö", "o", "i", "ı", "h", "ğ", "g", "ç", "c"
            ]),
            [
                "c", "ç", "g", "ğ", "h", "ı", "i", "o", "ö", "s", "ş", "u", "ü"
            ]
        );
    }

    #[test]
    fn sorts_real_file_names() {
        assert_eq!(
            sorted(&[
                "şekil.py",
                "sayı.py",
                "çarpım.py",
                "zar.py",
                "ödev.py",
                "oyun.py"
            ]),
            [
                "çarpım.py",
                "oyun.py",
                "ödev.py",
                "sayı.py",
                "şekil.py",
                "zar.py"
            ]
        );
    }

    #[test]
    fn ignores_case_first() {
        assert_eq!(
            sorted(&["Zeytin", "ayva", "Çilek", "elma"]),
            ["ayva", "Çilek", "elma", "Zeytin"]
        );
        assert_eq!(sorted(&["Ali", "ali"]), ["ali", "Ali"]);
        assert_eq!(sorted(&["Irmak", "İnek"]), ["Irmak", "İnek"]);
    }

    #[test]
    fn compares_numbers_by_value() {
        assert_eq!(
            sorted(&["ödev 10.py", "ödev 2.py", "ödev 1.py"]),
            ["ödev 1.py", "ödev 2.py", "ödev 10.py"]
        );
        assert_eq!(compare("01", "1"), Ordering::Greater);
    }

    #[test]
    fn digits_and_symbols_before_letters() {
        assert_eq!(sorted(&["a", "1", "_özel", "Z"]), ["_özel", "1", "a", "Z"]);
    }

    #[test]
    fn order_is_total_and_consistent() {
        let words = ["a", "A", "â", "kar", "kâr", "Kar", "1", "01", "", " "];
        for x in words {
            assert_eq!(compare(x, x), Ordering::Equal);
            for y in words {
                assert_eq!(compare(x, y), compare(y, x).reverse(), "{x:?} vs {y:?}");
            }
        }
    }
}
