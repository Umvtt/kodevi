//! The `.kdv` file type: double-clicking a Kodevi program opens it in
//! Kodevi (docs/KDV-BICIMI.md, D-075).
//!
//! The keys go under `HKCU\Software\Classes`, so they are only for the
//! student who installed Kodevi and need no administrator. They are written
//! by the install and update hooks and removed by the uninstall hook. A
//! portable Kodevi registers nothing.
//!
//! The keys are written with Windows' own `reg.exe`: calling the registry
//! functions directly would need `unsafe` code or a new dependency.

use std::path::Path;

/// The file extension, with its dot.
pub const EXTENSION: &str = ".kdv";
/// The name Windows knows the file type by.
pub const PROG_ID: &str = "Kodevi.Program";
/// The file type's name, as the student sees it in the Explorer.
pub const TYPE_NAME: &str = "Kodevi programı";

const CLASSES: &str = r"HKCU\Software\Classes";

/// The `reg.exe` arguments that register the file type for the Kodevi
/// installed in `root` (the folder that holds `Update.exe` and `current`).
/// `current` keeps its name across updates.
pub fn add_commands(root: &Path) -> Vec<Vec<String>> {
    let exe = root.join("current").join("kodevi.exe");
    let exe = exe.to_string_lossy();
    let extension = format!(r"{CLASSES}\{EXTENSION}");
    let class = format!(r"{CLASSES}\{PROG_ID}");
    let set = |key: String, name: Option<&str>, value: String| {
        let mut args = vec!["add".to_string(), key];
        match name {
            Some(name) => args.extend(["/v".to_string(), name.to_string()]),
            None => args.push("/ve".to_string()),
        }
        args.extend([
            "/t".to_string(),
            "REG_SZ".to_string(),
            "/d".to_string(),
            value,
            "/f".to_string(),
        ]);
        args
    };
    vec![
        set(extension.clone(), None, PROG_ID.to_string()),
        set(
            format!(r"{extension}\OpenWithProgids"),
            Some(PROG_ID),
            String::new(),
        ),
        set(class.clone(), None, TYPE_NAME.to_string()),
        set(
            format!(r"{class}\DefaultIcon"),
            None,
            format!("\"{exe}\",0"),
        ),
        set(
            format!(r"{class}\shell\open\command"),
            None,
            format!("\"{exe}\" \"%1\""),
        ),
    ]
}

/// The `reg.exe` arguments that remove Kodevi's own key. The `.kdv` key is
/// removed separately, and only while it still points at Kodevi.
pub fn remove_class_command() -> Vec<String> {
    vec![
        "delete".to_string(),
        format!(r"{CLASSES}\{PROG_ID}"),
        "/f".to_string(),
    ]
}

/// True when `reg query` printed that `.kdv` still points at Kodevi.
pub fn points_at_kodevi(query_output: &str) -> bool {
    query_output
        .split_whitespace()
        .any(|word| word.eq_ignore_ascii_case(PROG_ID))
}

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    /// No console window flashes up while the hooks run.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    /// `reg.exe` from the Windows folder, never one found on the `PATH`.
    fn reg() -> Option<PathBuf> {
        let windows = std::env::var_os("SystemRoot")?;
        Some(PathBuf::from(windows).join(r"System32\reg.exe"))
    }

    fn run(args: &[String]) -> Option<Output> {
        Command::new(reg()?)
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()
    }

    pub fn add(root: &Path) {
        if root.join(".portable").exists() {
            return;
        }
        for args in super::add_commands(root) {
            let _ = run(&args);
        }
    }

    pub fn remove() {
        let _ = run(&super::remove_class_command());
        let extension = format!(r"{}\{}", super::CLASSES, super::EXTENSION);
        let query = vec!["query".to_string(), extension.clone(), "/ve".to_string()];
        let still_ours = run(&query).is_some_and(|output| {
            super::points_at_kodevi(&String::from_utf8_lossy(&output.stdout))
        });
        if still_ours {
            let _ = run(&["delete".to_string(), extension, "/f".to_string()]);
        }
    }
}

/// Registers `.kdv` for the Kodevi installed in `root`. Called by the
/// install and update hooks; a failure only means double-clicking a `.kdv`
/// file does not open Kodevi, so it is ignored.
#[cfg(windows)]
pub fn add(root: &Path) {
    windows::add(root);
}

/// Removes the file type. Called by the uninstall hook.
#[cfg(windows)]
pub fn remove() {
    windows::remove();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_point_at_the_current_kodevi_for_this_student_only() {
        let root = Path::new(r"C:\Users\Ayşe\AppData\Local\Kodevi");
        let commands = add_commands(root);
        assert!(commands.iter().all(|args| args[0] == "add"
            && args[1].starts_with(r"HKCU\Software\Classes\")
            && args.last().unwrap() == "/f"));
        let value = |key: &str| {
            commands
                .iter()
                .find(|args| args[1] == key)
                .map(|args| args[args.len() - 2].clone())
        };
        assert_eq!(
            value(r"HKCU\Software\Classes\.kdv").as_deref(),
            Some(PROG_ID)
        );
        assert_eq!(
            value(r"HKCU\Software\Classes\Kodevi.Program").as_deref(),
            Some("Kodevi programı")
        );
        let exe = root.join("current").join("kodevi.exe");
        let exe = exe.to_string_lossy();
        assert_eq!(
            value(r"HKCU\Software\Classes\Kodevi.Program\shell\open\command"),
            Some(format!("\"{exe}\" \"%1\""))
        );
        assert_eq!(
            value(r"HKCU\Software\Classes\Kodevi.Program\DefaultIcon"),
            Some(format!("\"{exe}\",0"))
        );
        // Opening only opens: the command passes the file and nothing else.
        assert!(!commands.iter().flatten().any(|a| a.contains("--")));
    }

    #[test]
    fn uninstalling_leaves_kdv_alone_when_another_program_took_it() {
        assert!(points_at_kodevi(
            "\r\nHKEY_CURRENT_USER\\Software\\Classes\\.kdv\r\n    (Default)    REG_SZ    Kodevi.Program\r\n"
        ));
        assert!(!points_at_kodevi(
            "\r\nHKEY_CURRENT_USER\\Software\\Classes\\.kdv\r\n    (Varsayılan)    REG_SZ    BaşkaProgram.Dosya\r\n"
        ));
        assert!(!points_at_kodevi(""));
        assert_eq!(
            remove_class_command()[1],
            r"HKCU\Software\Classes\Kodevi.Program"
        );
    }
}
