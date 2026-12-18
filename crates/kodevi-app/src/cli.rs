//! Command-line options. These are developer and IT tools, so their
//! messages are in English like the rest of the developer documentation.

use std::path::PathBuf;
use std::process::ExitCode;

use kodevi_theme::ThemeKind;
use kodevi_ui::Screen;
use kodevi_ui::snapshot::{self, SnapshotRequest};

pub enum Command {
    /// Open the window, with a program or an ödev paketi to open, if given.
    Run(Option<PathBuf>),
    /// Run again with the software renderer forced; holds the other arguments.
    SoftwareRendering(Vec<String>),
    Snapshot(SnapshotRequest, PathBuf),
    /// Check for an update, download it and apply it, without a window.
    Update,
    /// Print the built and the installed version.
    Version,
    /// Ask, then start the uninstaller (the Start menu's "Kodevi'yi kaldır").
    Uninstall,
    /// Check every Hata Yardımcısı rule and run its example.
    RulesTest,
    /// List the graphics adapters and time the check (round 41).
    GraphicsCheck,
}

const USAGE: &str = "usage: kodevi [--yazilim-cizimi] [file.kdv | file.py] | kodevi --guncelle | kodevi --surum \
| kodevi --kaldir | kodevi --cizim-denetimi | kodevi rules test \
| kodevi --snapshot <screen> [--tema gece|gunduz|yuksek-kontrast] [--boyut 1366x768] \
[--olcek 1.5] [--cikti file.png]";

/// Exit codes of `kodevi --guncelle`. 0 means an update was downloaded and is
/// applied right after Kodevi exits, by the same path the window uses when
/// it closes with an update waiting.
pub mod update_exit {
    pub const UP_TO_DATE: u8 = 3;
    pub const NOT_INSTALLED: u8 = 4;
    pub const FAILED: u8 = 5;
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    if args.iter().any(|a| a == "--guncelle") {
        return Ok(Command::Update);
    }
    if args.iter().any(|a| a == "--surum") {
        return Ok(Command::Version);
    }
    if args.iter().any(|a| a == "--cizim-denetimi") {
        return Ok(Command::GraphicsCheck);
    }
    if args.first().map(String::as_str) == Some("rules") {
        return match args.get(1).map(String::as_str) {
            Some("test") if args.len() == 2 => Ok(Command::RulesTest),
            _ => Err(USAGE.to_string()),
        };
    }
    if args.iter().any(|a| a == kodevi_update::shortcut::ARGUMENT) {
        return Ok(Command::Uninstall);
    }
    if let Some(i) = args.iter().position(|a| a == "--yazilim-cizimi")
        && std::env::var_os("ICED_BACKEND").is_none()
    {
        let mut rest = args.to_vec();
        rest.remove(i);
        return Ok(Command::SoftwareRendering(rest));
    }
    let Some(i) = args.iter().position(|a| a == "--snapshot") else {
        // Flags this version does not know are ignored, as before.
        let files: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
        return match files.as_slice() {
            [] => Ok(Command::Run(None)),
            [file] => Ok(Command::Run(Some(PathBuf::from(file)))),
            _ => Err(USAGE.to_string()),
        };
    };
    let screen_key = args.get(i + 1).ok_or(USAGE)?;
    let screen = Screen::from_key(screen_key).ok_or_else(|| {
        let known: Vec<_> = Screen::ALL.iter().map(|s| s.key()).collect();
        format!(
            "unknown screen `{screen_key}`, known screens: {}",
            known.join(", ")
        )
    })?;
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };

    let theme = match value("--tema").map(String::as_str) {
        None => ThemeKind::Gece,
        Some(key) => ThemeKind::ALL
            .into_iter()
            .find(|k| k.key() == key)
            .ok_or_else(|| format!("unknown theme `{key}`"))?,
    };
    let (width, height) = match value("--boyut") {
        None => (1366, 768),
        Some(text) => {
            let (w, h) = text
                .split_once('x')
                .ok_or("--boyut must look like 1366x768")?;
            let parse = |v: &str| {
                v.parse::<u32>()
                    .map_err(|_| "--boyut must look like 1366x768".to_string())
            };
            (parse(w)?, parse(h)?)
        }
    };
    let scale = match value("--olcek") {
        None => 1.0,
        Some(text) => text
            .parse::<f32>()
            .ok()
            .filter(|s| (0.5..=3.0).contains(s))
            .ok_or("--olcek must be a number between 0.5 and 3")?,
    };
    let path = value("--cikti")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("{}-{}.png", screen.key(), theme.key())));
    Ok(Command::Snapshot(
        SnapshotRequest {
            screen,
            theme,
            width,
            height,
            scale,
        },
        path,
    ))
}

/// Starts Kodevi again with the software renderer forced, and returns
/// without waiting, so only the new copy stays open (and an update applied
/// when it closes finds no other Kodevi holding the program file). Setting
/// the variable for a child process avoids changing this process's
/// environment. `automatic` marks a move Kodevi made on its own (D-096).
pub fn start_with_software_rendering(rest: &[String], automatic: bool) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("cannot find kodevi itself: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut command = std::process::Command::new(exe);
    command.args(rest).env("ICED_BACKEND", "tiny-skia");
    if automatic {
        command.env(crate::cizim::AUTOMATIC, "1");
    }
    match command.spawn() {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cannot start kodevi: {error}");
            ExitCode::FAILURE
        }
    }
}

pub fn snapshot(request: SnapshotRequest, path: &std::path::Path) -> ExitCode {
    match snapshot::render(request).and_then(|picture| picture.save_png(path)) {
        Ok(()) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("snapshot failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// `kodevi --guncelle`: for IT staff and for the end-to-end update test.
/// Prints what happened in English, like the other command-line tools.
pub fn update() -> ExitCode {
    use kodevi_update::{CheckOutcome, UpdateError, Updater};
    let updater = match Updater::new() {
        Ok(updater) => updater,
        Err(_) => {
            eprintln!("Kodevi is not installed with the installer; nothing to update");
            return ExitCode::from(update_exit::NOT_INSTALLED);
        }
    };
    if updater.pending().is_none() {
        match updater.check_and_download() {
            Ok(CheckOutcome::UpToDate) => {
                println!("Kodevi {} is up to date", updater.current_version());
                return ExitCode::from(update_exit::UP_TO_DATE);
            }
            Ok(CheckOutcome::Ready { version }) => println!("downloaded Kodevi {version}"),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(update_exit::FAILED);
            }
        }
    }
    if let Some(clock) = updater.clock() {
        clock.record(std::time::SystemTime::now());
    }
    match updater.apply_after_exit() {
        Ok(()) => {
            println!("the update is applied once Kodevi has closed");
            ExitCode::SUCCESS
        }
        Err(UpdateError::NotInstalled) => ExitCode::from(update_exit::NOT_INSTALLED),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(update_exit::FAILED)
        }
    }
}

/// `kodevi --surum`: the built version and, when installed, the installed one.
/// `kodevi rules test`: every rule file is valid and every example is
/// explained by its own rule.
pub fn rules_test() -> ExitCode {
    let report = kodevi_errors::check::everything();
    for problem in &report.problems {
        println!("FAIL {problem}");
    }
    println!(
        "{} rules, {} examples run, {} problems",
        report.rules,
        report.examples,
        report.problems.len()
    );
    if report.problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

pub fn version() -> ExitCode {
    println!("kodevi {}", env!("CARGO_PKG_VERSION"));
    match kodevi_update::Updater::new() {
        Ok(updater) => println!("installed {}", updater.current_version()),
        Err(_) => println!("not installed"),
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn the_graphics_check_opens_no_window() {
        assert!(matches!(
            parse(&args(&["--cizim-denetimi"])),
            Ok(Command::GraphicsCheck)
        ));
    }

    #[test]
    fn a_file_on_the_command_line_is_opened() {
        assert!(matches!(parse(&args(&[])), Ok(Command::Run(None))));
        assert!(matches!(
            parse(&args(&["odev.py"])),
            Ok(Command::Run(Some(p))) if p.as_os_str() == "odev.py"
        ));
        // Unknown flags are still ignored, and only one file is taken.
        assert!(matches!(
            parse(&args(&["--bilinmeyen", "a.py"])),
            Ok(Command::Run(Some(p))) if p.as_os_str() == "a.py"
        ));
        assert!(parse(&args(&["a.py", "b.py"])).is_err());
    }
}
