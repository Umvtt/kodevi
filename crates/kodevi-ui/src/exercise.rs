//! Alıştırmalar: small tasks with hidden checks, written as TOML files
//! (docs/ALISTIRMA-YAZMA.md). The student's answer runs only in the
//! limited runner, only when they press Kontrol et.

use std::path::Path;
use std::time::Duration;

use kodevi_runner::{Ending, Finished, Spec};
use serde::Deserialize;

/// How long one check may run before it is stopped as a likely endless
/// loop.
pub const TIME_LIMIT: Duration = Duration::from_secs(4);

/// How much one check may print before it is stopped.
pub const MAX_OUTPUT: usize = 20_000;
/// After this many cases ran out of time, the teacher's check stops.
const MAX_TIMEOUTS: usize = 2;

const MAX_CASES: usize = 30;
pub(crate) const MAX_TEXT: usize = 4_000;
/// Longest id: it becomes part of a file name.
const MAX_ID: usize = 64;

/// One exercise, as its file describes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exercise {
    pub id: String,
    pub baslik: String,
    /// 1 (first steps) to 3 (loops and more).
    pub seviye: u8,
    /// Not yet looked over by the owner.
    #[serde(default)]
    pub taslak: bool,
    /// The task, as the student reads it.
    pub gorev: String,
    /// Code the new file starts with.
    #[serde(default)]
    pub baslangic: Option<String>,
    /// Two or three hints, each a little more help, none the answer.
    pub ipuclari: Vec<String>,
    /// Cases shown to the student.
    pub ornek: Vec<Case>,
    /// Cases checked but not shown.
    pub kontrol: Vec<Case>,
}

/// Lines given to `input()`, and what the program must print.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    #[serde(default)]
    pub girdi: Vec<String>,
    pub cikti: String,
}

impl Exercise {
    /// Reads and checks one exercise file.
    pub fn parse(text: &str) -> Result<Exercise, String> {
        // A Windows checkout may turn the file's line ends into \r\n.
        let text = text.replace("\r\n", "\n");
        let exercise: Exercise = toml::from_str(&text).map_err(|e| e.message().to_string())?;
        exercise.validate()?;
        Ok(exercise)
    }

    fn validate(&self) -> Result<(), String> {
        let id_ok = !self.id.is_empty()
            && self.id.len() <= MAX_ID
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !id_ok {
            return Err(format!(
                "id yalnızca küçük İngilizce harf, rakam ve - içerebilir: {:?}",
                self.id
            ));
        }
        if self.baslik.trim().is_empty() || self.gorev.trim().is_empty() {
            return Err("baslik ve gorev boş olamaz".into());
        }
        if !(1..=3).contains(&self.seviye) {
            return Err("seviye 1, 2 ya da 3 olmalı".into());
        }
        if !(2..=3).contains(&self.ipuclari.len()) {
            return Err("2 ya da 3 ipucu olmalı".into());
        }
        if self.ornek.is_empty() || self.kontrol.is_empty() {
            return Err("en az bir [[ornek]] ve bir [[kontrol]] olmalı".into());
        }
        if self.ornek.len() + self.kontrol.len() > MAX_CASES {
            return Err(format!("en çok {MAX_CASES} örnek ve kontrol olabilir"));
        }
        let texts = [&self.gorev, &self.baslik]
            .into_iter()
            .chain(&self.ipuclari)
            .chain(self.baslangic.iter());
        if texts.into_iter().any(|t| t.len() > MAX_TEXT) {
            return Err("bir yazı çok uzun".into());
        }
        Ok(())
    }

    /// The samples, then the hidden checks.
    pub fn cases(&self) -> impl Iterator<Item = (CaseRef, &Case)> {
        let samples = self.ornek.iter().enumerate().map(|(i, case)| {
            (
                CaseRef {
                    sample: true,
                    number: i + 1,
                },
                case,
            )
        });
        let hidden = self.kontrol.iter().enumerate().map(|(i, case)| {
            (
                CaseRef {
                    sample: false,
                    number: i + 1,
                },
                case,
            )
        });
        samples.chain(hidden)
    }

    /// The text a new file for this exercise starts with.
    pub fn starting_code(&self) -> String {
        match &self.baslangic {
            Some(code) => code.clone(),
            None => format!("# {}\n", self.baslik),
        }
    }
}

/// The built-in exercises, in the order of the list.
pub fn built_in() -> &'static [Exercise] {
    static ALL: std::sync::OnceLock<Vec<Exercise>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        FILES
            .iter()
            .filter_map(|(_, text)| Exercise::parse(text).ok())
            .collect()
    })
}

/// The built-in exercise with this id.
pub fn find(id: &str) -> Option<&'static Exercise> {
    built_in().iter().find(|e| e.id == id)
}

const FILES: [(&str, &str); 10] = [
    (
        "01-selam.toml",
        include_str!("../../../alistirmalar/01-selam.toml"),
    ),
    (
        "02-iki-sayi.toml",
        include_str!("../../../alistirmalar/02-iki-sayi.toml"),
    ),
    (
        "03-dikdortgen.toml",
        include_str!("../../../alistirmalar/03-dikdortgen.toml"),
    ),
    (
        "04-tek-cift.toml",
        include_str!("../../../alistirmalar/04-tek-cift.toml"),
    ),
    (
        "05-not-durumu.toml",
        include_str!("../../../alistirmalar/05-not-durumu.toml"),
    ),
    (
        "06-en-buyuk.toml",
        include_str!("../../../alistirmalar/06-en-buyuk.toml"),
    ),
    (
        "07-geri-sayim.toml",
        include_str!("../../../alistirmalar/07-geri-sayim.toml"),
    ),
    (
        "08-carpim-satiri.toml",
        include_str!("../../../alistirmalar/08-carpim-satiri.toml"),
    ),
    (
        "09-rakam-toplami.toml",
        include_str!("../../../alistirmalar/09-rakam-toplami.toml"),
    ),
    (
        "10-sesli-harfler.toml",
        include_str!("../../../alistirmalar/10-sesli-harfler.toml"),
    ),
];

/// The exercise open in the Alıştırmalar panel, beside its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub id: String,
    /// The file the student writes the answer in, by `Document::id`.
    pub doc: u64,
    /// How many hints are shown.
    pub hints: usize,
    /// Kontrol et is running.
    pub checking: bool,
    /// Solving with the flowchart only: Kod mode stays closed for this
    /// file until Koda uygula.
    pub drawing: bool,
    /// The last Kontrol et, or why it could not start.
    pub result: Option<Result<Report, String>>,
    /// Set when the exercise came from an Ödev paketi, not the built-in list.
    pub package: Option<Box<FromPackage>>,
}

impl Open {
    /// The exercise being solved: the package's, or the built-in one.
    pub fn exercise(&self) -> Option<&Exercise> {
        match &self.package {
            Some(from) => Some(&from.package.exercise),
            None => find(&self.id),
        }
    }
}

/// An exercise opened from a `.kodevi-odev` file (see [`crate::package`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FromPackage {
    pub package: crate::package::Package,
    /// The file it was opened from; the hand-in is offered beside it.
    pub path: std::path::PathBuf,
    /// The Teslim form, while it is open. What is typed is never saved on
    /// the computer, only written into the hand-in file.
    pub form: Option<crate::package::Student>,
}

/// Which case: the n-th sample or the n-th hidden check (from 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseRef {
    pub sample: bool,
    pub number: usize,
}

/// The outcome of Kontrol et.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Cases that passed before the first one that did not.
    pub passed: usize,
    pub total: usize,
    pub problem: Option<Problem>,
}

impl Report {
    pub fn solved(&self) -> bool {
        self.problem.is_none() && self.passed == self.total
    }
}

/// The first case that did not pass, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub case: CaseRef,
    pub input: Vec<String>,
    pub kind: ProblemKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemKind {
    /// It printed something else. `expected` only for a sample.
    Wrong {
        expected: Option<String>,
        got: String,
    },
    /// It stopped with an error.
    Error { kind: String, line: u32 },
    /// It ran longer than [`TIME_LIMIT`].
    TimedOut,
    /// It printed more than [`MAX_OUTPUT`].
    TooMuchOutput,
    /// It used more memory than the limit.
    MemoryLimit,
    /// It called `input()` more often than the case gives lines.
    NeedsMoreInput { given: usize },
}

/// Runs the student's `file` against every case, stopping at the first
/// one that fails. Blocking; every run goes through the limited runner.
pub fn check(
    exercise: &Exercise,
    python: &Path,
    wrapper: &Path,
    file: &Path,
) -> Result<Report, String> {
    let total = exercise.ornek.len() + exercise.kontrol.len();
    let spec = Spec {
        python: python.to_path_buf(),
        wrapper: wrapper.to_path_buf(),
        file: file.to_path_buf(),
        memory_limit: kodevi_runner::MEMORY_LIMIT,
        busy_after: kodevi_runner::BUSY_AFTER,
        step: false,
        check: true,
    };
    for (passed, (case_ref, case)) in exercise.cases().enumerate() {
        let finished = kodevi_runner::run_to_end(&spec, &case.girdi, TIME_LIMIT, MAX_OUTPUT)
            .map_err(|e| e.to_string())?;
        if let Some(kind) = judge(case_ref, case, &finished) {
            return Ok(Report {
                passed,
                total,
                problem: Some(Problem {
                    case: case_ref,
                    input: case.girdi.clone(),
                    kind,
                }),
            });
        }
    }
    Ok(Report {
        passed: total,
        total,
        problem: None,
    })
}

/// Runs `file` against every case and `extra`, without stopping at a
/// failure, and counts what passed (for the teacher's table). Blocking;
/// every run goes through the limited runner.
pub fn check_all(
    exercise: &Exercise,
    extra: &[Case],
    python: &Path,
    wrapper: &Path,
    file: &Path,
) -> Result<crate::teacher::Tally, String> {
    let spec = Spec {
        python: python.to_path_buf(),
        wrapper: wrapper.to_path_buf(),
        file: file.to_path_buf(),
        memory_limit: kodevi_runner::MEMORY_LIMIT,
        busy_after: kodevi_runner::BUSY_AFTER,
        step: false,
        check: true,
    };
    // A program that runs out of time twice is likely stuck in a loop:
    // the cases after that are not run and count as not passed, so one
    // hand-in cannot hold up the whole folder for minutes.
    let timeouts = std::cell::Cell::new(0);
    let skipped = std::cell::Cell::new(0);
    let passes = |cases: &[Case], sample: bool| -> Result<(usize, usize), String> {
        let mut passed = 0;
        for (i, case) in cases.iter().enumerate() {
            if timeouts.get() >= MAX_TIMEOUTS {
                skipped.set(skipped.get() + 1);
                continue;
            }
            let finished = kodevi_runner::run_to_end(&spec, &case.girdi, TIME_LIMIT, MAX_OUTPUT)
                .map_err(|e| e.to_string())?;
            if finished.ending == kodevi_runner::Ending::TimedOut {
                timeouts.set(timeouts.get() + 1);
            }
            let case_ref = CaseRef {
                sample,
                number: i + 1,
            };
            if judge(case_ref, case, &finished).is_none() {
                passed += 1;
            }
        }
        Ok((passed, cases.len()))
    };
    let samples = passes(&exercise.ornek, true)?;
    let checks = passes(&exercise.kontrol, false)?;
    let extra = passes(extra, false)?;
    Ok(crate::teacher::Tally {
        samples,
        checks,
        extra,
        skipped: skipped.get(),
    })
}

/// Why `finished` does not pass `case`, if it does not.
pub fn judge(case_ref: CaseRef, case: &Case, finished: &Finished) -> Option<ProblemKind> {
    match finished.ending {
        Ending::TimedOut => return Some(ProblemKind::TimedOut),
        Ending::TooMuchOutput => return Some(ProblemKind::TooMuchOutput),
        Ending::MemoryLimit => return Some(ProblemKind::MemoryLimit),
        Ending::Finished => {}
    }
    if finished.wanted_more_input(case.girdi.len()) {
        return Some(ProblemKind::NeedsMoreInput {
            given: case.girdi.len(),
        });
    }
    if let Some(error) = &finished.error {
        return Some(ProblemKind::Error {
            kind: error.kind.clone(),
            // A syntax error has its line; a crash, its last frame's.
            line: error.frames.last().map_or(error.line, |frame| frame.line),
        });
    }
    let got = normalize(&finished.output);
    if got == normalize(&case.cikti) {
        return None;
    }
    Some(ProblemKind::Wrong {
        expected: case_ref.sample.then(|| normalize(&case.cikti)),
        got,
    })
}

/// Output as it is compared: `\r\n` as `\n`, no spaces at line ends and no
/// empty lines at the end.
pub fn normalize(output: &str) -> String {
    let output = output.replace("\r\n", "\n");
    let lines: Vec<&str> = output.lines().map(str::trim_end).collect();
    lines.join("\n").trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_exercise_reads_and_has_a_unique_id() {
        for (name, text) in FILES {
            let exercise = Exercise::parse(text).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(name.ends_with(&format!("-{}.toml", exercise.id)), "{name}");
        }
        let all = built_in();
        assert_eq!(all.len(), FILES.len());
        let mut ids: Vec<&str> = all.iter().map(|e| e.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
        // Easier ones first.
        assert!(all.windows(2).all(|w| w[0].seviye <= w[1].seviye));
    }

    #[test]
    fn a_bad_file_is_refused_with_a_reason() {
        let good = FILES[0].1;
        assert!(Exercise::parse(good).is_ok());
        let no_hints = good.replace("ipuclari = [", "ipuclari = [] \neski = [");
        assert!(Exercise::parse(&no_hints).is_err());
        let bad_id = good.replace("id = \"selam\"", "id = \"Selam Ver\"");
        assert!(Exercise::parse(&bad_id).unwrap_err().contains("id"));
        let level = good.replace("seviye = 1", "seviye = 7");
        assert!(Exercise::parse(&level).unwrap_err().contains("seviye"));
        assert!(Exercise::parse("id = \"x\"").is_err());
        // On a Windows checkout the file may already have \r\n.
        let unix = good.replace("\r\n", "\n");
        let windows = Exercise::parse(&unix.replace('\n', "\r\n")).unwrap();
        assert!(!windows.gorev.contains('\r'));
    }

    #[test]
    fn output_is_compared_without_line_end_spaces_or_trailing_lines() {
        assert_eq!(
            normalize("Alan: 12 \r\nÇevre: 14\n\n\n"),
            "Alan: 12\nÇevre: 14"
        );
        assert_eq!(normalize("\n7\n"), "\n7");
        assert_eq!(normalize(""), "");
        assert_eq!(normalize("  "), "");
    }

    fn finished(output: &str) -> Finished {
        Finished {
            output: output.into(),
            error: None,
            inputs_wanted: 0,
            ending: Ending::Finished,
            code: Some(0),
        }
    }

    #[test]
    fn a_hidden_check_never_shows_what_it_expected() {
        let case = Case {
            girdi: vec!["3".into()],
            cikti: "Tek\n".into(),
        };
        let sample = CaseRef {
            sample: true,
            number: 1,
        };
        let hidden = CaseRef {
            sample: false,
            number: 2,
        };
        assert_eq!(judge(sample, &case, &finished("Tek")), None);
        assert_eq!(
            judge(sample, &case, &finished("Çift\n")),
            Some(ProblemKind::Wrong {
                expected: Some("Tek".into()),
                got: "Çift".into()
            })
        );
        assert_eq!(
            judge(hidden, &case, &finished("Çift\n")),
            Some(ProblemKind::Wrong {
                expected: None,
                got: "Çift".into()
            })
        );
        let mut slow = finished("");
        slow.ending = Ending::TimedOut;
        assert_eq!(judge(hidden, &case, &slow), Some(ProblemKind::TimedOut));
    }

    /// The example answers live next to the exercises, for these tests
    /// only; they are not built into Kodevi.
    fn answer(id: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../alistirmalar/ornek-cozumler")
            .join(format!("{id}.py"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn no_hint_gives_away_a_line_of_the_answer() {
        for exercise in built_in() {
            let answer = answer(&exercise.id);
            for line in answer.lines().map(str::trim).filter(|l| l.len() > 8) {
                for hint in &exercise.ipuclari {
                    assert!(
                        !hint.contains(line),
                        "{}: {hint:?} has {line:?}",
                        exercise.id
                    );
                }
            }
        }
    }

    fn python() -> std::path::PathBuf {
        if let Some(path) = std::env::var_os("KODEVI_TEST_PYTHON") {
            return path.into();
        }
        kodevi_runner::find_python(None)
            .expect("these tests need Python on the PATH")
            .path
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("kodevi-alistirma-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn each_example_answer_passes_its_exercise() {
        let dir = folder("cevaplar");
        let wrapper = kodevi_runner::write_wrapper(&dir.join(".kodevi")).unwrap();
        for exercise in built_in() {
            let file = dir.join(format!("{}.py", exercise.id));
            std::fs::write(&file, answer(&exercise.id)).unwrap();
            let report = check(exercise, &python(), &wrapper, &file).unwrap();
            assert!(report.solved(), "{}: {report:?}", exercise.id);
            assert_eq!(report.total, exercise.ornek.len() + exercise.kontrol.len());
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_teachers_check_counts_every_case_and_the_extra_ones() {
        let dir = folder("hepsi");
        let wrapper = kodevi_runner::write_wrapper(&dir.join(".kodevi")).unwrap();
        let exercise = find("tek-cift").unwrap();
        let extra = vec![Case {
            girdi: vec!["-3".into()],
            cikti: "Tek".into(),
        }];
        let file = dir.join("dogru.py");
        std::fs::write(&file, answer("tek-cift")).unwrap();
        let tally = check_all(exercise, &extra, &python(), &wrapper, &file).unwrap();
        assert!(tally.all_passed(), "{tally:?}");
        assert_eq!(tally.samples.1, exercise.ornek.len());
        assert_eq!(tally.checks.1, exercise.kontrol.len());
        assert_eq!(tally.extra, (1, 1));
        // Always "Çift": the odd cases fail, the even ones still count.
        let file = dir.join("hep-cift.py");
        std::fs::write(&file, "input()\nprint('Çift')\n").unwrap();
        let tally = check_all(exercise, &extra, &python(), &wrapper, &file).unwrap();
        assert!(!tally.all_passed());
        assert!(tally.samples.0 + tally.checks.0 > 0, "{tally:?}");
        assert_eq!(tally.extra, (0, 1));
        assert_eq!(tally.skipped, 0);

        // Stuck in a loop: two cases run out of time, the rest are not run.
        let file = dir.join("dongu.py");
        std::fs::write(&file, "while True:\n    pass\n").unwrap();
        let started = std::time::Instant::now();
        let tally = check_all(exercise, &extra, &python(), &wrapper, &file).unwrap();
        let all = exercise.ornek.len() + exercise.kontrol.len() + 1;
        assert_eq!(tally.skipped, all - MAX_TIMEOUTS, "{tally:?}");
        assert_eq!(tally.samples.0 + tally.checks.0 + tally.extra.0, 0);
        assert!(
            started.elapsed() < TIME_LIMIT * (MAX_TIMEOUTS as u32 + 2),
            "{:?}",
            started.elapsed()
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_check_explains_what_went_wrong_kindly() {
        let dir = folder("yanlis");
        let wrapper = kodevi_runner::write_wrapper(&dir.join(".kodevi")).unwrap();
        let exercise = find("iki-sayi").unwrap();
        let file = dir.join("cevap.py");
        let run = |code: &str| {
            std::fs::write(&file, code).unwrap();
            check(exercise, &python(), &wrapper, &file).unwrap()
        };

        // Text added, not numbers: the first sample shows both outputs.
        let report = run("a = input('a: ')\nb = input('b: ')\nprint(a + b)\n");
        assert_eq!(report.passed, 0);
        let problem = report.problem.unwrap();
        assert_eq!(
            problem.case,
            CaseRef {
                sample: true,
                number: 1
            }
        );
        assert_eq!(problem.input, ["3", "4"]);
        assert_eq!(
            problem.kind,
            ProblemKind::Wrong {
                expected: Some("7".into()),
                got: "34".into()
            }
        );

        // Asks for one number too many.
        let report = run("a = int(input())\nb = int(input())\nc = int(input())\nprint(a + b)\n");
        assert_eq!(
            report.problem.unwrap().kind,
            ProblemKind::NeedsMoreInput { given: 2 }
        );

        // Never ends.
        let report = run("a = int(input())\nwhile a > 0:\n    a = a + 1\n");
        assert_eq!(report.problem.unwrap().kind, ProblemKind::TimedOut);

        // Stops with an error.
        let report = run("print(int('x'))\n");
        assert_eq!(
            report.problem.unwrap().kind,
            ProblemKind::Error {
                kind: "ValueError".into(),
                line: 1
            }
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
