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
    let first = wait_for(&mut events, |e| *e == Event::WaitingForInput);
    run.send_line("Ayşe").unwrap();
    let between = wait_for(&mut events, |e| *e == Event::WaitingForInput);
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
    let error = error(&events);
    assert_eq!(error.kind, "SyntaxError");
    assert_eq!(error.line, 2);
    assert!(error.frames.is_empty());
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
    assert!(!events.contains(&Event::WaitingForInput));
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
            Event::WaitingForInput,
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
