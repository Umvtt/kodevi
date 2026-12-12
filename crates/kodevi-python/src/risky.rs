//! Finds code that clearly deletes files or runs other programs, so the
//! editor can show a gentle İpucu before it runs. Beginners copy such code
//! without understanding it.
//!
//! This is a hint, not a guard: it looks for well-known names outside
//! strings and comments, and a student who wants to hide them can.

use crate::highlight::{LineState, TokenKind, highlight_line};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskKind {
    /// Deletes files or folders (`os.remove`, `shutil.rmtree`, …).
    Deletes,
    /// Runs another program or a system command (`os.system`,
    /// `subprocess`, …).
    RunsCommands,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Risk {
    pub kind: RiskKind,
    /// 1-based.
    pub line: usize,
    /// What was found, as written: "os.remove", "subprocess", ".unlink".
    pub name: String,
}

/// `module.function` pairs, also matched after `from module import`.
const CALLS: &[(&str, &str, RiskKind)] = &[
    ("os", "remove", RiskKind::Deletes),
    ("os", "unlink", RiskKind::Deletes),
    ("os", "rmdir", RiskKind::Deletes),
    ("os", "removedirs", RiskKind::Deletes),
    ("shutil", "rmtree", RiskKind::Deletes),
    ("os", "system", RiskKind::RunsCommands),
    ("os", "popen", RiskKind::RunsCommands),
    ("os", "startfile", RiskKind::RunsCommands),
    ("os", "execv", RiskKind::RunsCommands),
    ("os", "execl", RiskKind::RunsCommands),
    ("os", "spawnv", RiskKind::RunsCommands),
    ("os", "spawnl", RiskKind::RunsCommands),
];

/// Methods with no other common meaning (`pathlib.Path`).
const METHODS: &[(&str, RiskKind)] = &[("unlink", RiskKind::Deletes), ("rmdir", RiskKind::Deletes)];

/// Modules that exist only to run other programs.
const MODULES: &[&str] = &["subprocess"];

/// Every risky name in `source`, in order.
pub fn find(source: &str) -> Vec<Risk> {
    let mut risks = Vec::new();
    let mut state = LineState::Normal;
    for (index, line) in source.lines().enumerate() {
        let (tokens, next) = highlight_line(line, state);
        state = next;
        // Strings and comments become spaces, so names inside them never
        // count.
        let mut code: String = line.to_string();
        for token in &tokens {
            if matches!(token.kind, TokenKind::String | TokenKind::Comment) {
                let blank = " ".repeat(code[token.start..token.end].chars().count());
                code.replace_range(token.start..token.end, &blank);
            }
        }
        check_line(&code, index + 1, &mut risks);
    }
    risks
}

fn check_line(code: &str, line: usize, risks: &mut Vec<Risk>) {
    let mut push = |kind, name: String| {
        if !risks.iter().any(|r| r.line == line && r.name == name) {
            risks.push(Risk { kind, line, name });
        }
    };
    let words = dotted_names(code);

    // from os import remove, system
    if let [(first, _), (module, _), (import, _), rest @ ..] = words.as_slice()
        && first == "from"
        && import == "import"
    {
        for (name, _) in rest {
            if let Some((_, _, kind)) = CALLS.iter().find(|(m, f, _)| m == module && f == name) {
                push(*kind, format!("{module}.{name}"));
            }
        }
    }

    for (name, followed_by_call) in &words {
        let parts: Vec<&str> = name.split('.').collect();
        if let Some(module) = parts.iter().find(|part| MODULES.contains(part)) {
            push(RiskKind::RunsCommands, (*module).to_string());
            continue;
        }
        if let [.., module, function] = parts.as_slice() {
            if let Some((_, _, kind)) = CALLS.iter().find(|(m, f, _)| m == module && f == function)
            {
                push(*kind, format!("{module}.{function}"));
                continue;
            }
            if *followed_by_call
                && let Some((method, kind)) = METHODS.iter().find(|(m, _)| m == function)
            {
                push(*kind, format!(".{method}"));
            }
        }
    }
}

/// Names such as `os.path.join`, each with whether `(` follows it. A call
/// on a call's result (`Path("a").unlink()`) gives `.unlink` with an empty
/// first part.
fn dotted_names(code: &str) -> Vec<(String, bool)> {
    let is_name = |c: char| c.is_alphanumeric() || c == '_';
    let chars: Vec<char> = code.chars().collect();
    let mut names = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_name(c) || c == '.' {
            let start = i;
            while i < chars.len() && (is_name(chars[i]) || chars[i] == '.') {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            let mut after = i;
            while after < chars.len() && chars[after] == ' ' {
                after += 1;
            }
            let call = chars.get(after) == Some(&'(');
            // Numbers such as 3.14 are not names.
            if !name.starts_with(|c: char| c.is_ascii_digit()) && name != "." {
                let name = if name.starts_with('.') {
                    format!("_{name}")
                } else {
                    name
                };
                names.push((name, call));
            }
        } else {
            i += 1;
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(source: &str) -> Vec<(RiskKind, usize, String)> {
        find(source)
            .into_iter()
            .map(|r| (r.kind, r.line, r.name))
            .collect()
    }

    #[test]
    fn deleting_and_running_commands_are_found() {
        let source = "import os, shutil\n\
                      os.remove('not.txt')\n\
                      shutil.rmtree('eski')\n\
                      os.system('cls')\n\
                      import subprocess\n\
                      from pathlib import Path\n\
                      Path('a.txt').unlink()\n";
        assert_eq!(
            names(source),
            [
                (RiskKind::Deletes, 2, "os.remove".into()),
                (RiskKind::Deletes, 3, "shutil.rmtree".into()),
                (RiskKind::RunsCommands, 4, "os.system".into()),
                (RiskKind::RunsCommands, 5, "subprocess".into()),
                (RiskKind::Deletes, 7, ".unlink".into()),
            ]
        );
    }

    #[test]
    fn imported_names_count_at_the_import() {
        assert_eq!(
            names("from os import remove, getcwd\nremove('a')\nfrom shutil import rmtree\n"),
            [
                (RiskKind::Deletes, 1, "os.remove".into()),
                (RiskKind::Deletes, 3, "shutil.rmtree".into()),
            ]
        );
    }

    #[test]
    fn ordinary_code_strings_and_comments_are_left_alone() {
        let source = "liste = [1, 2, 3]\n\
                      liste.remove(2)\n\
                      print('os.remove siler')  # os.system de var\n\
                      \"\"\"\n\
                      shutil.rmtree burada sadece yazı\n\
                      \"\"\"\n\
                      import os\n\
                      print(os.getcwd(), os.path.join('a', 'b'), 3.14)\n\
                      unlink = 5\n";
        assert_eq!(names(source), []);
    }
}
