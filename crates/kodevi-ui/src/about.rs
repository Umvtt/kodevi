//! "Kodevi hakkında": the open-source works Kodevi bundles, read from
//! `THIRD_PARTY_NOTICES.md` when Kodevi is built, so the list in the app
//! and the file never disagree.

const NOTICES: &str = include_str!("../../../THIRD_PARTY_NOTICES.md");

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// `licenses/rust.html` next to kodevi.exe, where the installer and the
/// portable zip put the full license texts of the Rust libraries (made by
/// `cargo about` in CI, see about.toml). `None` in a build run from source.
pub fn rust_licenses() -> Option<&'static Path> {
    static FOUND: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOUND
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            rust_licenses_in(exe.parent()?)
        })
        .as_deref()
}

fn rust_licenses_in(dir: &Path) -> Option<PathBuf> {
    let path = dir.join("licenses").join("rust.html");
    path.is_file().then_some(path)
}

/// Opens a file Kodevi ships with the program Windows uses for it (for
/// `rust.html`, the web browser). The page loads nothing from the internet.
pub fn open(path: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(path)
        .spawn()
        .map(|_| ())
}

/// Opens the folder of a file the student just saved, with the file
/// picked where the file manager can do that (D-145).
pub fn reveal(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Explorer reads `/select,"…"` itself, so the path goes in its
        // own quotes (a Windows path holds no `"`), not Rust's.
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()
            .map(|_| ())
    }
    #[cfg(not(windows))]
    {
        let folder = path.parent().unwrap_or(path);
        std::process::Command::new("xdg-open")
            .arg(folder)
            .spawn()
            .map(|_| ())
    }
}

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
    use super::{credits, notices, rust_licenses_in};

    #[test]
    fn the_license_page_is_found_next_to_the_program() {
        let dir = crate::recovery::tests::temp_root("hakkinda-lisans");
        assert_eq!(rust_licenses_in(&dir), None);
        std::fs::create_dir_all(dir.join("licenses")).unwrap();
        std::fs::write(dir.join("licenses").join("rust.html"), "<html></html>").unwrap();
        assert_eq!(
            rust_licenses_in(&dir),
            Some(dir.join("licenses").join("rust.html"))
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_cargo_about_template_and_config_are_in_the_repository() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let template = std::fs::read_to_string(root.join("packaging/about.hbs")).unwrap();
        // The page must load nothing from the internet (docs/AG-ISTEKLERI.md).
        for remote in ["http://", "https://", "src=", "@import"] {
            assert!(!template.contains(remote), "{remote}");
        }
        // The accepted licenses are the allow-list of deny.toml.
        let list = |file: &str| -> Vec<String> {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let start = text.find(if file == "deny.toml" {
                "allow = ["
            } else {
                "accepted = ["
            });
            let text = &text[start.unwrap()..];
            let text = &text[..text.find(']').unwrap()];
            let mut names: Vec<String> = text
                .lines()
                .skip(1)
                .map(str::trim)
                .filter(|l| l.starts_with('"'))
                .map(|l| l.trim_end_matches(',').trim_matches('"').to_string())
                .collect();
            names.sort();
            names
        };
        assert_eq!(list("about.toml"), list("deny.toml"));
    }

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
