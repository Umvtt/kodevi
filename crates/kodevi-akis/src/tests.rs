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

/// The Açıklama notes of the main diagram: (Turkish words, note).
fn notes(source: &str) -> Vec<(String, String)> {
    let c = chart(source);
    c.diagrams[0]
        .nodes
        .iter()
        .filter_map(|n| Some((n.turkish.clone(), n.comment.clone()?)))
        .collect()
}

#[test]
fn a_comment_becomes_a_note_beside_its_step() {
    let source = "# Toplamı bulur.\n\n# sayı istenir\nn = int(input())\ntoplam = 0  # başlangıç\n# print(toplam)\nprint(toplam)\n\n# boş satırdan sonra\n\nx = 1\n";
    assert_eq!(
        notes(source),
        [
            ("Başla".to_string(), "Toplamı bulur.".to_string()),
            ("Oku: n (tam sayı)".to_string(), "sayı istenir".to_string()),
            ("toplam ← 0".to_string(), "başlangıç".to_string()),
        ]
    );
}

#[test]
fn a_comment_belongs_to_one_step_with_its_own_indentation() {
    // `a = 1; b = 2  # ikisi` shares one comment: only the first gets it.
    // A comment indented like the loop's body is not the next step's.
    let source = "a = 1; b = 2  # ikisi\nfor i in range(3):\n    print(i)\n    # döngünün sonu\nprint('son')\n";
    assert_eq!(notes(source), [("a ← 1".to_string(), "ikisi".to_string())]);
}

#[test]
fn a_function_comment_goes_beside_its_start() {
    let c = chart("# toplar\ndef topla(a, b):\n    return a + b  # sonuç\n");
    let f = &c.diagrams[1];
    // The comment above a `def` at the top of the file is the file's
    // description, beside the main Başla.
    assert_eq!(c.diagrams[0].nodes[0].comment.as_deref(), Some("toplar"));
    assert_eq!(f.nodes[0].comment, None);
    assert_eq!(f.nodes[1].comment.as_deref(), Some("sonuç"));
    let c = chart("x = 1\n\n# toplar\ndef topla(a, b):\n    return a + b\n");
    assert_eq!(c.diagrams[1].nodes[0].comment.as_deref(), Some("toplar"));
}

#[test]
fn code_turned_off_with_a_hash_is_not_a_note() {
    for code in [
        "print(x)",
        "x = 1",
        "toplam += i",
        "if a > b:",
        "import math",
        "from math import pi",
        "liste[0] = 3",
        "ad.upper()",
        "break",
        "----------",
        "!/usr/bin/env python3",
        "-*- coding: utf-8 -*-",
    ] {
        assert!(!crate::chart::is_note(code), "{code}");
    }
    for words in [
        "for döngüsü burada başlar",
        "Toplam bulunur.",
        "a ile b karşılaştırılır",
        "TODO: düzelt",
        "kullanıcıya selam ver (iki kez)",
    ] {
        assert!(crate::chart::is_note(words), "{words}");
    }
}

#[test]
fn a_comment_above_elif_or_else_goes_beside_that_branch() {
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    // Above `elif`: beside its question.
    let source = "x = 5\nif x > 3:\n    print('a')\n# orta\nelif x > 1:\n    print('b')\n";
    assert_eq!(notes(source), [pair("x > 1 ?", "orta")]);
    // Above `else:` or on its line: beside the first step of that branch,
    // before the step's own comment.
    let source = "x = 5\nif x > 3:\n    print('a')\n# kalanlar\nelse:\n    print('b')\n";
    assert_eq!(notes(source), [pair("Yaz: 'b'", "kalanlar")]);
    let source =
        "x = 5\nif x > 3:\n    print('a')\nelse:  # kalanlar\n    # önce\n    print('b')\n";
    assert_eq!(notes(source), [pair("Yaz: 'b'", "kalanlar; önce")]);
    // A comment indented like the `if` body is not the `else` part's.
    let source =
        "x = 5\nif x > 3:\n    print('a')\n    # birinci dalın sonu\nelse:\n    print('b')\n";
    assert!(notes(source).is_empty(), "{:?}", notes(source));
}
