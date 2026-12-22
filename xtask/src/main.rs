//! Developer tasks for Kodevi.
//!
//! - `cargo xtask check`: runs every quality gate that CI runs, in one go.
//! - `cargo xtask icon`: renders `assets/logo/kodevi.svg` to PNG files and a
//!   multi-size Windows `.ico`.
//! - `cargo xtask snapshots`: renders every screen in every theme. The
//!   1366×768 / 100 % set goes to `docs/ekran-goruntuleri/` (kept in git);
//!   1920×1080 and 150 % go to `target/ekran-goruntuleri/` (CI uploads them).

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Sizes of the Windows icon, as the design spec asks.
const ICON_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    let result = match task.as_str() {
        "check" => check(),
        "icon" => icon(),
        "snapshots" => snapshots(),
        "notices" => notices(false),
        "notices-check" => notices(true),
        "gif" => gif(),
        _ => Err("usage: cargo xtask <check|icon|snapshots|notices|notices-check|gif>".to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Runs the same checks as CI. Tools that are not installed (cargo-deny,
/// cargo-audit) are reported as skipped instead of failing.
fn check() -> Result<(), String> {
    let steps: [(&str, &[&str]); 5] = [
        ("format", &["fmt", "--all", "--check"]),
        (
            "lint",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        (
            "tests (includes text catalog, contrast and snapshot checks)",
            &["test", "--workspace"],
        ),
        ("licenses and advisories", &["deny", "check"]),
        ("Rust library list", &["xtask", "notices-check"]),
    ];
    let mut failed = Vec::new();
    for (name, args) in steps {
        println!("==> {name}: cargo {}", args.join(" "));
        let status = Command::new("cargo")
            .args(args)
            .current_dir(root())
            .status();
        match status {
            Ok(s) if s.success() => {}
            Ok(_) if args[0] == "deny" && !tool_installed("cargo-deny") => {
                println!("    skipped: cargo-deny is not installed (CI runs it)");
            }
            _ => failed.push(name),
        }
    }
    if tool_installed("cargo-audit") {
        let ok = Command::new("cargo")
            .arg("audit")
            .current_dir(root())
            .status();
        if !ok.is_ok_and(|s| s.success()) {
            failed.push("security advisories");
        }
    } else {
        println!("==> security advisories: skipped, cargo-audit is not installed (CI runs it)");
    }
    if failed.is_empty() {
        println!("all checks passed");
        Ok(())
    } else {
        Err(format!("failed: {}", failed.join(", ")))
    }
}

/// The generated list of Rust libraries inside `kodevi.exe`.
const RUST_NOTICES: &str = "THIRD_PARTY_RUST.md";

/// Writes (or, with `check`, compares) THIRD_PARTY_RUST.md: every Rust
/// library built into the Windows program, with its version and license,
/// from `cargo tree`. Needs no extra tool.
fn notices(check: bool) -> Result<(), String> {
    let output = Command::new("cargo")
        .args([
            "tree",
            "-p",
            "kodevi-app",
            "--target",
            "x86_64-pc-windows-msvc",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--locked",
            "--format",
            "{p}\t{l}",
        ])
        .current_dir(root())
        .output()
        .map_err(|e| format!("cargo tree: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let tree = String::from_utf8_lossy(&output.stdout);
    let text = rust_notices(&tree);
    let path = root().join(RUST_NOTICES);
    if check {
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if current.replace("\r\n", "\n") != text {
            return Err(format!(
                "{RUST_NOTICES} is out of date: run `cargo xtask notices`"
            ));
        }
        println!("{RUST_NOTICES} is up to date");
        return Ok(());
    }
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    println!("wrote {RUST_NOTICES}");
    Ok(())
}

/// The Markdown list from `cargo tree` lines (`name vX.Y.Z (path)\tlicense`).
/// Kodevi's own crates (those with a path) are left out.
fn rust_notices(tree: &str) -> String {
    let mut rows: Vec<(String, String, String)> = tree
        .lines()
        .filter_map(|line| {
            let (package, license) = line.split_once('\t')?;
            let license = license.trim_end_matches(" (*)").trim();
            let mut words = package.split_whitespace();
            let name = words.next()?;
            let version = words.next()?.trim_start_matches('v');
            if words.next().is_some() {
                return None;
            }
            let license = if license.is_empty() { "?" } else { license };
            Some((name.to_string(), version.to_string(), license.to_string()))
        })
        .collect();
    rows.sort();
    rows.dedup();
    let mut out = String::from(
        "# Rust libraries in Kodevi\n\n\
         Generated by `cargo xtask notices` from `cargo tree` for the Windows\n\
         program; do not edit by hand. Every license here is on the allow-list\n\
         in `deny.toml`, which CI checks on every push. Where a library offers\n\
         a choice (\"MIT OR Apache-2.0\"), Kodevi uses it under the first\n\
         permissive one.\n\n\
         | Library | Version | License |\n| --- | --- | --- |\n",
    );
    for (name, version, license) in &rows {
        out.push_str(&format!("| {name} | {version} | {license} |\n"));
    }
    out.push_str(&format!("\n{} libraries.\n", rows.len()));
    out
}

/// The README's GIF: these snapshot pictures (Gündüz theme, 1366×768,
/// 100 %) shown one after another, 2.5 seconds each.
const GIF_FRAMES: [&str; 8] = [
    "baslangic",
    "akis-bos",
    "akis-ekle",
    "akis-adim",
    "kod",
    "girdi",
    "hata",
    "duzelt",
];
const GIF: &str = "docs/ekran-goruntuleri/kodevi-tanitim.gif";

/// Makes the README GIF again from the snapshot pictures in
/// docs/ekran-goruntuleri (run `cargo xtask snapshots` first when the screens
/// changed). Needs ffmpeg on PATH; nothing else in the build or CI does.
fn gif() -> Result<(), String> {
    if !tool_installed_with("ffmpeg", "-version") {
        return Err("ffmpeg is not installed: only `cargo xtask gif` needs it \
                    (https://ffmpeg.org/download.html, or `winget install ffmpeg`)"
            .to_string());
    }
    let docs = root().join("docs/ekran-goruntuleri");
    let work = root().join("target/gif");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    for (i, screen) in GIF_FRAMES.iter().enumerate() {
        let from = docs.join(format!("{screen}-gunduz-1366x768-100.png"));
        std::fs::copy(&from, work.join(format!("f{i}.png")))
            .map_err(|e| format!("{}: {e}", from.display()))?;
    }
    let status = Command::new("ffmpeg")
        .args(gif_ffmpeg_args())
        .arg(root().join(GIF))
        .current_dir(&work)
        .status()
        .map_err(|e| format!("ffmpeg: {e}"))?;
    if !status.success() {
        return Err("ffmpeg failed".to_string());
    }
    println!("wrote {GIF}");
    Ok(())
}

/// ffmpeg's arguments before the output path: frames f0.png…f7.png at 0.4
/// per second, 1024 pixels wide, one 128-color palette for all frames, no
/// dithering (flat UI colors stay flat), looping forever.
fn gif_ffmpeg_args() -> [&'static str; 11] {
    [
        "-loglevel",
        "error",
        "-y",
        "-framerate",
        "0.4",
        "-i",
        "f%d.png",
        "-vf",
        "scale=1024:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse=dither=none",
        "-loop",
        "0",
    ]
}

fn tool_installed_with(name: &str, flag: &str) -> bool {
    Command::new(name)
        .arg(flag)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn tool_installed(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn icon() -> Result<(), String> {
    let logo = root().join("assets/logo");
    let svg = std::fs::read(logo.join("kodevi.svg")).map_err(|e| e.to_string())?;
    let tree = resvg::usvg::Tree::from_data(
        &svg,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .map_err(|e| e.to_string())?;

    let mut entries = Vec::new();
    for size in ICON_SIZES {
        let png = render_png(&tree, size)?;
        std::fs::write(logo.join(format!("kodevi-{size}.png")), &png).map_err(|e| e.to_string())?;
        entries.push((size, png));
    }
    std::fs::write(logo.join("kodevi.ico"), ico(&entries)).map_err(|e| e.to_string())?;
    println!(
        "wrote {} PNG files and kodevi.ico to {}",
        entries.len(),
        logo.display()
    );
    Ok(())
}

fn render_png(tree: &resvg::usvg::Tree, size: u32) -> Result<Vec<u8>, String> {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).ok_or("bad icon size")?;
    let scale = size as f32 / tree.size().width();
    resvg::render(
        tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().map_err(|e| e.to_string())
}

/// Builds a `.ico` file whose images are stored as PNG (supported since
/// Windows Vista). Layout: a 6-byte header, one 16-byte entry per image,
/// then the PNG data.
fn ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, png) in images {
        // A width or height of 256 is written as 0.
        let side = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[side, side, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // color planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in images {
        out.extend_from_slice(png);
    }
    out
}

/// Screens and themes known to `kodevi --snapshot`.
const SCREENS: [&str; 37] = [
    "baslangic",
    "kod",
    "ayarlar",
    "akis",
    "akis-ekle",
    "akis-kaydet",
    "akis-adim",
    "kod-adim",
    "akis-adim-hata",
    "akis-bos",
    "girdi",
    "iz-tablosu",
    "hizli-dene",
    "akis-kontrol",
    "akis-kalip",
    "guncelleme",
    "menu",
    "bul",
    "kurtar",
    "komutlar",
    "cikti",
    "hata",
    "hata-defteri",
    "duzelt",
    "son-calisan",
    "rehber",
    "rehber-kart",
    "kod-oneri",
    "kod-oneri-nokta",
    "kod-ipucu",
    "akis-oneri",
    "alistirmalar",
    "alistirma",
    "alistirma-akis",
    "sunum",
    "hakkinda",
    "tanitim",
];
const THEMES: [&str; 3] = ["gece", "gunduz", "yuksek-kontrast"];

fn snapshots() -> Result<(), String> {
    let status = Command::new("cargo")
        .args(["build", "--release", "-p", "kodevi-app"])
        .current_dir(root())
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("building kodevi failed".to_string());
    }
    let exe = root()
        .join("target/release")
        .join(format!("kodevi{}", std::env::consts::EXE_SUFFIX));
    let docs = root().join("docs/ekran-goruntuleri");
    let extra = root().join("target/ekran-goruntuleri");
    std::fs::create_dir_all(&docs).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&extra).map_err(|e| e.to_string())?;
    let mut count = 0;
    for screen in SCREENS {
        for theme in THEMES {
            for (size, scale) in [
                ("1366x768", "1"),
                ("1366x768", "1.5"),
                ("1920x1080", "1"),
                ("1920x1080", "1.5"),
            ] {
                let percent = if scale == "1" { "100" } else { "150" };
                let name = format!("{screen}-{theme}-{size}-{percent}.png");
                let folder = if size == "1366x768" && scale == "1" {
                    &docs
                } else {
                    &extra
                };
                let ok = Command::new(&exe)
                    .args([
                        "--snapshot",
                        screen,
                        "--tema",
                        theme,
                        "--boyut",
                        size,
                        "--olcek",
                        scale,
                    ])
                    .arg("--cikti")
                    .arg(folder.join(&name))
                    .output()
                    .map_err(|e| e.to_string())?;
                if !ok.status.success() {
                    return Err(format!("{name}: {}", String::from_utf8_lossy(&ok.stderr)));
                }
                count += 1;
            }
        }
    }
    println!("rendered {count} snapshots");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{GIF_FRAMES, SCREENS, gif_ffmpeg_args, root, rust_notices};

    #[test]
    fn every_gif_frame_is_a_snapshot_in_the_repository() {
        for screen in GIF_FRAMES {
            assert!(SCREENS.contains(&screen), "{screen}");
            let png = root().join(format!(
                "docs/ekran-goruntuleri/{screen}-gunduz-1366x768-100.png"
            ));
            assert!(png.is_file(), "{}", png.display());
        }
        let args = gif_ffmpeg_args();
        // Eight frames f0..f7 at 2.5 s each, looping forever.
        assert_eq!(GIF_FRAMES.len(), 8);
        assert!(args.windows(2).any(|w| w == ["-framerate", "0.4"]));
        assert!(args.ends_with(&["-loop", "0"]));
    }

    #[test]
    fn the_rust_list_skips_kodevis_own_crates_and_repeats() {
        let tree = "kodevi-app v0.1.4 (/src/crates/kodevi-app)\tMIT\n\
                    iced v0.14.0\tMIT\n\
                    ropey v1.6.1\tMIT\n\
                    iced v0.14.0\tMIT (*)\n\
                    ring v0.17.14\tApache-2.0 AND ISC\n";
        let text = rust_notices(tree);
        assert!(text.contains("| iced | 0.14.0 | MIT |"));
        assert!(text.contains("| ring | 0.17.14 | Apache-2.0 AND ISC |"));
        assert!(!text.contains("kodevi-app"));
        assert!(text.ends_with("\n3 libraries.\n"));
    }
}
