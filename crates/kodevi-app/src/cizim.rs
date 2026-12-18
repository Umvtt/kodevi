//! Drawing on a PC with no real graphics card (round 41, D-096).
//!
//! When Windows offers only its software stand-in (WARP, "Microsoft Basic
//! Render Driver"), wgpu draws on the processor anyway, and on the GitHub
//! runner that costs about 70 MB more memory and makes keys wait while a
//! program prints. Kodevi's own software renderer does better there. iced
//! reads the renderer only from `ICED_BACKEND`, which this process cannot
//! set for itself (`unsafe` is forbidden), so Kodevi starts itself again
//! with it set, as `--yazilim-cizimi` does.
//!
//! Asking which adapters there are costs a little, so it is done a few
//! seconds after the window opens, in a separate short-lived Kodevi
//! (`kodevi --cizim-denetimi`), and the answer is kept in `cizim.txt` in
//! Kodevi's data folder for the next start. Someone who sets
//! `ICED_BACKEND` themselves (or uses `--yazilim-cizimi`) is left alone.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::time::{Duration, Instant};

use iced::wgpu;

/// The file in Kodevi's data folder that keeps the last answer.
const FILE: &str = "cizim.txt";
/// Set by Kodevi for itself when it moved to software drawing on its own,
/// so that copy still checks the adapters (a driver may come later).
pub const AUTOMATIC: &str = "KODEVI_YAZILIM_CIZIMI_OTOMATIK";
/// How long after start the check waits, so it never slows the window.
const DELAY: Duration = Duration::from_secs(5);
/// A check that takes longer than this is stopped and gives no answer.
const LIMIT: Duration = Duration::from_secs(15);

/// What the adapters add up to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// No adapter at all: iced already falls back to its software renderer.
    None,
    /// Every adapter is a software stand-in that draws on the processor.
    OnlySoftware,
    /// At least one real graphics adapter.
    Card,
}

impl Verdict {
    pub fn key(self) -> &'static str {
        match self {
            Verdict::None => "yok",
            Verdict::OnlySoftware => "yalniz-yazilim",
            Verdict::Card => "kart",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        [Verdict::None, Verdict::OnlySoftware, Verdict::Card]
            .into_iter()
            .find(|v| v.key() == key)
    }
}

pub fn verdict(types: impl IntoIterator<Item = wgpu::DeviceType>) -> Verdict {
    let mut seen = false;
    for kind in types {
        if kind != wgpu::DeviceType::Cpu {
            return Verdict::Card;
        }
        seen = true;
    }
    if seen {
        Verdict::OnlySoftware
    } else {
        Verdict::None
    }
}

/// `kodevi --cizim-denetimi`: the verdict over every backend iced may use,
/// the time it took and the adapters, on one line.
pub fn report() -> ExitCode {
    let started = Instant::now();
    let backends = wgpu::Backends::all();
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends,
        ..Default::default()
    });
    let infos: Vec<wgpu::AdapterInfo> = instance
        .enumerate_adapters(backends)
        .iter()
        .map(wgpu::Adapter::get_info)
        .collect();
    let found: Vec<String> = infos
        .iter()
        .map(|info| format!("{} ({:?}, {:?})", info.name, info.device_type, info.backend))
        .collect();
    println!(
        "{} in {} ms: {}",
        verdict(infos.iter().map(|info| info.device_type)).key(),
        started.elapsed().as_millis(),
        if found.is_empty() {
            "no adapter".to_string()
        } else {
            found.join("; ")
        }
    );
    ExitCode::SUCCESS
}

/// The verdict at the start of `kodevi --cizim-denetimi`'s line.
fn parse_report(text: &str) -> Option<Verdict> {
    Verdict::from_key(text.split_whitespace().next()?)
}

fn file(folder: &Path) -> PathBuf {
    folder.join(FILE)
}

/// The answer the last check left, if any.
fn remembered(folder: &Path) -> Option<Verdict> {
    Verdict::from_key(std::fs::read_to_string(file(folder)).ok()?.trim())
}

/// Keeps `verdict` for the next start; writes only when it changed.
fn remember(folder: &Path, verdict: Verdict) {
    if remembered(folder) != Some(verdict) {
        let _ = std::fs::create_dir_all(folder);
        let _ = std::fs::write(file(folder), verdict.key());
    }
}

/// Whether nobody chose a renderer by hand: either `ICED_BACKEND` is unset,
/// or Kodevi set it for itself.
fn left_to_kodevi(iced_backend: Option<&OsString>, automatic: bool) -> bool {
    iced_backend.is_none() || automatic
}

/// Whether this start should move to the software renderer before opening
/// a window: on Windows, when nobody chose a renderer and the last check
/// found only a software adapter.
pub fn switch_now() -> bool {
    cfg!(windows)
        && std::env::var_os("ICED_BACKEND").is_none()
        && kodevi_ui::data_folder()
            .and_then(|folder| remembered(&folder))
            .is_some_and(|v| v == Verdict::OnlySoftware)
}

/// On Windows, when nobody chose a renderer, checks the adapters a few
/// seconds after start, beside the window, and keeps the answer.
pub fn check_in_background() {
    let iced_backend = std::env::var_os("ICED_BACKEND");
    let automatic = std::env::var_os(AUTOMATIC).is_some();
    if !cfg!(windows) || !left_to_kodevi(iced_backend.as_ref(), automatic) {
        return;
    }
    let Some(folder) = kodevi_ui::data_folder() else {
        return;
    };
    std::thread::spawn(move || {
        std::thread::sleep(DELAY);
        if let Some(verdict) = ask() {
            kodevi_ui::acilis::mark(&format!("cizim-denetimi-{}", verdict.key()));
            remember(&folder, verdict);
        }
    });
}

/// Runs `kodevi --cizim-denetimi` and reads its verdict. A separate
/// process keeps the graphics libraries out of a window that draws in
/// software, and a check that hangs cannot hold up the window.
fn ask() -> Option<Verdict> {
    let exe = std::env::current_exe().ok()?;
    let mut child = std::process::Command::new(exe)
        .arg("--cizim-denetimi")
        .env_remove("ICED_BACKEND")
        .env_remove(AUTOMATIC)
        .env_remove(kodevi_ui::acilis::VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < LIMIT => {
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut text = String::new();
    std::io::Read::read_to_string(&mut child.stdout.take()?, &mut text).ok()?;
    parse_report(&text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::DeviceType::*;

    #[test]
    fn only_software_needs_every_adapter_to_be_a_software_one() {
        assert_eq!(verdict([]), Verdict::None);
        assert_eq!(verdict([Cpu]), Verdict::OnlySoftware);
        assert_eq!(verdict([Cpu, Cpu]), Verdict::OnlySoftware);
        assert_eq!(verdict([Cpu, IntegratedGpu]), Verdict::Card);
        assert_eq!(verdict([DiscreteGpu, Cpu]), Verdict::Card);
        assert_eq!(verdict([Other]), Verdict::Card);
        assert_eq!(verdict([VirtualGpu]), Verdict::Card);
    }

    #[test]
    fn the_report_line_gives_its_verdict_back() {
        let line = "yalniz-yazilim in 27 ms: Microsoft Basic Render Driver (Cpu, Dx12)\n";
        assert_eq!(parse_report(line), Some(Verdict::OnlySoftware));
        assert_eq!(parse_report("kart in 40 ms: x"), Some(Verdict::Card));
        assert_eq!(parse_report("yok in 3 ms: no adapter"), Some(Verdict::None));
        assert_eq!(parse_report(""), None);
        assert_eq!(parse_report("something else"), None);
    }

    #[test]
    fn the_answer_is_kept_for_the_next_start() {
        let folder = std::env::temp_dir().join(format!("kodevi-cizim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        assert_eq!(remembered(&folder), None);
        remember(&folder, Verdict::OnlySoftware);
        assert_eq!(remembered(&folder), Some(Verdict::OnlySoftware));
        remember(&folder, Verdict::Card);
        assert_eq!(remembered(&folder), Some(Verdict::Card));
        std::fs::write(file(&folder), "bozuk").unwrap();
        assert_eq!(remembered(&folder), None);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_renderer_chosen_by_hand_is_left_alone() {
        let chosen = OsString::from("wgpu");
        assert!(left_to_kodevi(None, false));
        assert!(!left_to_kodevi(Some(&chosen), false));
        assert!(left_to_kodevi(Some(&chosen), true));
    }
}
