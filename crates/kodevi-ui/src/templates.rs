//! Hazır kalıplar: small, common programs a student adds to a flowchart in
//! one go from the "+" chooser (master prompt, section 9, "Templates").
//!
//! The code is written with four spaces per level; it goes into the file
//! with the file's own indentation (`kodevi_akis::edit::Step::Lines`).

use kodevi_i18n::t;

pub struct Template {
    pub name: &'static str,
    pub about: &'static str,
    /// The one place to change once it is in, in words that fit both the
    /// Turkish and the Python names on the symbols.
    pub change: &'static str,
    /// Python, one statement per line, with `\n` line ends whatever the
    /// checkout did to the catalog (git on Windows writes `\r\n`).
    pub code: String,
}

/// All templates, from the simplest.
pub fn all() -> [Template; 6] {
    [
        Template {
            name: t!("kalip.tek-cift"),
            about: t!("kalip.tek-cift-aciklama"),
            change: t!("kalip.tek-cift-degistir"),
            code: lines(t!("kalip.tek-cift-kod")),
        },
        Template {
            name: t!("kalip.say"),
            about: t!("kalip.say-aciklama"),
            change: t!("kalip.say-degistir"),
            code: lines(t!("kalip.say-kod")),
        },
        Template {
            name: t!("kalip.sayac"),
            about: t!("kalip.sayac-aciklama"),
            change: t!("kalip.sayac-degistir"),
            code: lines(t!("kalip.sayac-kod")),
        },
        Template {
            name: t!("kalip.toplam"),
            about: t!("kalip.toplam-aciklama"),
            change: t!("kalip.toplam-degistir"),
            code: lines(t!("kalip.toplam-kod")),
        },
        Template {
            name: t!("kalip.en-buyuk"),
            about: t!("kalip.en-buyuk-aciklama"),
            change: t!("kalip.en-buyuk-degistir"),
            code: lines(t!("kalip.en-buyuk-kod")),
        },
        Template {
            name: t!("kalip.sor"),
            about: t!("kalip.sor-aciklama"),
            change: t!("kalip.sor-degistir"),
            code: lines(t!("kalip.sor-kod")),
        },
    ]
}

fn lines(text: &str) -> String {
    text.replace("\r\n", "\n")
}

impl Template {
    pub fn step(&self) -> kodevi_akis::edit::Step {
        kodevi_akis::edit::Step::Lines {
            lines: self.code.lines().map(str::to_string).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every template is correct Python that draws without a note.
    #[test]
    fn templates_are_tidy_programs() {
        for template in all() {
            let chart = kodevi_akis::chart::chart(&template.code);
            assert!(chart.problems.is_empty(), "{}", template.name);
            let functions = Default::default();
            for diagram in &chart.diagrams {
                assert_eq!(
                    kodevi_akis::check::check(diagram, &functions),
                    [],
                    "{}",
                    template.name
                );
            }
            assert!(!template.code.contains('\r'), "{}", template.name);
            assert!(
                template.code.lines().all(|l| {
                    let body = l.trim_start_matches(' ');
                    (l.len() - body.len()) % 4 == 0 && !l.starts_with('\t')
                }),
                "{}",
                template.name
            );
        }
    }

    /// Each "change it" line points at something the added code has.
    #[test]
    fn the_change_lines_name_what_is_in_the_code() {
        let [tek_cift, say, sayac, toplam, en_buyuk, sor] = all();
        let has = |template: &Template, parts: &[&str]| {
            assert!(!template.change.starts_with("kalip."), "{}", template.name);
            for part in parts {
                assert!(template.code.contains(part), "{}: {part}", template.name);
            }
        };
        has(&tek_cift, &["\"Çift\"", "\"Tek\""]);
        // The loop's Bitiş box shows 10, the last number written.
        has(&say, &["range(1, 11)"]);
        let chart = kodevi_akis::chart::chart(&say.code);
        assert!(
            chart.diagrams[0]
                .nodes
                .iter()
                .any(|n| n.turkish == "i = 1 … 10")
        );
        has(&sayac, &["i <= 5"]);
        has(&toplam, &["toplam = 0", "toplam + i"]);
        assert_eq!(en_buyuk.code.matches(" > ").count(), 2);
        has(&en_buyuk, &["\"En büyük:\""]);
        has(&sor, &["\"12\""]);
    }
}
