//! Akış diyagramı for Kodevi, without any UI.
//!
//! - [`parse`] reads Python's statement structure, forgiving half-typed code.
//! - [`chart`] turns it into flowcharts: the main program and each function.
//! - [`layout`] places the symbols and lines.
//! - [`edit`] changes the code from the flowchart (add, change, delete).
//! - [`pages`] cuts a tall diagram into pages joined by Bağlantı circles.
//! - [`check`] notes a step never reached or a loop that never ends.
//!
//! The Python text is always the truth: the flowchart is drawn from it, and
//! a change made in the flowchart is a change to the text.

pub mod chart;
pub mod check;
pub mod edit;
pub mod label;
pub mod layout;
pub mod pages;
pub mod parse;

#[cfg(test)]
mod golden;
#[cfg(test)]
mod tests;
