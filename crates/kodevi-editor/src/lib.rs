//! Kodevi's text engine, with no user interface.
//!
//! [`Editor`] holds one file's text in a rope, its cursors and selections,
//! and its undo history, and offers every editing command the window needs:
//! Python-aware typing, line commands, search and replace, clipboard. The
//! window only draws what it is told and turns keys into these commands.
//!
//! [`encoding`] and [`file`] read and write files the way school computers
//! need: UTF-8 with or without BOM, UTF-16, Windows-1254 (Turkish ANSI),
//! original line endings kept, and saves that a power cut cannot destroy.
//!
//! Positions are `char` indices into the text. Inside the editor every line
//! ends with `\n`; files are converted on load and save.

mod change;
mod editor;
pub mod encoding;
pub mod file;
mod history;
mod lines;
pub mod search;
mod selection;
pub mod text;
mod typing;

pub use change::{Change, ChangeSet};
pub use editor::{Config, Dirty, Editor, Indent, Motion, Position};
pub use ropey::Rope;
pub use selection::{Selection, Selections};
