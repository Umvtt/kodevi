//! The bundled example programs shown on the welcome screen and in the
//! file panel.

use kodevi_i18n::t;

pub struct Example {
    pub file_name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub code: &'static str,
}

/// All examples, in the order a student would meet the ideas in class.
pub fn all() -> [Example; 8] {
    [
        Example {
            file_name: "toplam-1-n.py",
            title: t!("ornek.toplam"),
            description: t!("ornek.toplam-aciklama"),
            code: include_str!("../../../examples/toplam-1-n.py"),
        },
        Example {
            file_name: "not-hesaplama.py",
            title: t!("ornek.not"),
            description: t!("ornek.not-aciklama"),
            code: include_str!("../../../examples/not-hesaplama.py"),
        },
        Example {
            file_name: "sayi-tahmin.py",
            title: t!("ornek.tahmin"),
            description: t!("ornek.tahmin-aciklama"),
            code: include_str!("../../../examples/sayi-tahmin.py"),
        },
        Example {
            file_name: "carpim-tablosu.py",
            title: t!("ornek.carpim"),
            description: t!("ornek.carpim-aciklama"),
            code: include_str!("../../../examples/carpim-tablosu.py"),
        },
        Example {
            file_name: "asal-mi.py",
            title: t!("ornek.asal"),
            description: t!("ornek.asal-aciklama"),
            code: include_str!("../../../examples/asal-mi.py"),
        },
        Example {
            file_name: "faktoriyel.py",
            title: t!("ornek.faktoriyel"),
            description: t!("ornek.faktoriyel-aciklama"),
            code: include_str!("../../../examples/faktoriyel.py"),
        },
        Example {
            file_name: "kaplumbaga-yildiz.py",
            title: t!("ornek.kaplumbaga"),
            description: t!("ornek.kaplumbaga-aciklama"),
            code: include_str!("../../../examples/kaplumbaga-yildiz.py"),
        },
        Example {
            file_name: "tiklama-sayaci.py",
            title: t!("ornek.sayac"),
            description: t!("ornek.sayac-aciklama"),
            code: include_str!("../../../examples/tiklama-sayaci.py"),
        },
    ]
}

/// Example indexes sorted by file name in Turkish alphabetical order, for
/// the file panel.
pub fn sorted_by_file_name() -> Vec<usize> {
    let examples = all();
    let mut order: Vec<usize> = (0..examples.len()).collect();
    order.sort_by(|&a, &b| {
        kodevi_i18n::collate::compare(examples[a].file_name, examples[b].file_name)
    });
    order
}

/// The main program of each example as a laid-out flowchart, for the
/// gallery's pictures. Worked out once: the examples never change.
pub fn flowchart(
    index: usize,
) -> Option<&'static (kodevi_akis::chart::Diagram, kodevi_akis::layout::Layout)> {
    use kodevi_akis::layout::{Metrics, Words, layout};
    static CHARTS: std::sync::OnceLock<
        Vec<Option<(kodevi_akis::chart::Diagram, kodevi_akis::layout::Layout)>>,
    > = std::sync::OnceLock::new();
    CHARTS
        .get_or_init(|| {
            all()
                .iter()
                .map(|example| {
                    let chart = kodevi_akis::chart::chart(example.code);
                    let diagram = chart.diagrams.into_iter().find(|d| d.function.is_none())?;
                    let laid = layout(&diagram, Words::Turkish, Metrics::default());
                    Some((diagram, laid))
                })
                .collect()
        })
        .get(index)?
        .as_ref()
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_example_has_a_flowchart_to_show() {
        for index in 0..super::all().len() {
            let (diagram, layout) = super::flowchart(index).expect("a main program");
            assert!(!diagram.nodes.is_empty(), "example {index}");
            assert!(layout.width > 0.0 && layout.height > 0.0, "example {index}");
        }
    }
}
