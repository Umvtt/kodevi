//! Hata Defteri: the kinds of error met on this computer, how often and
//! when last, kept in `ayarlar.toml` next to `gorulen-hatalar` (D-051,
//! D-066). Only rule ids, counts and days are kept: no code, no file
//! names. Nothing is ever sent anywhere.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One kind of error (a rule id) in the notebook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Entry {
    /// How many cards of this kind appeared.
    pub sayi: u32,
    /// The day it first appeared, `YYYY-MM-DD`.
    pub ilk: String,
    /// The day it last appeared, `YYYY-MM-DD`.
    pub son: String,
}

/// Rule id → entry.
pub type Notebook = BTreeMap<String, Entry>;

/// At most this many kinds are kept; the ones met longest ago go first.
/// Far more than there are rules, so it only guards a damaged file.
const MAX_KINDS: usize = 400;

/// A calendar day, as days since 1970-01-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(pub i64);

impl Day {
    /// Today on the computer's local clock (see [`crate::clock`]), so a
    /// mistake made at 01:00 in Türkiye counts as today, not yesterday.
    pub fn today() -> Self {
        Day(crate::clock::local_days())
    }

    /// `(year, month, day)`, from Howard Hinnant's `civil_from_days`.
    pub fn date(self) -> (i64, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = yoe + era * 400 + i64::from(month <= 2);
        (year, month, day)
    }

    /// From a year, month and day (`days_from_civil`).
    pub fn from_date(year: i64, month: u32, day: u32) -> Self {
        let year = year - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let yoe = year.rem_euclid(400);
        let month = i64::from(month);
        let doy =
            (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Day(era * 146_097 + doe - 719_468)
    }

    pub fn key(self) -> String {
        let (y, m, d) = self.date();
        format!("{y:04}-{m:02}-{d:02}")
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.splitn(3, '-');
        let year = parts.next()?.parse().ok()?;
        let month: u32 = parts.next()?.parse().ok()?;
        let day: u32 = parts.next()?.parse().ok()?;
        ((1..=12).contains(&month) && (1..=31).contains(&day))
            .then(|| Self::from_date(year, month, day))
    }

    /// `15.12.2026`, as dates are written in Türkiye.
    pub fn turkish(self) -> String {
        let (y, m, d) = self.date();
        format!("{d:02}.{m:02}.{y}")
    }
}

/// Counts one card of `rule` on `today`.
pub fn record(notebook: &mut Notebook, rule: &str, today: Day) {
    let key = today.key();
    notebook
        .entry(rule.to_string())
        .and_modify(|e| {
            e.sayi = e.sayi.saturating_add(1);
            e.son.clone_from(&key);
        })
        .or_insert(Entry {
            sayi: 1,
            ilk: key.clone(),
            son: key,
        });
    while notebook.len() > MAX_KINDS {
        let oldest = notebook
            .iter()
            .min_by_key(|(_, e)| Day::parse(&e.son))
            .map(|(rule, _)| rule.clone());
        match oldest {
            Some(rule) => notebook.remove(&rule),
            None => break,
        };
    }
}

/// The groups the notebook is shown in, by the rule's folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// `sozdizimi/…`: Python could not read the code.
    Yazim,
    /// `calisma-zamani/…`: the program stopped while running.
    Calisirken,
    /// Everything else.
    Diger,
}

impl Group {
    pub fn of(rule: &str) -> Self {
        match rule.split('/').next() {
            Some("sozdizimi") => Group::Yazim,
            Some("calisma-zamani") => Group::Calisirken,
            _ => Group::Diger,
        }
    }
}

/// The entries in groups, each group's most frequent kinds first (then the
/// most recent).
pub fn grouped(notebook: &Notebook) -> Vec<(Group, Vec<(&str, &Entry)>)> {
    let mut groups: BTreeMap<Group, Vec<(&str, &Entry)>> = BTreeMap::new();
    for (rule, entry) in notebook {
        groups
            .entry(Group::of(rule))
            .or_default()
            .push((rule.as_str(), entry));
    }
    groups
        .into_iter()
        .map(|(group, mut entries)| {
            entries.sort_by(|a, b| {
                b.1.sayi
                    .cmp(&a.1.sayi)
                    .then_with(|| b.1.son.cmp(&a.1.son))
                    .then_with(|| a.0.cmp(b.0))
            });
            (group, entries)
        })
        .collect()
}

/// When a kind was last seen, relative to `today`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    Today,
    Yesterday,
    DaysAgo(i64),
    LastWeek,
    On(Day),
}

pub fn seen(entry: &Entry, today: Day) -> Option<Seen> {
    let day = Day::parse(&entry.son)?;
    Some(match today.0 - day.0 {
        ..=0 => Seen::Today,
        1 => Seen::Yesterday,
        n @ 2..=6 => Seen::DaysAgo(n),
        7..=13 => Seen::LastWeek,
        _ => Seen::On(day),
    })
}

/// The last 7 days: how many kinds appeared, and how many of those for the
/// first time.
pub fn week(notebook: &Notebook, today: Day) -> (usize, usize) {
    let recent = |text: &str| Day::parse(text).is_some_and(|d| today.0 - d.0 < 7);
    let kinds = notebook.values().filter(|e| recent(&e.son)).count();
    let new = notebook.values().filter(|e| recent(&e.ilk)).count();
    (kinds, new)
}

/// Text from a rule with its `{placeholders}` (which need a real error) set
/// to "…", so the notebook can show a rule's own words.
pub fn without_placeholders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end)
                if !after[..end].is_empty()
                    && after[..end]
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c == '_') =>
            {
                out.push_str(&rest[..start]);
                out.push('…');
                rest = &after[end + 1..];
            }
            _ => {
                out.push_str(&rest[..=start]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn has_placeholders(text: &str) -> bool {
    without_placeholders(text) != text
}

/// What the notebook shows for one kind: the rule's title, why it happens
/// and a tiny lesson, all in the rule's own words with no placeholders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lesson {
    pub title: String,
    pub neden: String,
    /// The first "what to do" step that needs no real error.
    pub tip: Option<String>,
    /// A wrong and a right example, when the rule has both.
    pub example: Option<(String, String)>,
}

/// A rule's title without its placeholders. A title that starts with a
/// line number ("{satir}. satırın altı…") reads "Bir satırın altı…".
fn title(text: &str) -> String {
    if let Some(start) = text.strip_prefix('{')
        && let Some((name, rest)) = start.split_once('}')
        && name.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        && let Some(rest) = rest.strip_prefix(". ")
    {
        return format!("Bir {}", without_placeholders(rest));
    }
    without_placeholders(text)
}

pub fn lesson(rule: &str) -> Option<Lesson> {
    let (rules, _) = kodevi_errors::rule::all();
    let rule = &rules.iter().find(|r| r.rule.id == rule)?.rule;
    let example = match (&rule.yanlis, &rule.dogru) {
        (Some(wrong), Some(right)) if !has_placeholders(wrong) && !has_placeholders(right) => {
            Some((wrong.clone(), right.clone()))
        }
        _ => None,
    };
    Some(Lesson {
        title: rule.defter.clone().unwrap_or_else(|| title(&rule.title)),
        neden: rule
            .defter_neden
            .clone()
            .unwrap_or_else(|| without_placeholders(&rule.neden)),
        tip: rule
            .defter_ipucu
            .as_ref()
            .or_else(|| rule.ne_yapmali.iter().find(|step| !has_placeholders(step)))
            .cloned(),
        example,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_notebook_name_reads_without_gaps() {
        let (rules, _) = kodevi_errors::rule::all();
        for rule in rules.iter() {
            let lesson = lesson(&rule.rule.id).unwrap();
            // The reason and the tip read without gaps too (D-131, D-132).
            let texts = [
                Some(&lesson.title),
                Some(&lesson.neden),
                lesson.tip.as_ref(),
            ];
            for text in texts.into_iter().flatten() {
                assert!(
                    !text.contains('…') && !has_placeholders(text),
                    "{}: {text}",
                    rule.rule.id
                );
            }
        }
        assert_eq!(
            lesson("calisma-zamani/isim-tanimsiz").unwrap().title,
            "Bir ad henüz tanımlanmadı"
        );
    }

    #[test]
    fn days_round_trip_through_dates() {
        assert_eq!(Day(0).key(), "1970-01-01");
        assert_eq!(Day::parse("2026-12-15").unwrap().key(), "2026-12-15");
        assert_eq!(Day::parse("2024-02-29").unwrap().key(), "2024-02-29");
        assert_eq!(
            Day::parse("2024-03-01").unwrap().0 - Day::parse("2024-02-28").unwrap().0,
            2
        );
        assert_eq!(Day::parse("2026-12-15").unwrap().turkish(), "15.12.2026");
        for bad in ["", "2026-13-01", "2026-12", "dün", "2026-00-10"] {
            assert_eq!(Day::parse(bad), None, "{bad}");
        }
        for n in -800..800 {
            let day = Day(20_000 + n * 37);
            assert_eq!(Day::parse(&day.key()), Some(day));
        }
    }

    #[test]
    fn recording_counts_and_remembers_first_and_last_day() {
        let mut notebook = Notebook::new();
        let monday = Day::parse("2026-12-14").unwrap();
        let tuesday = Day(monday.0 + 1);
        record(&mut notebook, "sozdizimi/iki-nokta-eksik", monday);
        record(&mut notebook, "sozdizimi/iki-nokta-eksik", tuesday);
        record(&mut notebook, "calisma-zamani/sifira-bolme", tuesday);
        let entry = &notebook["sozdizimi/iki-nokta-eksik"];
        assert_eq!(
            (entry.sayi, entry.ilk.as_str(), entry.son.as_str()),
            (2, "2026-12-14", "2026-12-15")
        );
        assert_eq!(notebook.len(), 2);
    }

    #[test]
    fn a_damaged_file_with_too_many_kinds_is_trimmed_oldest_first() {
        let mut notebook = Notebook::new();
        for i in 0..MAX_KINDS {
            notebook.insert(
                format!("genel/k{i}"),
                Entry {
                    sayi: 1,
                    ilk: Day(20_000 + i as i64).key(),
                    son: Day(20_000 + i as i64).key(),
                },
            );
        }
        record(&mut notebook, "genel/yeni", Day(30_000));
        assert_eq!(notebook.len(), MAX_KINDS);
        assert!(!notebook.contains_key("genel/k0"));
        assert!(notebook.contains_key("genel/yeni"));
    }

    #[test]
    fn groups_put_the_most_frequent_first() {
        let mut notebook = Notebook::new();
        let day = Day(20_000);
        for _ in 0..3 {
            record(&mut notebook, "calisma-zamani/sifira-bolme", day);
        }
        record(&mut notebook, "calisma-zamani/isim-tanimsiz", day);
        record(&mut notebook, "sozdizimi/iki-nokta-eksik", day);
        record(&mut notebook, "genel/bilinmeyen", day);
        let groups = grouped(&notebook);
        let shape: Vec<(Group, Vec<&str>)> = groups
            .iter()
            .map(|(g, e)| (*g, e.iter().map(|(r, _)| *r).collect()))
            .collect();
        assert_eq!(
            shape,
            [
                (Group::Yazim, vec!["sozdizimi/iki-nokta-eksik"]),
                (
                    Group::Calisirken,
                    vec![
                        "calisma-zamani/sifira-bolme",
                        "calisma-zamani/isim-tanimsiz"
                    ]
                ),
                (Group::Diger, vec!["genel/bilinmeyen"]),
            ]
        );
    }

    #[test]
    fn last_seen_and_the_week_are_relative_to_today() {
        let today = Day(20_100);
        let entry = |ilk: i64, son: i64| Entry {
            sayi: 1,
            ilk: Day(today.0 - ilk).key(),
            son: Day(today.0 - son).key(),
        };
        assert_eq!(seen(&entry(0, 0), today), Some(Seen::Today));
        assert_eq!(seen(&entry(1, 1), today), Some(Seen::Yesterday));
        assert_eq!(seen(&entry(4, 4), today), Some(Seen::DaysAgo(4)));
        assert_eq!(seen(&entry(9, 9), today), Some(Seen::LastWeek));
        assert_eq!(
            seen(&entry(40, 40), today),
            Some(Seen::On(Day(today.0 - 40)))
        );
        let notebook: Notebook = [
            ("a".to_string(), entry(30, 2)),  // old kind, seen again this week
            ("b".to_string(), entry(3, 3)),   // new this week
            ("c".to_string(), entry(30, 20)), // not this week
        ]
        .into();
        assert_eq!(week(&notebook, today), (2, 1));
    }

    #[test]
    fn placeholders_become_dots() {
        assert_eq!(
            without_placeholders("'{f}' fonksiyonuna eksik değer verdin"),
            "'…' fonksiyonuna eksik değer verdin"
        );
        assert_eq!(
            without_placeholders("{deger} sayıya çevrilemez"),
            "… sayıya çevrilemez"
        );
        // Braces that are code, not placeholders, stay.
        assert_eq!(without_placeholders("d = {1: 2}"), "d = {1: 2}");
        assert_eq!(without_placeholders("`{}`"), "`{}`");
        assert!(!has_placeholders("print(topla(5, 3))"));
    }

    #[test]
    fn a_title_that_starts_with_a_line_number_reads_naturally() {
        assert_eq!(
            title("{satir}. satırın altı içeride olmalı"),
            "Bir satırın altı içeride olmalı"
        );
        assert_eq!(title("'{ad}' henüz tanımlanmadı"), "'…' henüz tanımlanmadı");
        assert_eq!(
            lesson("sozdizimi/girinti-bekleniyor").unwrap().title,
            "Bir satırın altı içeride olmalı"
        );
    }

    #[test]
    fn every_rule_gives_a_lesson_with_no_placeholders_left() {
        let (rules, _) = kodevi_errors::rule::all();
        assert!(rules.len() > 100);
        for compiled in rules {
            let lesson = lesson(&compiled.rule.id).expect("a lesson");
            for text in [&lesson.title, &lesson.neden] {
                assert!(!has_placeholders(text), "{}: {text}", compiled.rule.id);
            }
            if let Some(tip) = &lesson.tip {
                assert!(!has_placeholders(tip));
            }
            assert!(!lesson.title.is_empty(), "{}", compiled.rule.id);
        }
        assert_eq!(lesson("yok/boyle-bir-kural"), None);
    }
}
