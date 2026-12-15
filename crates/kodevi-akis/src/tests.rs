//! Whole-file checks: every example program and corpus program draws, and
//! the drawing reads the way a student expects.

use crate::chart::{Role, Shape, chart};
use crate::layout::{Metrics, Words, layout};

fn turkish(source: &str) -> Vec<String> {
    let c = chart(source);
    c.diagrams[0]
        .nodes
        .iter()
        .map(|n| n.turkish.clone())
        .collect()
}

#[test]
fn a_typical_homework_reads_like_the_textbook() {
    let source = "\
n = int(input(\"Kaça kadar? \"))
toplam = 0
for i in range(1, n + 1):
    toplam += i
if toplam >= 100 and n != 0:
    print(\"Büyük:\", toplam)
else:
    print(\"Küçük\")
";
    assert_eq!(
        turkish(source),
        [
            "Başla",
            "Oku: n (tam sayı)",
            "toplam ← 0",
            "i = 1 … n",
            "toplam ← toplam + i",
            "toplam ≥ 100 ve n ≠ 0 ?",
            "Yaz: \"Büyük:\", toplam",
            "Yaz: \"Küçük\"",
            "Bitir",
        ]
    );
}

#[test]
fn functions_get_their_own_diagrams_and_calls_are_subprograms() {
    let source = "\
def asal_mi(sayi):
    \"\"\"Asal mı?\"\"\"
    if sayi < 2:
        return False
    return True

class Kedi:
    def miyavla(self):
        print('miyav')

x = asal_mi(7)
";
    let c = chart(source);
    let titles: Vec<&str> = c.diagrams.iter().map(|d| d.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Ana program", "asal_mi(sayi)", "Kedi.miyavla(self)"]
    );
    let main = &c.diagrams[0];
    let call = main.nodes.iter().find(|n| n.role == Role::Call).unwrap();
    assert_eq!(call.shape, Shape::Subprogram);
    assert_eq!(call.calls.as_deref(), Some("asal_mi"));
    let f = &c.diagrams[1];
    assert_eq!(f.nodes[0].turkish, "Başla: asal_mi(sayi)");
    let returns: Vec<&str> = f
        .nodes
        .iter()
        .filter(|n| n.role == Role::Return)
        .map(|n| n.turkish.as_str())
        .collect();
    assert_eq!(returns, ["Döndür: Yanlış", "Döndür: Doğru"]);
    // Every path ends in a return, so there is no extra Bitir.
    assert!(!f.nodes.iter().any(|n| n.role == Role::End));
}

#[test]
fn lines_find_their_symbols() {
    let source = "a = 1\nwhile a < 5:\n    # yorum\n    a += 1\nprint(a)\n";
    let c = chart(source);
    let at = |line| {
        let (d, n) = c.node_at_line(line).unwrap();
        c.diagrams[d].nodes[n].python.clone()
    };
    assert_eq!(at(0), "a = 1");
    assert_eq!(at(1), "while a < 5");
    assert_eq!(at(2), "while a < 5");
    assert_eq!(at(3), "a += 1");
    assert_eq!(at(4), "print(a)");
}

/// The folders of real programs: the example gallery and the Hata
/// Yardımcısı corpora. Every one must draw without trouble.
#[test]
fn every_example_and_corpus_program_draws() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut count = 0;
    for folder in ["examples", "tests/hata-corpus", "tests/dogru-programlar"] {
        let Ok(entries) = std::fs::read_dir(root.join(folder)) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "py") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            let c = chart(&source);
            for diagram in &c.diagrams {
                for words in [Words::Turkish, Words::Python] {
                    let l = layout(diagram, words, Metrics::default());
                    assert_eq!(l.boxes.len(), diagram.nodes.len(), "{}", path.display());
                    assert!(l.width > 0.0 && l.height > 0.0);
                }
            }
            if !source.contains("SyntaxError") {
                assert!(
                    c.problems.is_empty() || path.to_string_lossy().contains("hata-corpus"),
                    "{}: {:?}",
                    path.display(),
                    c.problems
                );
            }
            count += 1;
        }
    }
    assert!(count >= 20, "only {count} programs found");
}

/// A program of about `symbols` flowchart symbols: input, a loop with a
/// decision inside, and plain steps, repeated.
pub(crate) fn big_program(symbols: usize) -> String {
    let mut code = String::new();
    let mut count = 0;
    let mut i = 0;
    while count < symbols {
        code.push_str(&format!(
            "sayi{i} = int(input(\"Sayı {i}: \"))\n\
             toplam{i} = 0\n\
             for k in range(sayi{i}):\n\
             \x20   if k % 2 == 0:\n\
             \x20       toplam{i} = toplam{i} + k\n\
             \x20   else:\n\
             \x20       print(\"tek\", k)\n\
             print(\"Toplam:\", toplam{i})\n"
        ));
        count += 7;
        i += 1;
    }
    code
}

#[cfg(test)]
mod speed {
    use std::time::Instant;

    use super::big_program;
    use crate::chart::chart;
    use crate::layout::{Metrics, Words, layout};

    /// `cargo test --release -p kodevi-akis speed -- --ignored --nocapture`
    #[test]
    #[ignore = "timing, run by hand in release mode"]
    fn chart_and_layout() {
        for symbols in [200, 1000, 5000] {
            let code = big_program(symbols);
            let lines = code.lines().count();
            let t = Instant::now();
            let c = chart(&code);
            let parsed = t.elapsed();
            let t = Instant::now();
            for d in &c.diagrams {
                let _ = layout(d, Words::Turkish, Metrics::default());
            }
            let laid = t.elapsed();
            let nodes: usize = c.diagrams.iter().map(|d| d.nodes.len()).sum();
            println!("{nodes} symbols, {lines} lines: chart {parsed:?}, layout {laid:?}");
        }
    }
}
