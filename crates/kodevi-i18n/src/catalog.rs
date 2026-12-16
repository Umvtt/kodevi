//! The text catalog: every word the student sees, stored by key.
//!
//! The Turkish texts live in `locales/tr.toml`. UI code never contains a
//! Turkish sentence; it asks for a key with the [`t!`](crate::t) macro:
//!
//! ```
//! use kodevi_i18n::t;
//! assert_eq!(t!("uygulama.ad"), "Kodevi");
//! let text = t!("ust.ad-var", ad = "Oyun");
//! assert!(text.starts_with("Oyun adında"));
//! ```
//!
//! Placeholders are written `{ad}` in the catalog. Write `{{` and `}}` for a
//! literal brace. Tests in this crate check that every key used in the code
//! exists, that every key in the catalog is used, and that the placeholders
//! given in the code match the ones in the text.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Write as _};
use std::sync::LazyLock;

/// The Turkish catalog, parsed once on first use.
static TURKISH: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::parse(include_str!("../locales/tr.toml"))
        .expect("locales/tr.toml is checked by the tests and must parse")
});

/// Returns the catalog the app uses. Only Turkish exists for now.
pub fn catalog() -> &'static Catalog {
    &TURKISH
}

/// Looks up a text without placeholders. Prefer the [`t!`](crate::t) macro.
///
/// A missing key returns the key itself, so a mistake shows up as a visible
/// odd word instead of a crash. The tests make sure this never ships.
pub fn text(key: &str) -> &str {
    catalog().get(key).unwrap_or(key)
}

/// Looks up a text and fills its placeholders. Prefer the [`t!`](crate::t) macro.
pub fn text_with(key: &str, args: &[(&str, &dyn Display)]) -> String {
    fill(text(key), args)
}

/// Looks up a user-visible text by key, optionally filling placeholders.
///
/// `t!("anahtar")` returns `&'static str`, and
/// `t!("anahtar", ad = deger)` returns a `String`.
#[macro_export]
macro_rules! t {
    ($key:literal) => {
        $crate::catalog::text($key)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::catalog::text_with(
            $key,
            &[$((stringify!($name), &$value as &dyn ::std::fmt::Display)),+],
        )
    };
}

/// A set of texts for one language, by key.
#[derive(Debug, Default)]
pub struct Catalog {
    entries: BTreeMap<String, String>,
}

/// A problem found while reading a catalog file.
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("the catalog is not valid TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("key `{0}` must hold a text, not a number or a list")]
    NotText(String),
    #[error("key `{key}` has a broken placeholder: {reason}")]
    BadPlaceholder { key: String, reason: String },
}

impl Catalog {
    /// Parses a catalog. Nested TOML tables become dotted keys, so
    /// `[durum]` + `satir = "..."` is the key `durum.satir`.
    pub fn parse(source: &str) -> Result<Self, CatalogError> {
        let table: toml::Table = source.parse()?;
        let mut entries = BTreeMap::new();
        flatten("", &table, &mut entries)?;
        for (key, value) in &entries {
            placeholders(value).map_err(|reason| CatalogError::BadPlaceholder {
                key: key.clone(),
                reason,
            })?;
        }
        Ok(Self { entries })
    }

    /// Returns the text for a key, if it exists.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// All keys and texts, in key order.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

fn flatten(
    prefix: &str,
    table: &toml::Table,
    out: &mut BTreeMap<String, String>,
) -> Result<(), CatalogError> {
    for (name, value) in table {
        let key = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}.{name}")
        };
        match value {
            toml::Value::String(text) => {
                out.insert(key, text.clone());
            }
            toml::Value::Table(inner) => flatten(&key, inner, out)?,
            _ => return Err(CatalogError::NotText(key)),
        }
    }
    Ok(())
}

/// Returns the placeholder names used in a text, such as `{ad}`.
pub fn placeholders(text: &str) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '{' => {
                let mut name = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) if c.is_alphanumeric() || c == '_' => name.push(c),
                        Some(c) => return Err(format!("unexpected `{c}` inside a placeholder")),
                        None => return Err("a `{` is never closed".to_string()),
                    }
                }
                if name.is_empty() {
                    return Err("empty placeholder `{}`".to_string());
                }
                names.insert(name);
            }
            '}' => return Err("a `}` has no matching `{` (write `}}` for a brace)".to_string()),
            _ => {}
        }
    }
    Ok(names)
}

/// Fills `{name}` placeholders. Unknown placeholders are left as they are,
/// so a missing value is visible instead of silently empty.
pub fn fill(template: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let name: String = chars.by_ref().take_while(|&c| c != '}').collect();
                match args.iter().find(|(n, _)| *n == name) {
                    Some((_, value)) => {
                        let _ = write!(out, "{value}");
                    }
                    None => {
                        out.push('{');
                        out.push_str(&name);
                        out.push('}');
                    }
                }
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_catalog_parses() {
        assert!(catalog().entries().count() > 0);
        for (key, value) in catalog().entries() {
            assert!(!value.trim().is_empty(), "key `{key}` has an empty text");
            assert_eq!(
                value.trim(),
                value,
                "key `{key}` has spaces around its text"
            );
        }
    }

    #[test]
    fn nested_tables_become_dotted_keys() {
        let c = Catalog::parse("[a]\nb = \"x\"\n[a.c]\nd = \"y\"").unwrap();
        assert_eq!(c.get("a.b"), Some("x"));
        assert_eq!(c.get("a.c.d"), Some("y"));
    }

    #[test]
    fn rejects_non_text_values() {
        assert!(matches!(
            Catalog::parse("a = 1"),
            Err(CatalogError::NotText(_))
        ));
    }

    #[test]
    fn finds_placeholders() {
        let names = placeholders("{satir}. satırda '{ad}' {{ok}}").unwrap();
        assert_eq!(names.into_iter().collect::<Vec<_>>(), ["ad", "satir"]);
        assert!(placeholders("{açık").is_err());
        assert!(placeholders("{}").is_err());
        assert!(placeholders("tek }").is_err());
        assert!(placeholders("{a b}").is_err());
    }

    #[test]
    fn fills_placeholders() {
        let text = fill(
            "{satir}. satırda '{ad}' {{x}}",
            &[("satir", &12), ("ad", &"toplm")],
        );
        assert_eq!(text, "12. satırda 'toplm' {x}");
        assert_eq!(fill("{eksik} kaldı", &[]), "{eksik} kaldı");
    }

    #[test]
    fn macro_returns_text() {
        assert_eq!(crate::t!("uygulama.ad"), "Kodevi");
        assert_eq!(
            crate::t!("ust.ad-var", ad = "Oyun"),
            "Oyun adında bir program zaten var. Başka bir ad dene."
        );
    }
}
