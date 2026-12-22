//! Python support for Kodevi that does not depend on the UI.
//!
//! For now this is a line-based highlighter. In milestone M1 it gains an
//! error-tolerant syntax tree (tree-sitter), scopes and a symbol table.

pub mod highlight;
pub mod names;
pub mod risky;
