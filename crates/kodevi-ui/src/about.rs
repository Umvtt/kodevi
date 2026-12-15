//! "Kodevi hakkında": the open-source works Kodevi bundles, read from
//! `THIRD_PARTY_NOTICES.md` when Kodevi is built, so the list in the app
//! and the file never disagree.

const NOTICES: &str = include_str!("../../../THIRD_PARTY_NOTICES.md");

/// Each bundled work and its license, in the file's order, in Turkish: the
/// notes in brackets are left out and the few English words translated.
pub fn credits() -> Vec<(String, String)> {
    notices()
        .into_iter()
        .map(|(part, license)| {
            let part = part.split(" (").next().unwrap_or(part);
            (turkish(part), turkish(license))
        })
        .collect()
}

/// The English words of the notices table and their Turkish.
const WORDS: [(&str, &str); 4] = [
    ("Lucide icons", "Lucide simgeleri"),
    ("BSD-style", "BSD benzeri"),
    (" or public domain", " ya da kamu malı"),
    ("Public domain", "Kamu malı"),
];

fn turkish(text: &str) -> String {
    let mut text = text.replace('`', "");
    for (english, turkish) in WORDS {
        text = text.replace(english, turkish);
    }
    text
}

/// The table's rows as written: work and license.
fn notices() -> Vec<(&'static str, &'static str)> {
    NOTICES
        .lines()
        .filter(|line| {
            line.starts_with("| ") && !line.starts_with("| Part ") && !line.starts_with("| ---")
        })
        .filter_map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            match cells.as_slice() {
                [part, _version, license, ..] if !part.is_empty() => Some((*part, *license)),
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{credits, notices};

    #[test]
    fn every_bundled_work_is_credited_with_its_license() {
        assert_eq!(credits().len(), notices().len());
        let list = credits();
        assert!(list.len() >= 5, "{list:?}");
        assert!(
            list.iter()
                .all(|(part, license)| !part.is_empty() && !license.is_empty())
        );
        for name in ["IBM Plex Sans", "JetBrains Mono", "Lucide", "Python"] {
            assert!(
                list.iter().any(|(part, _)| part.starts_with(name)),
                "{name} is missing"
            );
        }
    }

    #[test]
    fn the_credits_are_in_turkish() {
        for (part, license) in credits() {
            for text in [&part, &license] {
                assert!(!text.contains('`'), "{text}");
                for english in ["with ", "icons", "-style", "Public", " or "] {
                    assert!(!text.contains(english), "{text}");
                }
            }
        }
    }
}
