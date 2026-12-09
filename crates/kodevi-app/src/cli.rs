//! Command-line options. These are developer and IT tools, so their
//! messages are in English like the rest of the developer documentation.

use std::path::PathBuf;
use std::process::ExitCode;

use kodevi_theme::ThemeKind;
use kodevi_ui::Screen;
use kodevi_ui::snapshot::{self, SnapshotRequest};

pub enum Command {
    Run,
    /// Run again with the software renderer forced; holds the other arguments.
    SoftwareRendering(Vec<String>),
    Snapshot(SnapshotRequest, PathBuf),
}

const USAGE: &str = "usage: kodevi [--yazilim-cizimi] | kodevi --snapshot <screen> \
[--tema gece|gunduz|yuksek-kontrast] [--boyut 1366x768] [--olcek 1.5] [--cikti file.png]";

pub fn parse(args: &[String]) -> Result<Command, String> {
    if let Some(i) = args.iter().position(|a| a == "--yazilim-cizimi")
        && std::env::var_os("ICED_BACKEND").is_none()
    {
        let mut rest = args.to_vec();
        rest.remove(i);
        return Ok(Command::SoftwareRendering(rest));
    }
    let Some(i) = args.iter().position(|a| a == "--snapshot") else {
        return Ok(Command::Run);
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

/// Starts Kodevi again with the software renderer forced. Setting the
/// variable for a child process avoids changing this process's environment.
pub fn rerun_with_software_rendering(rest: &[String]) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("cannot find kodevi itself: {error}");
            return ExitCode::FAILURE;
        }
    };
    match std::process::Command::new(exe)
        .args(rest)
        .env("ICED_BACKEND", "tiny-skia")
        .status()
    {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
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
