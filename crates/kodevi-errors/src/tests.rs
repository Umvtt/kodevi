use kodevi_runner::{Frame, PythonError, Variable};

use super::*;

fn error(kind: &str, classes: &[&str], message: &str, frames: Vec<Frame>) -> PythonError {
    let json = serde_json::json!({
        "type": kind,
        "classes": classes,
        "message": message,
        "text": "",
    });
    let mut error: PythonError = serde_json::from_value(json).unwrap();
    error.frames = frames;
    error
}

fn frame(
    file: &str,
    line: u32,
    function: &str,
    variables: &[(&str, &str, &str, Option<u64>)],
) -> Frame {
    let json = serde_json::json!({
        "file": file,
        "line": line,
        "function": function,
        "code": "",
    });
    let mut frame: Frame = serde_json::from_value(json).unwrap();
    frame.variables = variables
        .iter()
        .map(|(name, kind, value, length)| {
            serde_json::from_value::<Variable>(serde_json::json!({
                "name": name,
                "type": kind,
                "value": value,
                "length": length,
            }))
            .unwrap()
        })
        .collect();
    frame
}

const NAME: &[&str] = &["NameError", "Exception", "BaseException"];

#[test]
fn every_rule_file_is_valid() {
    let report = check::rules();
    assert!(report.problems.is_empty(), "{:#?}", report.problems);
    assert!(report.rules >= 100, "only {} rules", report.rules);
}

/// Runs every rule's example: the real test that a rule explains what it
/// says it explains. Needs Python (`KODEVI_TEST_PYTHON` or the `PATH`).
#[test]
fn every_example_is_explained_by_its_rule() {
    let python = check::python().expect("this test needs Python on the PATH");
    let work = check::work_folder();
    let report = check::examples(&python, &work);
    let _ = std::fs::remove_dir_all(&work);
    assert!(report.problems.is_empty(), "{:#?}", report.problems);
    assert!(report.examples >= 40, "only {} examples", report.examples);
}

#[test]
fn a_misspelled_name_gets_a_suggestion() {
    let e = error(
        "NameError",
        NAME,
        "name 'toplm' is not defined",
        vec![frame(
            "/k/ana.py",
            3,
            "<module>",
            &[("toplam", "int", "10", None)],
        )],
    );
    let card = explain(&e, None, None);
    assert_eq!(card.rule, "calisma-zamani/isim-yazim");
    assert!(card.neden.contains("'toplam'"), "{}", card.neden);
    assert_eq!((card.file.as_str(), card.line), ("ana.py", 3));
    assert!(!card.generic);
    // The step names the line, and says nothing about upper and lower
    // case, which is not the problem here (round 58).
    assert_eq!(card.ne_yapmali.len(), 1);
    assert!(
        card.ne_yapmali[0].contains("3. satırda"),
        "{:?}",
        card.ne_yapmali
    );
}

#[test]
fn missing_arguments_are_listed_in_turkish() {
    let e = error(
        "TypeError",
        &["TypeError", "Exception", "BaseException"],
        "f() missing 3 required positional arguments: 'a', 'b', and 'c'",
        vec![frame("/k/ana.py", 4, "<module>", &[])],
    );
    let card = explain(&e, None, None);
    assert_eq!(card.rule, "calisma-zamani/arguman-eksik");
    assert!(
        card.ne_oldu.ends_with("'a', 'b' ve 'c'."),
        "{}",
        card.ne_oldu
    );
    assert!(
        card.ne_yapmali[0].starts_with("4. satırda"),
        "{:?}",
        card.ne_yapmali
    );
    let two = error(
        "TypeError",
        &["TypeError", "Exception", "BaseException"],
        "f() missing 2 required positional arguments: 'a' and 'b'",
        vec![frame("/k/ana.py", 4, "<module>", &[])],
    );
    assert!(explain(&two, None, None).ne_oldu.ends_with("'a' ve 'b'."));
}

#[test]
fn a_name_that_differs_only_in_case_gets_its_own_card() {
    let e = error(
        "NameError",
        NAME,
        "name 'Print' is not defined",
        vec![frame("/k/ana.py", 1, "<module>", &[])],
    );
    let card = explain(&e, None, None);
    assert_eq!(card.rule, "calisma-zamani/isim-buyuk-harf");
    assert_eq!(card.title, "'Print' değil, 'print'");
    assert_eq!(card.ne_yapmali, ["1. satırda 'Print' yerine 'print' yaz."]);
}

#[test]
fn a_turkish_word_is_translated_before_a_typo_is_guessed() {
    let e = error(
        "NameError",
        NAME,
        "name 'yazdır' is not defined",
        vec![frame("/k/ana.py", 1, "<module>", &[])],
    );
    let card = explain(&e, None, None);
    assert_eq!(card.rule, "calisma-zamani/isim-turkce-kelime");
    assert!(card.ne_yapmali.iter().any(|s| s.contains("print")));
}

#[test]
fn an_unknown_name_without_a_close_match_says_so_plainly() {
    let e = error(
        "NameError",
        NAME,
        "name 'qqqqqqqq' is not defined",
        vec![frame("/k/ana.py", 1, "<module>", &[])],
    );
    assert_eq!(explain(&e, None, None).rule, "calisma-zamani/isim-tanimsiz");
}

#[test]
fn a_class_without_its_own_rule_gets_its_parents_rule_or_the_generic_card() {
    // No specific rule matches this message: the class's generic card.
    let e = error(
        "ValueError",
        &["ValueError", "Exception", "BaseException"],
        "bambaşka bir şey",
        vec![frame("/k/ana.py", 2, "<module>", &[])],
    );
    let card = explain(&e, None, None);
    assert_eq!(card.rule, "genel/ValueError");
    assert!(card.generic);
    // A class Python does not know, but whose parent it does.
    let e = error(
        "UnicodeDecodeError",
        &[
            "UnicodeDecodeError",
            "UnicodeError",
            "ValueError",
            "Exception",
            "BaseException",
        ],
        "'utf-8' codec can't decode byte 0xfd in position 1: invalid start byte",
        vec![frame("/k/ana.py", 2, "<module>", &[])],
    );
    assert_eq!(
        explain(&e, None, None).rule,
        "calisma-zamani/utf8-okunamadi"
    );
}

#[test]
fn the_programs_own_exception_class_is_not_guessed_at() {
    let mut e = error(
        "NotHatasi",
        &["NotHatasi", "ValueError", "Exception", "BaseException"],
        "not 100'den büyük",
        vec![frame("/k/ana.py", 4, "<module>", &[])],
    );
    e.builtin = false;
    let card = explain(&e, None, None);
    assert_eq!(card.rule, OWN_CLASS);
}

#[test]
fn an_unknown_class_gets_the_unknown_card_never_nothing() {
    let e = error("GaripHata", &[], "olmadı", vec![]);
    let card = explain(&e, None, None);
    assert_eq!(card.rule, UNKNOWN);
    assert!(card.generic);
    assert!(!card.title.is_empty() && !card.ne_yapmali.is_empty());
}

#[test]
fn a_crash_inside_a_function_says_how_the_program_got_there() {
    let e = error(
        "ZeroDivisionError",
        &[
            "ZeroDivisionError",
            "ArithmeticError",
            "Exception",
            "BaseException",
        ],
        "division by zero",
        vec![
            frame("/k/ana.py", 12, "<module>", &[]),
            frame("/k/hesap.py", 5, "ortalama", &[("adet", "int", "0", None)]),
        ],
    );
    let card = explain(&e, Some(std::path::Path::new("/k")), None);
    assert_eq!((card.file.as_str(), card.line), ("hesap.py", 5));
    assert_eq!(
        card.path.as_deref(),
        Some("ana.py 12. satırda ortalama() çağrıldı; hata onun içinde, hesap.py 5. satırda oldu.")
    );
}

#[test]
fn frames_outside_the_students_folder_are_not_theirs() {
    let e = error(
        "ValueError",
        &["ValueError", "Exception", "BaseException"],
        "math domain error",
        vec![
            frame("/k/ana.py", 3, "<module>", &[]),
            frame("/usr/lib/python3/kutuphane.py", 99, "hesapla", &[]),
        ],
    );
    let card = explain(&e, Some(std::path::Path::new("/k")), None);
    assert_eq!((card.file.as_str(), card.line), ("ana.py", 3));
    assert_eq!(card.path, None);
}

#[test]
fn a_very_long_value_is_cut_on_the_card_but_kept_in_the_message() {
    let long = "ş".repeat(300);
    let message = format!("could not convert string to float: '{long}'");
    let e = error(
        "ValueError",
        &["ValueError", "Exception", "BaseException"],
        &message,
        vec![frame("odev.py", 4, "<module>", &[])],
    );
    let card = explain(&e, None, None);
    assert!(card.title.chars().count() < 80, "{}", card.title);
    assert!(card.title.contains("…'"), "{}", card.title);
    assert_eq!(e.message, message);
    assert_eq!(shown_value("'kısa'"), "'kısa'");
    assert_eq!(shown_value(&"a".repeat(50)).chars().count(), SHOWN_VALUE);
    assert_eq!(
        shown_value(&format!("'{}'", "b".repeat(50)))
            .chars()
            .count(),
        SHOWN_VALUE
    );
}
