//! "Kodevi'yi kaldır": from the Start menu entry (`kodevi --kaldir`) and
//! from Ayarlar. Velopack's uninstaller does the work.

use kodevi_i18n::t;
use kodevi_update::UninstallError;

/// What `kodevi --kaldir` does: asks with a plain Windows message box
/// (Windows shows its buttons as Evet and Hayır), then starts the
/// uninstaller. Returns whether it started.
#[cfg(windows)]
pub fn ask_and_uninstall() -> bool {
    use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

    let answer = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(t!("kaldir.baslik"))
        .set_description(t!("kaldir.soru-menu"))
        .set_buttons(MessageButtons::YesNo)
        .show();
    if answer != MessageDialogResult::Yes {
        return false;
    }
    match kodevi_update::uninstall() {
        Ok(()) => true,
        Err(error) => {
            MessageDialog::new()
                .set_level(MessageLevel::Info)
                .set_title(t!("kaldir.baslik"))
                .set_description(problem(&error))
                .set_buttons(MessageButtons::Ok)
                .show();
            false
        }
    }
}

/// Elsewhere there is no installer to undo.
#[cfg(not(windows))]
pub fn ask_and_uninstall() -> bool {
    eprintln!("{}", problem(&UninstallError::NotInstalled));
    false
}

/// Why uninstalling did not start, in plain Turkish.
pub fn problem(error: &UninstallError) -> String {
    match error {
        UninstallError::NotInstalled => t!("kaldir.kurulu-degil").to_string(),
        UninstallError::Portable => t!("kaldir.tasinabilir").to_string(),
        // Velopack's own words are English: the student gets the other way.
        UninstallError::Failed(_) => t!("kaldir.baslamadi").to_string(),
    }
}
