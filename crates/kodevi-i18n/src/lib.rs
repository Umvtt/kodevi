//! Turkish language support for Kodevi.
//!
//! - [`catalog`] and the [`t!`] macro: every user-visible text, by key.
//! - [`case`]: Turkish upper and lower case (`i` ↔ `İ`, `ı` ↔ `I`).
//! - [`collate`]: Turkish alphabetical order.
//! - [`format`]: numbers (`1.234,56`), dates (`09.12.2026`), sizes (`1,2 MB`).
//!
//! This crate has no UI code and builds and tests on every system.

pub mod case;
pub mod catalog;
pub mod collate;
pub mod format;

pub use case::{fold_case, fold_loose, tr_capitalize, tr_lower, tr_upper};
