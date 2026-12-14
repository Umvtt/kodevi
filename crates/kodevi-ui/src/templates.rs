//! Hazır kalıplar: small, common programs a student adds to a flowchart in
//! one go from the "+" chooser (master prompt, section 9, "Templates").
//!
//! The code is written with four spaces per level; it goes into the file
//! with the file's own indentation (`kodevi_akis::edit::Step::Lines`).

use kodevi_i18n::t;

pub struct Template {
    pub name: &'static str,
    pub about: &'static str,
    /// Python, one statement per line.
    pub code: &'static str,
}

/// All templates, from the simplest.
pub fn all() -> [Template; 6] {
    [
        Template {
            name: t!("kalip.tek-cift"),
            about: t!("kalip.tek-cift-aciklama"),
            code: t!("kalip.tek-cift-kod"),
        },
        Template {
            name: t!("kalip.say"),
            about: t!("kalip.say-aciklama"),
            code: t!("kalip.say-kod"),
        },
        Template {
            name: t!("kalip.sayac"),
            about: t!("kalip.sayac-aciklama"),
            code: t!("kalip.sayac-kod"),
        },
        Template {
            name: t!("kalip.toplam"),
            about: t!("kalip.toplam-aciklama"),
            code: t!("kalip.toplam-kod"),
        },
        Template {
            name: t!("kalip.en-buyuk"),
            about: t!("kalip.en-buyuk-aciklama"),
            code: t!("kalip.en-buyuk-kod"),
        },
        Template {
            name: t!("kalip.sor"),
            about: t!("kalip.sor-aciklama"),
            code: t!("kalip.sor-kod"),
        },
    ]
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
            let chart = kodevi_akis::chart::chart(template.code);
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
}
