use futures_channel::mpsc::TryRecvError;

use super::*;

/// A fresh folder for one test, under the system temp folder.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "kodevi-calistir-{name}-{}-{}",
        std::process::id(),
        nonce()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The Python to test with: `KODEVI_TEST_PYTHON` (CI points it at the
/// bundled copy) or one on the `PATH`.
fn python() -> Python {
    if let Some(path) = std::env::var_os("KODEVI_TEST_PYTHON") {
        return Python {
            path: path.into(),
            bundled: true,
        };
    }
    find_python(None).expect("these tests need Python on the PATH")
}

/// Starts `code` as a file in `dir` (created) and returns the run.
fn start_in(dir: &Path, file: &str, code: &str) -> (Run, UnboundedReceiver<Event>) {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join(file);
    std::fs::write(&path, code).unwrap();
    let wrapper = write_wrapper(&dir.join(".kodevi")).unwrap();
    Run::start(&Spec {
        python: python().path,
        wrapper,
        file: path,
        memory_limit: MEMORY_LIMIT,
        busy_after: BUSY_AFTER,
        step: false,
        check: false,
    })
    .unwrap()
}

/// Collects events until the run ends (or 30 s pass).
fn collect(receiver: &mut UnboundedReceiver<Event>) -> Vec<Event> {
    let mut events = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match receiver.try_recv() {
            Ok(event) => {
                let last = matches!(event, Event::Exited(_));
                events.push(event);
                if last {
                    return events;
                }
            }
            Err(TryRecvError::Closed) => return events,
            Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(5)),
        }
    }
    panic!("the run did not end: {events:?}");
}

/// Waits for the first event that `pick` accepts; returns the events before
/// it.
fn wait_for(receiver: &mut UnboundedReceiver<Event>, pick: impl Fn(&Event) -> bool) -> Vec<Event> {
    let mut seen = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match receiver.try_recv() {
            Ok(event) if pick(&event) => return seen,
            Ok(event) => seen.push(event),
            Err(TryRecvError::Closed) => panic!("the run ended first"),
            Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(5)),
        }
    }
    panic!("timed out");
}

fn output(events: &[Event]) -> String {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Output(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn stderr(events: &[Event]) -> String {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Stderr(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn exit(events: &[Event]) -> Exit {
    match events.last() {
        Some(Event::Exited(exit)) => *exit,
        other => panic!("no exit: {other:?}"),
    }
}

fn error(events: &[Event]) -> &PythonError {
    events
        .iter()
        .find_map(|e| match e {
            Event::Error(error) => Some(error),
            _ => None,
        })
        .expect("an error was reported")
}

#[test]
fn output_turkish_text_and_the_exit_code_arrive() {
    let dir = folder("cikti");
    let (_run, mut events) = start_in(
        &dir,
        "merhaba.py",
        "print('Merhaba, dünya! ğüşiöçı İĞÜŞÖÇ')\nif __name__ == '__main__':\n    print('ana')\n",
    );
    let events = collect(&mut events);
    assert_eq!(
        output(&events).replace("\r\n", "\n"),
        "Merhaba, dünya! ğüşiöçı İĞÜŞÖÇ\nana\n"
    );
    assert_eq!(exit(&events).code, Some(0));
    assert!(!exit(&events).stopped);

    let (_run, mut events) = start_in(&dir, "cik.py", "import sys\nsys.exit(3)\n");
    assert_eq!(exit(&collect(&mut events)).code, Some(3));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn input_waits_for_a_line_and_end_of_input_raises_eof() {
    let dir = folder("girdi");
    let (mut run, mut events) = start_in(
        &dir,
        "ad.py",
        "ad = input('Adın ne? ')\nprint('Merhaba ' + ad)\ninput()\n",
    );
    let first = wait_for(&mut events, |e| {
        *e == Event::WaitingForInput { line: Some(1) }
    });
    run.send_line("Ayşe").unwrap();
    let between = wait_for(&mut events, |e| {
        *e == Event::WaitingForInput { line: Some(3) }
    });
    run.end_input();
    let rest = collect(&mut events);
    let all = [first, between, rest.clone()].concat();
    assert!(output(&all).contains("Adın ne? "), "{all:?}");
    assert!(output(&all).contains("Merhaba Ayşe"), "{all:?}");
    assert_eq!(error(&rest).kind, "EOFError");
    assert_eq!(exit(&rest).code, Some(1));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_error_points_into_the_students_file_only() {
    let dir = folder("hata");
    let (_run, mut events) = start_in(
        &dir,
        "bol.py",
        "def bol(a, b):\n    return a / b\n\nprint('önce')\nbol(1, 0)\n",
    );
    let events = collect(&mut events);
    let found = error(&events);
    assert_eq!(found.kind, "ZeroDivisionError");
    assert_eq!(found.message, "division by zero");
    let lines: Vec<u32> = found.frames.iter().map(|f| f.line).collect();
    assert_eq!(lines, [5, 2]);
    assert!(found.frames.iter().all(|f| f.file.ends_with("bol.py")));
    assert_eq!(found.frames[1].function, "bol");
    assert!(!found.text.contains("kodevi_runner"), "{}", found.text);
    assert!(
        found
            .text
            .ends_with("ZeroDivisionError: division by zero\n")
    );
    assert!(output(&events).contains("önce"));

    let (_run, mut events) = start_in(&dir, "soz.py", "x = 1\nif x\n    print(x)\n");
    let events = collect(&mut events);
    let syntax = error(&events);
    assert_eq!(syntax.kind, "SyntaxError");
    assert_eq!(syntax.line, 2);
    assert!(syntax.frames.is_empty());

    // Python reports -1 as the end of an "unexpected indent"; the error
    // must still arrive.
    let (_run, mut events) = start_in(&dir, "girinti.py", "ad = 1\n    print(ad)\n");
    let events = collect(&mut events);
    let indent = error(&events);
    assert_eq!(indent.kind, "IndentationError");
    assert_eq!(indent.message, "unexpected indent");
    assert_eq!(indent.line, 2);
    assert_eq!(indent.end_column, indent.column);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn deep_recursion_sends_only_the_first_and_last_frames() {
    let dir = folder("ozyineleme");
    let code = "def say(n):\n    return say(n - 1)\n\nsay(5)\n";
    let (_run, mut events) = start_in(&dir, "derin.py", code);
    let events = collect(&mut events);
    let found = error(&events);
    assert_eq!(found.kind, "RecursionError");
    assert_eq!(found.frames.len(), 40);
    assert!(found.skipped_frames > 500, "{}", found.skipped_frames);
    assert_eq!(found.frames[0].function, "<module>");
    assert_eq!(found.frames.last().unwrap().function, "say");
    // Python's own text folds the repeated lines.
    assert!(found.text.contains("more time"), "{}", found.text);
    assert!(found.text.len() < 5000, "{}", found.text.len());
}

/// A number too long to print still gives an error report, with the
/// number shown by its length (D-133).
#[test]
fn a_very_long_number_does_not_break_the_error_report() {
    let dir = folder("uzun-sayi");
    let code = "sonuc = 10 ** 5000\nprint(sonuc)\n";
    let (_run, mut events) = start_in(&dir, "uzun.py", code);
    let events = collect(&mut events);
    let found = error(&events);
    assert_eq!(found.kind, "ValueError");
    let frame = found.frames.last().unwrap();
    let sonuc = frame
        .variables
        .iter()
        .find(|v| v.name == "sonuc")
        .expect("sonuc is listed");
    assert_eq!(sonuc.value, "yaklaşık 5001 basamaklı bir sayı");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_error_carries_variables_columns_and_its_chain() {
    let dir = folder("degiskenler");
    let code = "class Ogrenci:\n    def __repr__(self):\n        print('repr çağrıldı')\n        return 'x'\n\nöğrenci = Ogrenci()\nnotlar = [85, 90, 70]\nad = 'Ayşe'\nsozluk = {'a': 1}\nuzun = list(range(100))\nsıra = 3\ntry:\n    {}['yok']\nexcept KeyError:\n    print(notlar[sıra])\n";
    let (_run, mut events) = start_in(&dir, "liste.py", code);
    let events = collect(&mut events);
    let found = error(&events);
    assert_eq!(found.kind, "IndexError");
    assert_eq!(
        found.classes,
        ["IndexError", "LookupError", "Exception", "BaseException"]
    );
    assert!(found.builtin);
    let frame = found.frames.last().unwrap();
    assert_eq!(frame.line, 15);
    // `notlar[sıra]` starts after "    print(", whatever its letters.
    assert_eq!((frame.column, frame.end_column), (11, 23), "{frame:?}");
    let value = |name: &str| {
        frame
            .variables
            .iter()
            .find(|v| v.name == name)
            .unwrap_or_else(|| panic!("no {name}: {:?}", frame.variables))
            .clone()
    };
    let notlar = value("notlar");
    assert_eq!(
        (notlar.kind.as_str(), notlar.value.as_str(), notlar.length),
        ("list", "[85, 90, 70]", Some(3))
    );
    assert_eq!(value("ad").value, "'Ayşe'");
    assert_eq!(value("sıra").value, "3");
    assert_eq!(value("sozluk").value, "{'a': 1}");
    assert!(value("uzun").value.ends_with(", …]"), "{:?}", value("uzun"));
    assert_eq!(value("uzun").length, Some(100));
    // The student's own object is never asked for its text.
    assert_eq!(value("öğrenci").value, "<Ogrenci nesnesi>");
    assert!(!output(&events).contains("repr çağrıldı"));
    // Classes and functions are not variables.
    assert!(frame.variables.iter().all(|v| v.name != "Ogrenci"));
    // The KeyError it happened while handling.
    assert_eq!(found.chain.len(), 1);
    assert_eq!(found.chain[0].kind, "KeyError");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn stop_ends_an_endless_loop() {
    let dir = folder("dur");
    let (run, mut events) = start_in(&dir, "sonsuz.py", "while True:\n    print('x')\n");
    let _ = wait_for(&mut events, |e| matches!(e, Event::Output(_)));
    run.stop();
    let events = collect(&mut events);
    assert!(exit(&events).stopped);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_program_cannot_fake_a_message() {
    let dir = folder("sahte");
    let (_run, mut events) = start_in(
        &dir,
        "sahte.py",
        "import sys\nsys.stderr.write('\\x1e0123{\"t\": \"input\"}\\n')\nsys.stderr.write('uyarı\\n')\n",
    );
    let events = collect(&mut events);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::WaitingForInput { .. }))
    );
    assert!(stderr(&events).contains("uyarı"));
    assert!(stderr(&events).contains("\u{1e}0123"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn turkish_paths_with_spaces_work_and_leave_no_pycache() {
    let dir = folder("yol").join("Ayşe Öğrenci").join("ödev 1");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("yardimci.py"), "DEGER = 'çalıştı'\n").unwrap();
    std::fs::write(dir.join("veri.txt"), "dosya içeriği").unwrap();
    let (_run, mut events) = start_in(
        &dir,
        "başlangıç.py",
        "import yardimci\nprint(yardimci.DEGER)\nprint(open('veri.txt', encoding='utf-8').read())\n",
    );
    let events = collect(&mut events);
    assert_eq!(exit(&events).code, Some(0), "{events:?}");
    let text = output(&events);
    assert!(
        text.contains("çalıştı") && text.contains("dosya içeriği"),
        "{text}"
    );
    assert!(!dir.join("__pycache__").exists());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap().parent().unwrap());
}

#[test]
fn stderr_lines_and_messages_are_split_apart() {
    let (events, mut receiver) = unbounded();
    let mut parser = StderrParser::new("abc".into());
    parser.push("uyarı: ", &events);
    parser.push("dikkat\nönce\u{1e}abc{\"t\":", &events);
    parser.push("\"input\"}\nson", &events);
    parser.finish(&events);
    drop(events);
    let mut got = Vec::new();
    while let Ok(event) = receiver.try_recv() {
        got.push(event);
    }
    assert_eq!(
        got,
        [
            Event::Stderr("uyarı: ".into()),
            Event::Stderr("dikkat\n".into()),
            Event::Stderr("önce".into()),
            Event::WaitingForInput { line: None },
            Event::Stderr("son".into()),
        ]
    );
}

#[test]
fn a_character_cut_between_reads_stays_whole() {
    struct Pieces(Vec<Vec<u8>>);
    impl Read for Pieces {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.0.is_empty() {
                return Ok(0);
            }
            let piece = self.0.remove(0);
            buffer[..piece.len()].copy_from_slice(&piece);
            Ok(piece.len())
        }
    }
    let bytes = "ağ".as_bytes();
    let mut got = Vec::new();
    read_stream(
        Pieces(vec![bytes[..2].to_vec(), bytes[2..].to_vec()]),
        |text| got.push(text),
    );
    assert_eq!(got, ["a", "ğ"]);
}

#[test]
fn the_python_next_to_kodevi_comes_first() {
    let dir = folder("paket");
    let exe = if cfg!(windows) {
        dir.join("python").join("python.exe")
    } else {
        dir.join("python").join("bin").join("python3")
    };
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    std::fs::write(&exe, "").unwrap();
    assert_eq!(
        find_python(Some(&dir)),
        Some(Python {
            path: exe,
            bundled: true
        })
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_program_using_too_much_memory_is_stopped() {
    let dir = folder("bellek");
    let path = dir.join("buyuk.py");
    std::fs::write(
        &path,
        "import time\nparcalar = []\nwhile True:\n    parcalar.append(b'x' * 20_000_000)\n    time.sleep(0.01)\n",
    )
    .unwrap();
    let (_run, mut events) = Run::start(&Spec {
        python: python().path,
        wrapper: write_wrapper(&dir.join(".kodevi")).unwrap(),
        file: path,
        memory_limit: 200 << 20,
        busy_after: BUSY_AFTER,
        step: false,
        check: false,
    })
    .unwrap();
    let events = collect(&mut events);
    let exit = exit(&events);
    assert!(exit.memory_limit, "{events:?}");
    assert!(!exit.stopped);
    let _ = std::fs::remove_dir_all(dir);
}

/// Starts `code` with a one-second [`Spec::busy_after`].
fn start_quick_busy(name: &str, code: &str) -> (PathBuf, Run, UnboundedReceiver<Event>) {
    let dir = folder(name);
    let path = dir.join("dongu.py");
    std::fs::write(&path, code).unwrap();
    let (run, events) = Run::start(&Spec {
        python: python().path,
        wrapper: write_wrapper(&dir.join(".kodevi")).unwrap(),
        file: path,
        memory_limit: MEMORY_LIMIT,
        busy_after: Duration::from_secs(1),
        step: false,
        check: false,
    })
    .unwrap();
    (dir, run, events)
}

#[test]
fn a_quiet_busy_program_is_reported_as_long_running() {
    let (dir, run, mut events) = start_quick_busy(
        "uzun",
        "print('basla')\nsayi = 0\nwhile True:\n    sayi += 1\n",
    );
    let before = wait_for(&mut events, |event| matches!(event, Event::LongRunning));
    assert_eq!(output(&before).replace("\r\n", "\n"), "basla\n");
    run.stop();
    let rest = collect(&mut events);
    assert!(exit(&rest).stopped);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_sleeping_or_waiting_program_is_not_long_running() {
    let (dir, _run, mut events) = start_quick_busy(
        "uyuyan",
        "import time\nprint('a')\ntime.sleep(3)\nprint('b')\n",
    );
    let events = collect(&mut events);
    assert_eq!(output(&events).replace("\r\n", "\n"), "a\nb\n");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::LongRunning)),
        "{events:?}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn quiet_counts_processor_time_since_the_last_output() {
    let second = Duration::from_secs(1);
    let cpu = |ms| Some(Duration::from_millis(ms));
    let mut quiet = Quiet::default();
    // The first look only notes where the stretch starts.
    assert!(!quiet.look(0, 100, cpu(50), second));
    // Quiet long enough, but hardly any processor time: sleeping.
    assert!(!quiet.look(0, 1500, cpu(100), second));
    // Busy for most of it.
    assert!(quiet.look(0, 2000, cpu(900), second));
    // Said once per quiet stretch.
    assert!(!quiet.look(0, 4000, cpu(2900), second));
    // It printed something: a new stretch starts.
    assert!(!quiet.look(4100, 4150, cpu(3000), second));
    assert!(!quiet.look(4100, 4600, cpu(3500), second));
    assert!(quiet.look(4100, 5200, cpu(4100), second));
    // Without processor times nothing is ever said.
    let mut blind = Quiet::default();
    assert!(!blind.look(0, 100, None, second));
    assert!(!blind.look(0, 9000, None, second));
}

/// The program's output up to and including its first newline.
#[cfg(windows)]
fn first_line(receiver: &mut UnboundedReceiver<Event>) -> String {
    let mut text = String::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !text.contains('\n') {
        assert!(Instant::now() < deadline, "no line: {text:?}");
        match receiver.try_recv() {
            Ok(Event::Output(more)) => text.push_str(&more),
            Ok(Event::Exited(exit)) => panic!("ended first: {exit:?}"),
            Ok(_) => {}
            Err(TryRecvError::Closed) => panic!("ended first"),
            Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(5)),
        }
    }
    text
}

/// Whether a process with this id still runs (Windows).
#[cfg(windows)]
fn alive(pid: u32) -> bool {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).contains(&format!("\"{pid}\""))
}

#[cfg(windows)]
#[test]
fn stop_and_the_end_of_a_run_also_end_what_the_program_started() {
    let start_child = "import subprocess, sys, time\np = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\nprint(p.pid, flush=True)\n";
    let gone_soon = |pid: u32| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while alive(pid) {
            assert!(Instant::now() < deadline, "process {pid} is still running");
            thread::sleep(Duration::from_millis(50));
        }
    };
    let pid_of = |events: &[Event]| -> u32 { output(events).trim().parse().unwrap() };

    let dir = folder("is");
    // Durdur while both run.
    let (run, mut events) = start_in(&dir, "bekle.py", &format!("{start_child}time.sleep(60)\n"));
    let pid = first_line(&mut events).trim().parse().unwrap();
    assert!(alive(pid));
    run.stop();
    assert!(exit(&collect(&mut events)).stopped);
    gone_soon(pid);
    let _ = std::fs::remove_dir_all(&dir);

    // The program ends by itself; what it started is ended with it.
    let dir = folder("is2");
    let (_run, mut events) = start_in(&dir, "birak.py", start_child);
    let events = collect(&mut events);
    assert_eq!(exit(&events).code, Some(0), "{events:?}");
    gone_soon(pid_of(&events));
    let _ = std::fs::remove_dir_all(dir);
}

/// Starts `code` stepping (Adım adım çalıştır).
fn start_stepping(name: &str, code: &str) -> (Run, UnboundedReceiver<Event>) {
    let dir = folder(name);
    let path = dir.join("adim.py");
    std::fs::write(&path, code).unwrap();
    let wrapper = write_wrapper(&dir.join(".kodevi")).unwrap();
    Run::start(&Spec {
        python: python().path,
        wrapper,
        file: path,
        memory_limit: MEMORY_LIMIT,
        busy_after: BUSY_AFTER,
        step: true,
        check: false,
    })
    .unwrap()
}

/// The next event, waiting up to 30 s.
fn next(receiver: &mut UnboundedReceiver<Event>) -> Event {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        match receiver.try_recv() {
            Ok(event) => return event,
            Err(TryRecvError::Closed) => panic!("the run ended"),
            Err(TryRecvError::Empty) => thread::sleep(Duration::from_millis(5)),
        }
    }
    panic!("timed out");
}

fn value<'a>(step: &'a Step, name: &str) -> Option<&'a str> {
    step.variables
        .iter()
        .find(|v| v.name == name)
        .map(|v| v.value.as_str())
}

#[test]
fn stepping_stops_before_every_line_with_its_variables() {
    let code = "def kare(x):\n    return x * x\n\ntoplam = 0\nfor i in range(2):\n    toplam += kare(i)\nad = input('Ad? ')\nprint(ad, toplam)\n";
    let (mut run, mut events) = start_stepping("adim", code);
    let mut steps: Vec<Step> = Vec::new();
    let mut printed = String::new();
    loop {
        match next(&mut events) {
            Event::Step(step) => {
                let line = step.line;
                steps.push(step);
                if line == 8 {
                    break;
                }
                run.step().unwrap();
            }
            Event::WaitingForInput { .. } => run.send_line("Deniz").unwrap(),
            Event::Output(text) => printed.push_str(&text),
            other => panic!("unexpected {other:?}"),
        }
    }
    // Python 3.11 to 3.13 give exactly 1 4 5 6 2 5 6 2 5 7 8; newer ones
    // may differ in when the `for` line repeats, so check what matters.
    let lines: Vec<u32> = steps.iter().map(|s| s.line).collect();
    assert_eq!(lines[..5], [1, 4, 5, 6, 2], "{lines:?}");
    assert_eq!(lines.iter().filter(|&&l| l == 2).count(), 2, "{lines:?}");
    assert_eq!(lines[lines.len() - 2..], [7, 8], "{lines:?}");
    // Inside the function: its own variables.
    assert_eq!(steps[4].function, "kare");
    assert_eq!(value(&steps[4], "x"), Some("0"));
    assert_eq!(steps[0].function, "<module>");
    // Before line 8 runs, the answer and the sum are there.
    let last = steps.last().unwrap();
    assert_eq!(value(last, "ad"), Some("'Deniz'"));
    assert_eq!(value(last, "toplam"), Some("1"));
    assert_eq!(printed, "Ad? ");
    // Devam: the rest runs without stopping.
    run.run_free().unwrap();
    let rest = collect(&mut events);
    assert!(
        !rest.iter().any(|e| matches!(e, Event::Step(_))),
        "{rest:?}"
    );
    assert_eq!(output(&rest).replace("\r\n", "\n"), "Deniz 1\n");
    assert_eq!(exit(&rest).code, Some(0));
}

#[test]
fn stepping_can_be_stopped_while_it_waits() {
    let (run, mut events) = start_stepping("adim-durdur", "while True:\n    pass\n");
    assert!(matches!(
        next(&mut events),
        Event::Step(Step { line: 1, .. })
    ));
    run.stop();
    let rest = collect(&mut events);
    assert!(exit(&rest).stopped);
}

/// Put before a program, every Tk window it opens closes itself after a few
/// seconds, so a test can run `turtle` and `tkinter` programs to the end.
const CLOSE_WINDOWS: &str = "\
import tkinter as _tk
_tk_init = _tk.Tk.__init__
def _tk_close_later(self, *args, **kwargs):
    _tk_init(self, *args, **kwargs)
    self.after(6000, self.destroy)
_tk.Tk.__init__ = _tk_close_later
";

/// Whether `python` has a working Tk: always required of the bundled copy
/// (CI), and checked for any other one, which may come without it.
fn has_tk(python: &Python) -> bool {
    let probe = std::process::Command::new(&python.path)
        .args(["-I", "-c", "import tkinter; tkinter.Tk().destroy()"])
        .output();
    let works = probe.is_ok_and(|out| out.status.success());
    assert!(
        works || !python.bundled,
        "tkinter does not work in the bundled Python"
    );
    works
}

#[test]
fn turtle_and_tkinter_examples_open_and_close_their_windows() {
    if !has_tk(&python()) {
        eprintln!("skipped: this Python has no working tkinter");
        return;
    }
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let dir = folder("pencere");
    for name in ["kaplumbaga-yildiz.py", "tiklama-sayaci.py"] {
        let code = std::fs::read_to_string(examples.join(name)).unwrap();
        let (_run, mut events) = start_in(&dir, name, &format!("{CLOSE_WINDOWS}{code}"));
        let events = collect(&mut events);
        assert_eq!(exit(&events).code, Some(0), "{name}: {events:?}");
        assert!(
            !events.iter().any(|e| matches!(e, Event::Error(_))),
            "{name}: {events:?}"
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Runs `code` to its end in check mode, with `input`.
fn check_in(dir: &Path, code: &str, input: &[&str], limit: Duration) -> Finished {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("alistirma.py");
    std::fs::write(&path, code).unwrap();
    let wrapper = write_wrapper(&dir.join(".kodevi")).unwrap();
    let input: Vec<String> = input.iter().map(|s| s.to_string()).collect();
    run_to_end(
        &Spec {
            python: python().path,
            wrapper,
            file: path,
            memory_limit: MEMORY_LIMIT,
            busy_after: BUSY_AFTER,
            step: false,
            check: true,
        },
        &input,
        limit,
        10_000,
    )
    .unwrap()
}

#[test]
fn a_check_gives_all_the_input_and_prints_no_prompts() {
    let dir = folder("kontrol");
    let code = "a = int(input('Birinci sayı: '))\nb = int(input('İkinci: '))\nprint(a + b)\n";
    let done = check_in(&dir, code, &["3", "4"], Duration::from_secs(20));
    assert_eq!(done.output, "7\n");
    assert_eq!(done.ending, Ending::Finished);
    assert_eq!((done.inputs_wanted, done.code), (2, Some(0)));
    assert!(done.error.is_none());
    assert!(!done.wanted_more_input(2));

    // One line too few: the second input() sees the end of the input.
    let done = check_in(&dir, code, &["3"], Duration::from_secs(20));
    assert!(done.wanted_more_input(1), "{done:?}");
    assert_eq!(done.output, "");

    // Lines the program never reads do no harm.
    let done = check_in(
        &dir,
        "print('tamam')\n",
        &["1", "2"],
        Duration::from_secs(20),
    );
    assert_eq!(
        (done.output.as_str(), done.ending),
        ("tamam\n", Ending::Finished)
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_check_stops_an_endless_loop_and_too_much_output() {
    let dir = folder("kontrol-sonsuz");
    let started = Instant::now();
    let done = check_in(&dir, "while True:\n    pass\n", &[], Duration::from_secs(2));
    assert_eq!(done.ending, Ending::TimedOut);
    assert_eq!(done.code, None);
    assert!(started.elapsed() < Duration::from_secs(10));

    let done = check_in(
        &dir,
        "while True:\n    print('a')\n",
        &[],
        Duration::from_secs(20),
    );
    assert_eq!(done.ending, Ending::TooMuchOutput);
    assert!(done.output.len() <= 10_000);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_check_cannot_write_delete_or_start_programs() {
    let dir = folder("kontrol-cit");
    std::fs::create_dir_all(&dir).unwrap();
    let kept = dir.join("kalsin.txt");
    std::fs::write(&kept, "öğretmenin dosyası").unwrap();
    let refused = |code: &str| {
        let done = check_in(&dir, code, &[], Duration::from_secs(20));
        let error = done
            .error
            .clone()
            .unwrap_or_else(|| panic!("{code}: {done:?}"));
        assert_eq!(error.kind, "PermissionError", "{code}");
        assert!(error.message.contains("dosya yazamaz"), "{code}: {error:?}");
        done
    };
    refused("open('yeni.txt', 'w').write('x')\n");
    refused("open('kalsin.txt', 'a').write('x')\n");
    refused("import os\nos.open('yeni.txt', os.O_WRONLY | os.O_CREAT)\n");
    refused("import os\nos.remove('kalsin.txt')\n");
    refused("__import__('o' + 's').remove('kalsin.txt')\n");
    refused("import os\nos.rename('kalsin.txt', 'baska.txt')\n");
    refused("import pathlib\npathlib.Path('kalsin.txt').unlink()\n");
    refused("import shutil\nshutil.rmtree('.')\n");
    refused("import os\nos.mkdir('klasor')\n");
    refused("import os\nos.system('echo merhaba')\n");
    refused("import subprocess\nsubprocess.run(['echo', 'merhaba'])\n");
    refused("import ctypes\n");
    refused("import socket\nsocket.create_connection(('127.0.0.1', 9))\n");
    assert_eq!(
        std::fs::read_to_string(&kept).unwrap(),
        "öğretmenin dosyası"
    );
    assert!(!dir.join("yeni.txt").exists());
    assert!(!dir.join("baska.txt").exists());
    assert!(!dir.join("klasor").exists());

    // Reading, ordinary modules and printing still work.
    let done = check_in(
        &dir,
        "import random, math, string, datetime\nprint(open('kalsin.txt', encoding='utf-8').read())\nprint(math.sqrt(16))\n",
        &[],
        Duration::from_secs(20),
    );
    assert_eq!(done.output, "öğretmenin dosyası\n4.0\n", "{done:?}");
    assert!(done.error.is_none());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_ordinary_run_may_still_write_files() {
    let dir = folder("normal-yazar");
    std::fs::create_dir_all(&dir).unwrap();
    let (_run, mut receiver) = start_in(
        &dir,
        "yazar.py",
        "open('not.txt', 'w', encoding='utf-8').write('tamam')\nprint('bitti')\n",
    );
    let events = collect(&mut receiver);
    assert_eq!(
        output(&events).replace("\r\n", "\n"),
        "bitti\n",
        "{events:?}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("not.txt")).unwrap(),
        "tamam"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_kdv_program_runs_steps_and_is_checked_like_a_py_one() {
    // A .kdv file is plain Python (D-075): the runner does not look at the
    // extension. Errors point into the .kdv file, and a step stops on its
    // lines.
    let dir = folder("kdv");
    let (_run, mut events) = start_in(
        &dir,
        "bölme programı.kdv",
        "def bol(a, b):\n    return a / b\n\nprint('önce')\nbol(1, 0)\n",
    );
    let events = collect(&mut events);
    let found = error(&events);
    assert_eq!(found.kind, "ZeroDivisionError");
    let lines: Vec<u32> = found.frames.iter().map(|f| f.line).collect();
    assert_eq!(lines, [5, 2]);
    assert!(
        found
            .frames
            .iter()
            .all(|f| f.file.ends_with("bölme programı.kdv")),
        "{:?}",
        found.frames
    );
    assert!(found.text.contains("bölme programı.kdv"), "{}", found.text);
    assert!(output(&events).contains("önce"));

    let path = dir.join("adim.kdv");
    std::fs::write(&path, "a = 2\nb = a * 3\nprint(b)\n").unwrap();
    let wrapper = write_wrapper(&dir.join(".kodevi")).unwrap();
    let (mut run, mut steps) = Run::start(&Spec {
        python: python().path,
        wrapper,
        file: path,
        memory_limit: MEMORY_LIMIT,
        busy_after: BUSY_AFTER,
        step: true,
        check: false,
    })
    .unwrap();
    let mut lines = Vec::new();
    while lines.len() < 3 {
        if let Event::Step(step) = next(&mut steps) {
            if step.line == 3 {
                assert_eq!(value(&step, "b"), Some("6"));
            }
            lines.push(step.line);
            run.step().unwrap();
        }
    }
    assert_eq!(lines, [1, 2, 3]);
    let rest = collect(&mut steps);
    assert_eq!(output(&rest).replace("\r\n", "\n"), "6\n");

    let checked = {
        let path = dir.join("alistirma.kdv");
        std::fs::write(&path, "ad = input()\nprint('Merhaba', ad)\n").unwrap();
        run_to_end(
            &Spec {
                python: python().path,
                wrapper: write_wrapper(&dir.join(".kodevi")).unwrap(),
                file: path,
                memory_limit: MEMORY_LIMIT,
                busy_after: BUSY_AFTER,
                step: false,
                check: true,
            },
            &["Ece".to_string()],
            Duration::from_secs(10),
            10_000,
        )
        .unwrap()
    };
    assert_eq!(checked.output.replace("\r\n", "\n"), "Merhaba Ece\n");
    let _ = std::fs::remove_dir_all(dir);
}

/// `input()` inside a function: the run waits on the function's own line,
/// the answer comes back through `return`, and stepping goes into the
/// function and stops at the line that asks (finish line, section 2).
#[test]
fn input_inside_a_function_waits_on_its_own_line() {
    let code = "def sor(soru):\n    cevap = input(soru)\n    return cevap\n\nad = sor('Adın ne? ')\nprint('Merhaba ' + ad)\n";
    let dir = folder("girdi-fonksiyon");
    let (mut run, mut events) = start_in(&dir, "sor.py", code);
    let first = wait_for(&mut events, |e| {
        *e == Event::WaitingForInput { line: Some(2) }
    });
    run.send_line("Ayşe").unwrap();
    let rest = collect(&mut events);
    let all = [first, rest.clone()].concat();
    assert!(output(&all).contains("Adın ne? "), "{all:?}");
    assert!(output(&all).contains("Merhaba Ayşe"), "{all:?}");
    assert_eq!(exit(&rest).code, Some(0));
    let _ = std::fs::remove_dir_all(dir);

    let (mut run, mut events) = start_stepping("girdi-fonksiyon-adim", code);
    let mut lines = Vec::new();
    let mut asked_on = None;
    loop {
        match next(&mut events) {
            Event::Step(step) => {
                lines.push((step.line, step.function.clone()));
                run.step().unwrap();
            }
            Event::WaitingForInput { line } => {
                asked_on = line;
                run.send_line("Ayşe").unwrap();
            }
            Event::Output(_) => {}
            Event::Exited(exit) => {
                assert_eq!(exit.code, Some(0));
                break;
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(asked_on, Some(2), "{lines:?}");
    assert!(
        lines.contains(&(2, "sor".to_string())),
        "stepping goes into sor and stops at its input line: {lines:?}"
    );
    assert_eq!(lines.last().map(|(l, _)| *l), Some(6), "{lines:?}");
}

/// Durdur closes a tkinter window that is still open: the run ends as
/// stopped and leaves nothing behind (finish line, section 2).
#[test]
fn durdur_closes_an_open_tkinter_window() {
    if !has_tk(&python()) {
        eprintln!("skipped: this Python has no working tkinter");
        return;
    }
    let dir = folder("pencere-durdur");
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let code = std::fs::read_to_string(examples.join("tiklama-sayaci.py")).unwrap();
    let (run, mut events) = start_in(&dir, "tiklama-sayaci.py", &code);
    // The window is up and the program waits in its main loop.
    std::thread::sleep(Duration::from_secs(3));
    let started = std::time::Instant::now();
    run.stop();
    let rest = collect(&mut events);
    assert!(exit(&rest).stopped, "{rest:?}");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "Durdur took {:?}",
        started.elapsed()
    );
    let _ = std::fs::remove_dir_all(dir);
}
