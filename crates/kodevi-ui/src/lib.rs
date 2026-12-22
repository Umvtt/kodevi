//! Kodevi's interface, built with iced.
//!
//! Keep this crate thin: logic lives in the UI-free crates, so the toolkit
//! could be swapped (see docs/DECISIONS.md).

pub(crate) mod about;
pub mod acilis;
pub mod app;
mod clip;
mod clipboard;
mod clock;
mod code_image;
mod code_view;
mod document;
pub mod examples;
pub mod exercise;
pub mod export;
mod files;
mod find;
pub mod flow;
pub mod fonts;
pub mod guide;
pub mod icons;
mod notebook;
mod olcum;
mod palette;
mod programs;
mod quick;
mod reason;
mod recovery;
mod run;
pub mod snapshot;
mod state;
pub mod style;
mod suggest;
mod suggesting;
mod templates;
mod trace;
pub mod uninstall;
pub mod versions;
mod view;

use kodevi_i18n::t;
use kodevi_theme::ThemeKind;

pub use app::{Kodevi, Message, Screen};
pub use recovery::data_folder;

/// The Turkish name of a theme, as shown to the student.
pub fn theme_name(kind: ThemeKind) -> &'static str {
    match kind {
        ThemeKind::Gece => t!("tema.gece"),
        ThemeKind::Gunduz => t!("tema.gunduz"),
        ThemeKind::YuksekKontrast => t!("tema.yuksek-kontrast"),
    }
}

/// The reason shown when something inside Kodevi failed that the student
/// cannot fix (a worker thread that could not start, a picture that could
/// not be drawn). Students never see English internal messages.
pub(crate) fn internal_problem() -> String {
    t!("uygulama.ic-sorun").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{SnapshotRequest, render};

    /// Every screen renders in every theme with the software renderer, and the
    /// picture is not blank.
    #[test]
    fn every_screen_renders_in_every_theme() {
        for screen in Screen::ALL {
            for theme in ThemeKind::ALL {
                let picture = render(SnapshotRequest {
                    screen,
                    theme,
                    width: 1366,
                    height: 768,
                    scale: 1.0,
                })
                .expect("render");
                assert_eq!((picture.width, picture.height), (1366, 768));
                let first = &picture.rgba[..4];
                let distinct = picture.rgba.chunks(4).filter(|px| *px != first).count();
                assert!(distinct > 1_000, "{screen:?} in {theme:?} looks blank");
            }
        }
    }
}
