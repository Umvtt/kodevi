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
        _ => Err("usage: cargo xtask <check|icon|snapshots>".to_string()),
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
    let steps: [(&str, &[&str]); 4] = [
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
const SCREENS: [&str; 24] = [
    "hosgeldin",
    "kod",
    "ara",
    "ayarlar",
    "akis",
    "akis-ekle",
    "akis-kaydet",
    "akis-adim",
    "akis-kontrol",
    "akis-kalip",
    "guncelleme",
    "kaydet",
    "bul",
    "kurtar",
    "komutlar",
    "klasor",
    "cikti",
    "hata",
    "duzelt",
    "son-calisan",
    "rehber",
    "rehber-kart",
    "sunum",
    "hakkinda",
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
