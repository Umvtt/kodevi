//! Kodevi's entry point.
//!
//! - `kodevi`: opens the editor.
//! - `kodevi dosya.kdv` or `kodevi dosya.py`: opens the editor with
//!   that file (nothing runs until the student presses a button).
//! - `kodevi --yazilim-cizimi`: forces the software renderer (for PCs whose
//!   graphics driver is too old or broken). Without it, Kodevi tries the GPU
//!   first and falls back to software drawing on its own, and on a Windows
//!   PC with no real graphics card it draws in software from the second
//!   start on (D-096).
//! - `kodevi --snapshot <ekran> [--tema gece|gunduz|yuksek-kontrast]
//!   [--boyut 1366x768] [--olcek 1.5] [--cikti dosya.png]`: renders a screen
//!   to a PNG without opening a window (used for design checks).
//! - `kodevi --guncelle`: checks for an update, downloads and applies it
//!   without a window (for IT staff and the end-to-end update test).
//! - `kodevi --surum`: prints the built and the installed version.
//! - `kodevi --kaldir`: asks, then uninstalls Kodevi (the Start menu's
//!   "Kodevi'yi kaldır" entry starts this).
//! - `kodevi --cizim-denetimi`: lists the graphics adapters and whether they
//!   are all software stand-ins, with the time the check took. Kodevi runs
//!   it itself a few seconds after start, on Windows, and moves to its
//!   software renderer on the next start when there is no real graphics
//!   card (D-096).
//! - `kodevi rules test`: checks every Hata Yardımcısı rule and runs its
//!   example program (CI runs it).

// No console window behind the editor on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cizim;
mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    kodevi_ui::acilis::begin();
    // Must come first: the installer and the updater start Kodevi with
    // special arguments to run install, update and uninstall steps.
    kodevi_update::startup();
    kodevi_ui::acilis::mark("velopack");

    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse(&args) {
        Ok(cli::Command::Run(start)) => run(start, &args),
        Ok(cli::Command::SoftwareRendering(rest)) => {
            cli::start_with_software_rendering(&rest, false)
        }
        Ok(cli::Command::Snapshot(request, path)) => cli::snapshot(request, &path),
        Ok(cli::Command::Update) => cli::update(),
        Ok(cli::Command::Version) => cli::version(),
        Ok(cli::Command::RulesTest) => cli::rules_test(),
        Ok(cli::Command::GraphicsCheck) => cizim::report(),
        Ok(cli::Command::Uninstall) => {
            if kodevi_ui::uninstall::ask_and_uninstall() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(start: Option<std::path::PathBuf>, args: &[String]) -> ExitCode {
    // On a PC whose last check found no real graphics card, Kodevi's own
    // software renderer draws better than wgpu on Windows' stand-in (D-096).
    if cizim::switch_now() {
        kodevi_ui::acilis::mark("cizim-yazilima-geciliyor");
        return cli::start_with_software_rendering(args, true);
    }
    cizim::check_in_background();
    // The first start after Windows boots spends seconds reading the
    // computer's own fonts (the window library does it before the first
    // picture). Start that now, beside the window and graphics card set-up,
    // instead of after them (round 15, D-090).
    kodevi_ui::fonts::warm_up_in_background();
    let mut app = iced::application(
        move || kodevi_ui::Kodevi::boot_with(start.clone()),
        kodevi_ui::Kodevi::update,
        kodevi_ui::Kodevi::view,
    )
    .title(kodevi_ui::Kodevi::title)
    .theme(kodevi_ui::Kodevi::theme)
    .subscription(kodevi_ui::Kodevi::subscription)
    .default_font(kodevi_ui::fonts::UI)
    .window(window_settings())
    .antialiasing(true);
    for file in kodevi_ui::fonts::all_files() {
        app = app.font(file);
    }
    kodevi_ui::acilis::mark("pencere-hazirligi");
    match app.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Kodevi could not start: {error}");
            ExitCode::FAILURE
        }
    }
}

fn window_settings() -> iced::window::Settings {
    iced::window::Settings {
        size: iced::Size::new(1280.0, 720.0),
        min_size: Some(iced::Size::new(800.0, 500.0)),
        icon: window_icon(),
        // Closing goes through Kodevi first, so a downloaded update can be
        // applied once the window is gone.
        exit_on_close_request: false,
        ..iced::window::Settings::default()
    }
}

/// Decodes the bundled 64 px logo for the window and taskbar icon.
fn window_icon() -> Option<iced::window::Icon> {
    let decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!(
        "../../../assets/logo/kodevi-64.png"
    )));
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut rgba).ok()?;
    rgba.truncate(info.buffer_size());
    iced::window::icon::from_rgba(rgba, info.width, info.height).ok()
}
