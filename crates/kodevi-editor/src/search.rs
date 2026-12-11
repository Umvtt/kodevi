//! Find and replace inside one text.
//!
//! Without "Büyük/küçük harf" the search ignores case the Turkish way and a
//! little more: `i`, `ı`, `I` and `İ` all match each other, so a student
//! who types `isim` finds `İsim` and `ISIM` whichever keyboard they used.

use std::ops::Range;

use regex_lite::{Regex, RegexBuilder};

use crate::text::is_word_char;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    pub text: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    /// Treat `text` as a regular expression.
    pub regex: bool,
}

impl Query {
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SearchError {
    /// The regular expression is not valid. The message is the library's
    /// (English) text; the window shows its own Turkish message.
    #[error("invalid regular expression: {0}")]
    InvalidRegex(String),
}

/// Lowercase the Turkish way, one character to one character, so `char`
/// positions stay the same: I, İ and ı all become i.
pub fn fold(c: char) -> char {
    match c {
        'I' | 'İ' | 'ı' => 'i',
        _ => {
            let mut lower = c.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(l), None) => l,
                _ => c,
            }
        }
    }
}

fn build_regex(query: &Query) -> Result<Regex, SearchError> {
    let pattern = if query.whole_word {
        format!(r"\b(?:{})\b", query.text)
    } else {
        query.text.clone()
    };
    RegexBuilder::new(&pattern)
        .case_insensitive(!query.case_sensitive)
        .build()
        .map_err(|e| SearchError::InvalidRegex(e.to_string()))
}

/// Every match of `query` in `haystack` as `char` ranges, at most `limit`.
/// An empty query finds nothing.
pub fn find_all(
    haystack: &str,
    query: &Query,
    limit: usize,
) -> Result<Vec<Range<usize>>, SearchError> {
    if query.text.is_empty() {
        return Ok(Vec::new());
    }
    if query.regex {
        let regex = build_regex(query)?;
        let mut counter = CharCounter::new(haystack);
        return Ok(regex
            .find_iter(haystack)
            .filter(|m| !m.is_empty())
            .take(limit)
            .map(|m| {
                let start = counter.chars_up_to(m.start());
                let end = counter.chars_up_to(m.end());
                start..end
            })
            .collect());
    }
    let (hay, needle) = if query.case_sensitive {
        (haystack.to_string(), query.text.clone())
    } else {
        (
            haystack.chars().map(fold).collect::<String>(),
            query.text.chars().map(fold).collect::<String>(),
        )
    };
    let needle_chars = needle.chars().count();
    let chars: Vec<char> = if query.whole_word {
        haystack.chars().collect()
    } else {
        Vec::new()
    };
    let mut counter = CharCounter::new(&hay);
    let mut found = Vec::new();
    for (byte, _) in hay.match_indices(&needle) {
        let start = counter.chars_up_to(byte);
        let end = start + needle_chars;
        if query.whole_word {
            let before = start.checked_sub(1).map(|i| chars[i]);
            let after = chars.get(end).copied();
            if before.is_some_and(is_word_char) || after.is_some_and(is_word_char) {
                continue;
            }
        }
        found.push(start..end);
        if found.len() == limit {
            break;
        }
    }
    Ok(found)
}

/// The replacement for one match. With a regular expression `$1` and
/// `${name}` are filled in from the match.
pub fn expand(found: &str, query: &Query, replacement: &str) -> String {
    if !query.regex {
        return replacement.to_string();
    }
    let Ok(regex) = build_regex(query) else {
        return replacement.to_string();
    };
    match regex.captures(found) {
        Some(captures) => {
            let mut out = String::new();
            captures.expand(replacement, &mut out);
            out
        }
        None => replacement.to_string(),
    }
}

/// Turns increasing byte offsets into `char` offsets without starting over.
struct CharCounter<'a> {
    text: &'a str,
    byte: usize,
    chars: usize,
}

impl<'a> CharCounter<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            byte: 0,
            chars: 0,
        }
    }

    fn chars_up_to(&mut self, byte: usize) -> usize {
        if byte < self.byte {
            self.byte = 0;
            self.chars = 0;
        }
        self.chars += self.text[self.byte..byte].chars().count();
        self.byte = byte;
        self.chars
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(hay: &str, query: &Query) -> Vec<Range<usize>> {
        find_all(hay, query, 100).unwrap()
    }

    #[test]
    fn turkish_i_matches_every_i() {
        let q = Query::plain("isim");
        assert_eq!(
            find("İsim ISIM ısım isim", &q),
            vec![0..4, 5..9, 10..14, 15..19]
        );
        let q = Query::plain("ŞEKER");
        assert_eq!(find("şeker", &q), vec![0..5]);
    }

    #[test]
    fn case_sensitive() {
        let q = Query {
            case_sensitive: true,
            ..Query::plain("Ad")
        };
        assert_eq!(find("ad Ad AD", &q), vec![3..5]);
    }

    #[test]
    fn whole_word() {
        let q = Query {
            whole_word: true,
            ..Query::plain("sayı")
        };
        assert_eq!(
            find("sayılar sayı _sayı sayı2 (sayı)", &q),
            vec![8..12, 26..30]
        );
    }

    #[test]
    fn regex_with_captures() {
        let q = Query {
            regex: true,
            ..Query::plain(r"print\((\w+)\)")
        };
        let hay = "çık: print(ad)";
        assert_eq!(find(hay, &q), vec![5..14]);
        assert_eq!(expand("print(ad)", &q, "yaz($1)"), "yaz(ad)");
        let bad = Query {
            regex: true,
            ..Query::plain("(")
        };
        assert!(find_all("x", &bad, 10).is_err());
        let empty = Query {
            regex: true,
            ..Query::plain("x*")
        };
        assert_eq!(find("ab", &empty), Vec::<Range<usize>>::new());
    }

    #[test]
    fn limit_and_empty_query() {
        assert_eq!(find_all("aaaa", &Query::plain("a"), 2).unwrap().len(), 2);
        assert!(find("abc", &Query::plain("")).is_empty());
    }
}
