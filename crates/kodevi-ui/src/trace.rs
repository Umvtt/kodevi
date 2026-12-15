//! İz tablosu: a trace table of a program run step by step (F10), the way
//! students fill one in by hand. One row per step: the step number, the
//! line and one column per simple variable. Built only from the step
//! messages the runner already sends; nothing new runs.

use kodevi_runner::Variable;

/// At most this many rows are kept; older ones are dropped first.
pub const MAX_ROWS: usize = 500;
/// Longer values are cut to this many characters, ending in "…".
pub const MAX_VALUE_CHARS: usize = 24;

/// The types that get a column: one value that fits in a cell. Lists,
/// dictionaries and the student's own objects stay in Değişkenler.
const SIMPLE: [&str; 6] = ["int", "float", "bool", "str", "NoneType", "complex"];

/// A column: a variable's name and, inside a function, the function's
/// name, so `n` of the main program and `n` of `topla` are kept apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    /// `None` for the main program.
    pub function: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Cut to [`MAX_VALUE_CHARS`].
    pub value: String,
    /// The value is new: first seen, or different from the step before
    /// where this variable had a value.
    pub new: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The step number shown on the step card.
    pub step: u32,
    /// The line about to run, from 1.
    pub line: usize,
    /// One per column, in [`Trace::columns`] order; `None` where the
    /// variable doesn't exist at this step.
    pub cells: Vec<Option<Cell>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trace {
    pub columns: Vec<Column>,
    /// Oldest first.
    pub rows: Vec<Row>,
    /// How many of the first rows were dropped to stay under [`MAX_ROWS`].
    pub dropped: usize,
    /// The last full value of each column, to see what changed.
    last: Vec<Option<String>>,
}

impl Trace {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Adds the row for one step. `line` is from 0, as in the step view;
    /// `function` is `<module>` for the main program.
    pub fn push(&mut self, step: u32, line: usize, function: &str, variables: &[Variable]) {
        let function =
            (function != "<module>" && !function.is_empty()).then(|| function.to_string());
        let mut cells: Vec<Option<Cell>> = vec![None; self.columns.len()];
        for variable in variables
            .iter()
            .filter(|v| SIMPLE.contains(&v.kind.as_str()))
        {
            let index = match self
                .columns
                .iter()
                .position(|c| c.name == variable.name && c.function == function)
            {
                Some(index) => index,
                None => {
                    self.columns.push(Column {
                        name: variable.name.clone(),
                        function: function.clone(),
                    });
                    self.last.push(None);
                    cells.push(None);
                    self.columns.len() - 1
                }
            };
            let new = self.last[index].as_deref() != Some(variable.value.as_str());
            self.last[index] = Some(variable.value.clone());
            cells[index] = Some(Cell {
                value: cut(&variable.value),
                new,
            });
        }
        self.rows.push(Row {
            step,
            line: line + 1,
            cells,
        });
        if self.rows.len() > MAX_ROWS {
            let extra = self.rows.len() - MAX_ROWS;
            self.rows.drain(..extra);
            self.dropped += extra;
        }
    }

    /// The column's title: the name, and the function's name when it
    /// belongs to one.
    pub fn title(column: &Column) -> String {
        match &column.function {
            Some(function) => format!("{} ({function})", column.name),
            None => column.name.clone(),
        }
    }

    /// The table as tab-separated text, to paste into a spreadsheet or a
    /// document. Headers are the same words the table shows.
    pub fn to_text(&self, step: &str, line: &str) -> String {
        let mut out = String::new();
        let mut header = vec![step.to_string(), line.to_string()];
        header.extend(self.columns.iter().map(Self::title));
        out.push_str(&header.join("\t"));
        out.push('\n');
        for row in &self.rows {
            let mut fields = vec![row.step.to_string(), row.line.to_string()];
            for index in 0..self.columns.len() {
                fields.push(
                    row.cells
                        .get(index)
                        .and_then(|c| c.as_ref())
                        .map(|c| c.value.replace(['\t', '\n'], " "))
                        .unwrap_or_default(),
                );
            }
            out.push_str(&fields.join("\t"));
            out.push('\n');
        }
        out
    }
}

fn cut(value: &str) -> String {
    if value.chars().count() <= MAX_VALUE_CHARS {
        value.to_string()
    } else {
        let mut short: String = value.chars().take(MAX_VALUE_CHARS - 1).collect();
        short.push('…');
        short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var(name: &str, kind: &str, value: &str) -> Variable {
        Variable {
            name: name.into(),
            kind: kind.into(),
            value: value.into(),
            length: None,
        }
    }

    #[test]
    fn one_row_per_step_with_new_values_marked() {
        let mut trace = Trace::default();
        trace.push(1, 0, "<module>", &[]);
        trace.push(2, 1, "<module>", &[var("toplam", "int", "0")]);
        trace.push(
            3,
            2,
            "<module>",
            &[var("toplam", "int", "0"), var("i", "int", "1")],
        );
        trace.push(
            4,
            3,
            "<module>",
            &[var("toplam", "int", "1"), var("i", "int", "1")],
        );
        assert_eq!(trace.columns.len(), 2);
        assert_eq!(trace.rows.len(), 4);
        assert_eq!(
            trace.rows.iter().map(|r| r.line).collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
        let cell = |row: usize, col: usize| trace.rows[row].cells.get(col).cloned().flatten();
        assert_eq!(cell(0, 0), None);
        assert!(cell(1, 0).unwrap().new);
        assert!(!cell(2, 0).unwrap().new, "toplam stayed 0");
        assert!(cell(2, 1).unwrap().new, "i appears");
        assert!(cell(3, 0).unwrap().new, "toplam became 1");
        assert!(!cell(3, 1).unwrap().new);
    }

    #[test]
    fn only_simple_variables_get_a_column() {
        let mut trace = Trace::default();
        trace.push(
            1,
            0,
            "<module>",
            &[
                var("ad", "str", "'Ece'"),
                var("liste", "list", "[1, 2]"),
                var("hazir", "bool", "True"),
                var("kutu", "Kutu", "<Kutu>"),
                var("f", "function", "<function f>"),
            ],
        );
        let names: Vec<_> = trace.columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["ad", "hazir"]);
    }

    #[test]
    fn function_variables_are_their_own_columns() {
        let mut trace = Trace::default();
        trace.push(1, 0, "<module>", &[var("n", "int", "5")]);
        trace.push(2, 4, "kare", &[var("n", "int", "3")]);
        assert_eq!(trace.columns.len(), 2);
        assert_eq!(Trace::title(&trace.columns[0]), "n");
        assert_eq!(Trace::title(&trace.columns[1]), "n (kare)");
        assert!(trace.rows[1].cells[1].as_ref().unwrap().new);
        assert_eq!(trace.rows[1].cells[0], None);
    }

    #[test]
    fn long_values_are_cut() {
        let mut trace = Trace::default();
        let long = format!("'{}'", "ğ".repeat(100));
        trace.push(1, 0, "<module>", &[var("s", "str", &long)]);
        let value = &trace.rows[0].cells[0].as_ref().unwrap().value;
        assert_eq!(value.chars().count(), MAX_VALUE_CHARS);
        assert!(value.ends_with('…'));
        // A change after the cut part still counts as new.
        let longer = format!("{long}x");
        trace.push(2, 0, "<module>", &[var("s", "str", &longer)]);
        assert!(trace.rows[1].cells[0].as_ref().unwrap().new);
    }

    #[test]
    fn rows_are_capped_keeping_the_newest() {
        let mut trace = Trace::default();
        for step in 1..=(MAX_ROWS as u32 + 120) {
            trace.push(step, 0, "<module>", &[var("i", "int", &step.to_string())]);
        }
        assert_eq!(trace.rows.len(), MAX_ROWS);
        assert_eq!(trace.dropped, 120);
        assert_eq!(trace.rows[0].step, 121);
        assert_eq!(trace.rows.last().unwrap().step, MAX_ROWS as u32 + 120);
    }

    #[test]
    fn copied_text_has_a_header_and_tabs() {
        let mut trace = Trace::default();
        trace.push(1, 0, "<module>", &[var("a", "int", "1")]);
        trace.push(
            2,
            1,
            "<module>",
            &[var("a", "int", "1"), var("b", "str", "'x\ty'")],
        );
        assert_eq!(
            trace.to_text("Adım", "Satır"),
            "Adım\tSatır\ta\tb\n1\t1\t1\t\n2\t2\t1\t'x y'\n"
        );
    }
}
