//! What Kodevi remembers between runs, in two small TOML files in its data
//! folder: the student's choices (`ayarlar.toml`) and the files that were
//! open, plus the recently opened ones (`oturum.toml`).
//!
//! A missing or broken file is never an error: Kodevi starts with defaults,
//! and the file is written again at the next change.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const SETTINGS: &str = "ayarlar.toml";
const SESSION: &str = "oturum.toml";

/// How many recently opened files are kept.
pub const RECENT_LIMIT: usize = 8;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    /// The theme the student picked; empty means "follow Windows".
    pub tema: Option<String>,
    /// Code font size in pixels.
    pub kod_boyutu: Option<f32>,
    /// One indentation level: "4", "2" (spaces) or "sekme".
    pub girinti: Option<String>,
    /// Close brackets and quotes automatically.
    pub otomatik_kapat: Option<bool>,
    /// Show an İpucu before running code that deletes files or runs
    /// commands.
    pub riskli_kod_ipucu: Option<bool>,
    /// Suggest words while the student types code (the default: yes).
    pub kod_onerileri: Option<bool>,
    /// How programs are shown: "akis" (the flowchart, the default) or "kod".
    pub gorunum: Option<String>,
    /// What flowchart symbols say: "turkce" (the default) or "python".
    pub akis_yazi: Option<String>,
    /// The format of the last flowchart export: "png" (the default), "pdf"
    /// or "svg".
    pub disa_aktar: Option<String>,
    /// Whether exports get the title and name lines (the default: yes).
    /// The name, class and number themselves are never saved: school
    /// computers are shared (D-044).
    pub disa_aktar_baslik: Option<bool>,
    /// The PNG size, when not the normal one ("buyuk").
    pub png_boyutu: Option<String>,
    /// PNGs saved without a white background.
    pub png_saydam: Option<bool>,
    /// The kinds of error (rule ids) the student has already met, so the
    /// first card of a new kind can say that meeting it is normal. Kept on
    /// this computer only.
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub gorulen_hatalar: std::collections::BTreeSet<String>,
    /// Hata Defteri: for each kind of error, how many times and on which
    /// days it was first and last met. Kept on this computer only.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub hata_defteri: crate::notebook::Notebook,
    /// Alıştırmalar whose every check passed on this computer, by id.
    #[serde(skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub alistirmalar_cozulen: std::collections::BTreeSet<String>,
    /// The short tour at the first start was finished or skipped.
    pub tanitim: Option<bool>,
    /// `true` when the student turned on the small flowchart beside the
    /// code. Off when missing (D-081); before D-081 `false` meant hidden.
    pub onizleme: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Session {
    /// Files open in tabs, in tab order.
    pub acik: Vec<PathBuf>,
    /// Index into `acik` of the tab that was in front.
    pub etkin: Option<usize>,
    /// Recently opened or saved files, newest first.
    pub son: Vec<PathBuf>,
    /// The folder open in the file panel.
    pub klasor: Option<PathBuf>,
}

impl Session {
    /// Puts `path` first in the recent list.
    pub fn remember(&mut self, path: &Path) {
        self.son.retain(|p| p != path);
        self.son.insert(0, path.to_path_buf());
        self.son.truncate(RECENT_LIMIT);
    }
}

pub fn settings_path(root: &Path) -> PathBuf {
    root.join(SETTINGS)
}

pub fn session_path(root: &Path) -> PathBuf {
    root.join(SESSION)
}

pub fn load<T: Default + for<'de> Deserialize<'de>>(path: &Path) -> T {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| toml::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn to_bytes<T: Serialize>(value: &T) -> Vec<u8> {
    toml::to_string(value).unwrap_or_default().into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_round_trip_and_bad_files_give_defaults() {
        let root = crate::recovery::tests::temp_root("durum");
        let settings = Settings {
            tema: Some("gunduz".into()),
            kod_boyutu: Some(17.0),
            girinti: Some("sekme".into()),
            otomatik_kapat: Some(false),
            riskli_kod_ipucu: Some(false),
            kod_onerileri: Some(false),
            gorunum: Some("kod".into()),
            akis_yazi: Some("python".into()),
            disa_aktar: Some("pdf".into()),
            disa_aktar_baslik: Some(false),
            png_boyutu: Some("buyuk".into()),
            png_saydam: Some(true),
            tanitim: Some(true),
            onizleme: Some(false),
            gorulen_hatalar: ["sozdizimi/iki-nokta-eksik".to_string()].into(),
            alistirmalar_cozulen: ["tek-cift".to_string()].into(),
            hata_defteri: [(
                "sozdizimi/iki-nokta-eksik".to_string(),
                crate::notebook::Entry {
                    sayi: 3,
                    ilk: "2026-12-01".into(),
                    son: "2026-12-15".into(),
                },
            )]
            .into(),
        };
        let mut session = Session {
            acik: vec![PathBuf::from("/ödev/bir.py"), PathBuf::from("/iki.py")],
            etkin: Some(1),
            ..Session::default()
        };
        session.remember(Path::new("/iki.py"));
        std::fs::write(settings_path(&root), to_bytes(&settings)).unwrap();
        std::fs::write(session_path(&root), to_bytes(&session)).unwrap();
        assert_eq!(load::<Settings>(&settings_path(&root)), settings);
        assert_eq!(load::<Session>(&session_path(&root)), session);

        std::fs::write(settings_path(&root), "tema = [bozuk").unwrap();
        assert_eq!(load::<Settings>(&settings_path(&root)), Settings::default());
        assert_eq!(load::<Session>(&root.join("yok.toml")), Session::default());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn an_old_settings_file_still_reads() {
        // Written by 0.1.6, with keys later versions no longer use.
        let old = "tema = \"gunduz\"\nkod-boyutu = 18.0\ngirinti = \"2\"\n\
                   otomatik-kapat = false\nriskli-kod-ipucu = false\n\
                   gorunum = \"kod\"\nakis-yazi = \"python\"\nonizleme = false\n\
                   tanitim = true\nodev-ogretmen = true\n\n[eski-bolum]\nx = 1\n";
        let settings: Settings = toml::from_str(old).expect("reads");
        assert_eq!(settings.tema.as_deref(), Some("gunduz"));
        assert_eq!(settings.kod_boyutu, Some(18.0));
        assert_eq!(settings.girinti.as_deref(), Some("2"));
        assert_eq!(settings.otomatik_kapat, Some(false));
        assert_eq!(settings.akis_yazi.as_deref(), Some("python"));
        assert_eq!(settings.onizleme, Some(false));
        assert_eq!(settings.tanitim, Some(true));
    }

    #[test]
    fn the_recent_list_is_newest_first_without_repeats() {
        let mut session = Session::default();
        for i in 0..12 {
            session.remember(Path::new(&format!("/{i}.py")));
        }
        session.remember(Path::new("/5.py"));
        assert_eq!(session.son.len(), RECENT_LIMIT);
        assert_eq!(session.son[0], PathBuf::from("/5.py"));
        assert_eq!(session.son[1], PathBuf::from("/11.py"));
        assert_eq!(
            session.son.iter().filter(|p| p.ends_with("5.py")).count(),
            1
        );
    }
}
