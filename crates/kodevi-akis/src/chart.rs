//! From statements to flowcharts: one diagram for the main program and one
//! for every function, each a tree of steps, decisions and loops.
//!
//! The tree keeps the code's structure (a branch is a branch, a loop is a
//! loop), so the layout can draw it tidily and every arrow knows where in
//! the code a new step would go ([`Slot`]).

use std::collections::HashSet;

use kodevi_i18n::t;

use crate::label::{
    self, InputShape, NumberKind, annotation_free, assignment, call_args, called_function,
    for_parts, input_shape, mentions_input, one_line, range_args, turkish_expr,
};
use crate::parse::{Comment, Kind, Problem, Program, Stmt, parse, width};

/// The flowchart symbols Turkish schools teach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Rounded oval: Başla, Bitir.
    Terminal,
    /// Rectangle: İşlem.
    Process,
    /// Parallelogram: Girdi and Çıktı.
    Io,
    /// Diamond: Karar.
    Decision,
    /// Hexagon: Döngü (`for`).
    Loop,
    /// Rectangle with double side bars: Alt program.
    Subprogram,
    /// A small rounded box for `break` and `continue`; its line jumps.
    Jump,
}

/// What a symbol stands for in the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Start,
    End,
    Return,
    Raise,
    Input,
    Output,
    Process,
    Call,
    If,
    Elif,
    While,
    For,
    Break,
    Continue,
    Try,
    Except,
    With,
    Case,
}

/// One symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub shape: Shape,
    pub role: Role,
    /// The code, on one line.
    pub python: String,
    /// The same step in textbook words.
    pub turkish: String,
    /// A second, quieter line: the question an `input` asks.
    pub note: Option<String>,
    /// The statement behind the symbol, `None` for Başla and Bitir.
    pub target: Option<Target>,
    /// For an Alt program: the function's name, to open its diagram.
    pub calls: Option<String>,
    /// Açıklama: the `#` comment at the end of the step's line or on the
    /// lines just above it, drawn as a note beside the symbol.
    pub comment: Option<String>,
}

/// Where a symbol's statement is in the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub kind: Kind,
    /// The header's or statement's physical lines.
    pub first: usize,
    pub last: usize,
    /// The last line of everything that goes away with it: its body and,
    /// for an `if`, its `elif` and `else` parts.
    pub end: usize,
    pub indent: String,
    /// Shares a line with other code (`a = 1; b = 2`, `if x: y`): it can
    /// only be changed in the code view.
    pub inline: bool,
    /// The only statement in its block: deleting it leaves `pass`.
    pub alone: bool,
}

/// A place on an arrow where a new step can be added, and where its code
/// goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// The new code goes before this physical line (it may be the line after
    /// the last).
    pub line: usize,
    /// The new statement's indentation.
    pub indent: String,
    /// The line is a lone `pass` that the new statement replaces.
    pub replace: bool,
    /// An `else:` with this indentation must be written first.
    pub open_else: Option<String>,
}

/// The labels on a decision's two exits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exits {
    /// Evet / Hayır.
    YesNo,
    /// A `for` loop: the body has no label, the exit says Bitti.
    Done,
}

/// The structure of a diagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flow {
    Node(usize),
    /// Steps one under the other. `slots` has one more entry than `items`:
    /// before the first, between each two, after the last.
    Seq {
        items: Vec<Flow>,
        slots: Vec<Option<usize>>,
        /// A block of code: arrows (with room for a slot) before, between
        /// and after its items. Other sequences only glue parts together.
        block: bool,
    },
    If {
        cond: usize,
        yes: Box<Flow>,
        no: Box<Flow>,
    },
    Loop {
        head: usize,
        body: Box<Flow>,
        /// `while True:` never leaves through its head.
        exits: bool,
        labels: Exits,
    },
}

/// One flowchart: the main program or one function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagram {
    /// "Ana program", or the function's signature.
    pub title: String,
    /// The function's name, `None` for the main program.
    pub function: Option<String>,
    pub nodes: Vec<Node>,
    pub slots: Vec<Slot>,
    pub flow: Flow,
}

/// All diagrams of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chart {
    pub diagrams: Vec<Diagram>,
    pub problems: Vec<Problem>,
    /// One level of indentation as the file writes it.
    pub indent_unit: String,
}

impl Chart {
    /// The diagram and symbol for a physical line: the innermost statement
    /// that covers it.
    pub fn node_at_line(&self, line: usize) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize, usize)> = None;
        for (d, diagram) in self.diagrams.iter().enumerate() {
            for (n, node) in diagram.nodes.iter().enumerate() {
                let Some(target) = &node.target else { continue };
                let span_end = match target.kind {
                    // A header covers its own lines; its body has symbols.
                    k if k.is_compound() => target.last,
                    _ => target.end,
                };
                if (target.first..=span_end).contains(&line)
                    && best.is_none_or(|(_, _, first)| target.first >= first)
                {
                    best = Some((d, n, target.first));
                }
            }
        }
        if let Some((d, n, _)) = best {
            return Some((d, n));
        }
        // A line in a body without its own symbol (a comment, `pass`): the
        // closest header above it.
        let mut above: Option<(usize, usize, usize)> = None;
        for (d, diagram) in self.diagrams.iter().enumerate() {
            for (n, node) in diagram.nodes.iter().enumerate() {
                let Some(target) = &node.target else { continue };
                if target.first <= line
                    && line <= target.end
                    && above.is_none_or(|(_, _, first)| target.first >= first)
                {
                    above = Some((d, n, target.first));
                }
            }
        }
        above.map(|(d, n, _)| (d, n))
    }
}

/// The longest comment kept for a note.
const NOTE_CHARS: usize = 200;

/// The comment lines at the very top of the file, before any code or empty
/// line.
fn header_end(comments: &[Option<Comment>]) -> usize {
    comments
        .iter()
        .take_while(|c| c.as_ref().is_some_and(|c| c.full_line && c.indent == 0))
        .count()
}

/// A comment worth showing as a note: words, not a line of code turned
/// off with `#`, a `#!` line, a `coding:` line or a row of dashes.
pub fn is_note(text: &str) -> bool {
    if !text.chars().any(char::is_alphabetic)
        || text.starts_with('!')
        || text.contains("coding:")
        || text.contains("coding=")
        || text.starts_with("type:")
        || text.starts_with("noqa")
    {
        return false;
    }
    !looks_like_code(text)
}

/// `print(x)`, `x = 1`, `toplam += i`, `if a > b:`, `import math`.
fn looks_like_code(text: &str) -> bool {
    let text = text.trim();
    let first = text
        .split(|c: char| !label::is_name_char(c))
        .next()
        .unwrap_or("");
    if first.is_empty() {
        return false;
    }
    let rest = text[first.len()..].trim_start();
    match first {
        "if" | "elif" | "else" | "for" | "while" | "def" | "class" | "try" | "except"
        | "finally" | "with" | "match" | "case" => return text.ends_with(':'),
        "import" => {
            return !rest.is_empty()
                && rest
                    .split(',')
                    .all(|m| m.trim().chars().all(|c| label::is_name_char(c) || c == '.'));
        }
        "from" => return rest.contains(" import "),
        "break" | "continue" | "pass" => return rest.is_empty(),
        _ => {}
    }
    let call = rest.starts_with('(') && text.ends_with(')');
    let assign = ["=", "+=", "-=", "*=", "/=", "//=", "%="]
        .iter()
        .any(|op| rest.starts_with(op) && !rest.starts_with("=="));
    let member = (rest.starts_with('.') || rest.starts_with('['))
        && rest[1..].starts_with(|c: char| label::is_name_char(c) || c == '\'' || c == '"');
    call || assign || member
}

/// Reads `source` and draws its flowcharts.
pub fn chart(source: &str) -> Chart {
    let program = parse(source);
    build(&program)
}

pub fn build(program: &Program) -> Chart {
    let indent_unit = find_indent_unit(&program.body).unwrap_or_else(|| "    ".to_string());
    let mut functions = HashSet::new();
    collect_functions(&program.body, &mut functions);
    let mut builder = Builder {
        functions: &functions,
        comments: &program.comments,
        header_end: header_end(&program.comments),
        used: HashSet::new(),
        indent_unit: indent_unit.clone(),
        program_end: program.lines,
        pending: Vec::new(),
        nodes: Vec::new(),
        slots: Vec::new(),
    };
    let main = builder.diagram(
        t!("diyagram.ana-program").to_string(),
        None,
        None,
        &program.body,
        "",
        None,
    );
    let mut diagrams = vec![main];
    // Functions found while drawing (also inside classes and functions).
    let mut i = 0;
    while i < builder.pending.len() {
        let (stmt, owner) = builder.pending[i].clone();
        let name = def_name(&stmt.text).unwrap_or_default().to_string();
        let signature = def_signature(&stmt.text);
        let title = match &owner {
            Some(class) => format!("{class}.{signature}"),
            None => signature.clone(),
        };
        let body_indent = stmt
            .body
            .first()
            .map(|s| s.indent_text.clone())
            .unwrap_or_else(|| format!("{}{}", stmt.indent_text, indent_unit));
        let diagram = builder.diagram(
            title,
            Some(name),
            Some(&stmt),
            &stmt.body,
            &body_indent,
            Some(stmt.end + 1),
        );
        diagrams.push(diagram);
        i += 1;
    }
    Chart {
        diagrams,
        problems: program.problems.clone(),
        indent_unit,
    }
}

struct Builder<'a> {
    functions: &'a HashSet<String>,
    comments: &'a [Option<Comment>],
    /// The comment lines at the top of the file: they describe the whole
    /// program and go beside Başla.
    header_end: usize,
    /// Comment lines already shown beside a symbol.
    used: HashSet<usize>,
    indent_unit: String,
    program_end: usize,
    /// `def` statements still to draw, with their class.
    pending: Vec<(Stmt, Option<String>)>,
    nodes: Vec<Node>,
    slots: Vec<Slot>,
}

impl Builder<'_> {
    fn diagram(
        &mut self,
        title: String,
        function: Option<String>,
        def: Option<&Stmt>,
        body: &[Stmt],
        indent: &str,
        end_line: Option<usize>,
    ) -> Diagram {
        self.nodes.clear();
        self.slots.clear();
        let start_comment = match def {
            Some(d) => self.comment_above(d.first, d.indent),
            None => self.comment_lines(0..self.header_end),
        };
        let start = self.push(Node {
            shape: Shape::Terminal,
            role: Role::Start,
            python: def.map_or_else(|| t!("diyagram.basla").to_string(), |d| one_line(&d.text)),
            turkish: match def {
                Some(d) => t!("diyagram.basla-fonksiyon", imza = def_signature(&d.text)),
                None => t!("diyagram.basla").to_string(),
            },
            note: None,
            target: None,
            calls: None,
            comment: start_comment,
        });
        let end_slot = end_line.unwrap_or(self.program_end);
        let body_flow = self.body(body, indent, end_slot, def.map(|d| d.indent_text.as_str()));
        let mut items = vec![Flow::Node(start), body_flow];
        if falls_through(&items[1], &self.nodes) {
            let end = self.push(Node {
                shape: Shape::Terminal,
                role: Role::End,
                python: t!("diyagram.bitir").to_string(),
                turkish: t!("diyagram.bitir").to_string(),
                note: None,
                target: None,
                calls: None,
                comment: None,
            });
            items.push(Flow::Node(end));
        }
        let slots = vec![None; items.len() + 1];
        Diagram {
            title,
            function,
            nodes: std::mem::take(&mut self.nodes),
            slots: std::mem::take(&mut self.slots),
            flow: Flow::Seq {
                items,
                slots,
                block: false,
            },
        }
    }

    fn push(&mut self, mut node: Node) -> usize {
        if let Some(target) = node.target.as_ref().filter(|_| node.comment.is_none()) {
            node.comment = self
                .comment_after(target.first, target.last)
                .or_else(|| self.comment_above(target.first, width(&target.indent)));
        }
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    /// A comment written after the code on the statement's own lines.
    fn comment_after(&mut self, first: usize, last: usize) -> Option<String> {
        let lines = (first..=last)
            .filter(|&l| {
                self.comments
                    .get(l)
                    .is_some_and(|c| c.as_ref().is_some_and(|c| !c.full_line))
            })
            .collect();
        self.comment_text(lines)
    }

    /// The comment lines right above `line` (no empty line between) with
    /// the statement's own indentation.
    fn comment_above(&mut self, line: usize, indent: usize) -> Option<String> {
        let mut top = line;
        while top > self.header_end
            && self.comments.get(top - 1).is_some_and(|c| {
                c.as_ref()
                    .is_some_and(|c| c.full_line && c.indent == indent)
            })
        {
            top -= 1;
        }
        self.comment_lines(top..line)
    }

    fn comment_lines(&mut self, lines: std::ops::Range<usize>) -> Option<String> {
        self.comment_text(lines.collect())
    }

    /// The notes of `lines`, each line shown beside one symbol only.
    fn comment_text(&mut self, lines: Vec<usize>) -> Option<String> {
        let comments = self.comments;
        let lines: Vec<usize> = lines
            .into_iter()
            .filter(|l| !self.used.contains(l))
            .collect();
        let words: Vec<&str> = lines
            .iter()
            .filter_map(|&l| comments.get(l)?.as_ref())
            .map(|c| c.text.as_str())
            .filter(|text| is_note(text))
            .collect();
        self.used.extend(lines);
        let text = words.join(" ");
        if text.is_empty() {
            return None;
        }
        // The note shows three short lines at most; more is cut anyway.
        Some(text.chars().take(NOTE_CHARS).collect())
    }

    fn slot(&mut self, slot: Slot) -> Option<usize> {
        self.slots.push(slot);
        Some(self.slots.len() - 1)
    }

    /// A block of statements as a [`Flow::Seq`] with its slots.
    ///
    /// `indent` is the block's indentation (for an empty block, the one a
    /// new statement gets) and `after` the line after the block, where an
    /// empty block's new code goes.
    fn body(
        &mut self,
        stmts: &[Stmt],
        indent: &str,
        after: usize,
        owner_indent: Option<&str>,
    ) -> Flow {
        let _ = owner_indent;
        let editable = !stmts.iter().any(|s| s.inline);
        // Items with the first line of their first statement and the end of
        // their last.
        let mut items: Vec<(Flow, usize, usize, String)> = Vec::new();
        let mut i = 0;
        while i < stmts.len() {
            let stmt = &stmts[i];
            let group = group_len(stmts, i);
            let group_stmts = &stmts[i..i + group];
            let alone = group == stmts.len();
            i += group;
            let first = stmt.first;
            let end = group_stmts.last().map_or(stmt.end, |s| s.end);
            let flow = match stmt.kind {
                Kind::Def => {
                    self.pending.push((stmt.clone(), None));
                    continue;
                }
                Kind::Class => {
                    let class = class_name(&stmt.text).to_string();
                    for inner in &stmt.body {
                        if inner.kind == Kind::Def {
                            self.pending.push((inner.clone(), Some(class.clone())));
                        }
                    }
                    continue;
                }
                Kind::Simple if skipped(stmt, items.is_empty() && i == group) => continue,
                Kind::If => self.if_chain(group_stmts, alone),
                Kind::Match => self.match_chain(stmt, alone),
                Kind::While | Kind::For => self.loop_(group_stmts, alone),
                Kind::Try => self.try_(group_stmts, alone),
                Kind::With => {
                    let head = self.push(Node {
                        shape: Shape::Process,
                        role: Role::With,
                        python: one_line(&stmt.text),
                        turkish: one_line(&stmt.text),
                        note: None,
                        target: Some(target(stmt, stmt.end, alone)),
                        calls: None,
                        comment: None,
                    });
                    let body = self.child_body(stmt);
                    Flow::Seq {
                        items: vec![Flow::Node(head), body],
                        slots: vec![None; 3],
                        block: false,
                    }
                }
                // A part without its head (`else:` alone) or something new:
                // its header as a step, then its body.
                Kind::Elif | Kind::Else | Kind::Except | Kind::Finally | Kind::Case => {
                    let head = self.push(Node {
                        shape: Shape::Process,
                        role: Role::Process,
                        python: one_line(&stmt.text),
                        turkish: one_line(&stmt.text),
                        note: None,
                        target: Some(target(stmt, stmt.end, alone)),
                        calls: None,
                        comment: None,
                    });
                    let body = self.child_body(stmt);
                    Flow::Seq {
                        items: vec![Flow::Node(head), body],
                        slots: vec![None; 3],
                        block: false,
                    }
                }
                Kind::Simple => {
                    let node = self.simple(stmt, alone);
                    Flow::Node(node)
                }
            };
            items.push((flow, first, end, stmt.indent_text.clone()));
        }

        let mut slots = Vec::with_capacity(items.len() + 1);
        if !editable {
            slots.resize(items.len() + 1, None);
        } else if items.is_empty() {
            let slot = match stmts {
                [only] if is_pass(only) => Slot {
                    line: only.first,
                    indent: only.indent_text.clone(),
                    replace: true,
                    open_else: None,
                },
                [] => Slot {
                    line: after,
                    indent: indent.to_string(),
                    replace: false,
                    open_else: None,
                },
                [first, ..] => Slot {
                    line: stmts.last().map_or(after, |s| s.end + 1),
                    indent: first.indent_text.clone(),
                    replace: false,
                    open_else: None,
                },
            };
            slots.push(self.slot(slot));
        } else {
            let first = Slot {
                line: items[0].1,
                indent: items[0].3.clone(),
                replace: false,
                open_else: None,
            };
            slots.push(self.slot(first));
            for item in &items {
                let slot = Slot {
                    line: item.2 + 1,
                    indent: item.3.clone(),
                    replace: false,
                    open_else: None,
                };
                slots.push(self.slot(slot));
            }
        }
        Flow::Seq {
            items: items.into_iter().map(|i| i.0).collect(),
            slots,
            block: true,
        }
    }

    /// The body of a compound statement.
    fn child_body(&mut self, stmt: &Stmt) -> Flow {
        let indent = stmt
            .body
            .first()
            .filter(|s| !s.inline)
            .map(|s| s.indent_text.clone())
            .unwrap_or_else(|| format!("{}{}", stmt.indent_text, self.indent_unit));
        self.body(&stmt.body, &indent, stmt.end + 1, Some(&stmt.indent_text))
    }

    fn if_chain(&mut self, clauses: &[Stmt], alone: bool) -> Flow {
        let head = &clauses[0];
        let chain_end = clauses.last().map_or(head.end, |s| s.end);
        let condition = head
            .text
            .strip_prefix(if head.kind == Kind::Elif {
                "elif"
            } else {
                "if"
            })
            .unwrap_or(&head.text)
            .trim();
        let end = if head.kind == Kind::If {
            chain_end
        } else {
            head.end
        };
        let cond = self.push(Node {
            shape: Shape::Decision,
            role: if head.kind == Kind::Elif {
                Role::Elif
            } else {
                Role::If
            },
            python: one_line(&head.text),
            turkish: format!("{} ?", turkish_expr(&one_line(condition))),
            note: None,
            target: Some(target(head, end, alone && head.kind == Kind::If)),
            calls: None,
            comment: None,
        });
        let yes = self.child_body(head);
        let no = match clauses.get(1) {
            Some(next) if next.kind == Kind::Else => self.else_body(next),
            Some(_) => {
                let rest = self.if_chain(&clauses[1..], false);
                Flow::Seq {
                    items: vec![rest],
                    slots: vec![None, None],
                    block: false,
                }
            }
            None => {
                let slot = (!head.inline_body).then(|| Slot {
                    line: chain_end + 1,
                    indent: format!("{}{}", head.indent_text, self.indent_unit),
                    replace: false,
                    open_else: Some(head.indent_text.clone()),
                });
                let slot = slot.and_then(|s| self.slot(s));
                Flow::Seq {
                    items: Vec::new(),
                    slots: vec![slot],
                    block: true,
                }
            }
        };
        Flow::If {
            cond,
            yes: Box::new(yes),
            no: Box::new(no),
        }
    }

    /// An `else:` part. `else` has no symbol of its own, so a comment on
    /// its line or right above it goes on the first symbol of its branch,
    /// before that symbol's own comment.
    fn else_body(&mut self, clause: &Stmt) -> Flow {
        let comment = self
            .comment_after(clause.first, clause.last)
            .or_else(|| self.comment_above(clause.first, clause.indent));
        let first = self.nodes.len();
        let flow = self.child_body(clause);
        if let (Some(text), Some(node)) = (comment, self.nodes.get_mut(first)) {
            let joined = match node.comment.take() {
                Some(own) => format!("{text}; {own}"),
                None => text,
            };
            node.comment = Some(joined.chars().take(NOTE_CHARS).collect());
        }
        flow
    }

    /// `match` as a chain of decisions, one per `case`.
    fn match_chain(&mut self, stmt: &Stmt, alone: bool) -> Flow {
        let subject = one_line(stmt.text.strip_prefix("match").unwrap_or(&stmt.text).trim());
        let cases: Vec<&Stmt> = stmt.body.iter().filter(|s| s.kind == Kind::Case).collect();
        let mut flow: Option<Flow> = None;
        for (index, case) in cases.iter().enumerate().rev() {
            let pattern = one_line(case.text.strip_prefix("case").unwrap_or(&case.text).trim());
            let body = self.child_body(case);
            if pattern == "_" {
                flow = Some(body);
                continue;
            }
            let cond = self.push(Node {
                shape: Shape::Decision,
                role: Role::Case,
                python: format!("{} / {}", one_line(&stmt.text), one_line(&case.text)),
                turkish: t!("diyagram.eslesir", konu = &subject, desen = &pattern),
                note: None,
                target: Some(target(
                    if index == 0 { stmt } else { case },
                    if index == 0 { stmt.end } else { case.end },
                    alone && index == 0,
                )),
                calls: None,
                comment: None,
            });
            let no = flow.take().unwrap_or(Flow::Seq {
                items: Vec::new(),
                slots: vec![None],
                block: false,
            });
            flow = Some(Flow::If {
                cond,
                yes: Box::new(body),
                no: Box::new(no),
            });
        }
        flow.unwrap_or(Flow::Seq {
            items: Vec::new(),
            slots: vec![None],
            block: false,
        })
    }

    fn loop_(&mut self, clauses: &[Stmt], alone: bool) -> Flow {
        let head = &clauses[0];
        let end = clauses.last().map_or(head.end, |s| s.end);
        let text = one_line(&head.text);
        let (shape, role, turkish, exits, labels) = if head.kind == Kind::For {
            (Shape::Loop, Role::For, for_label(&text), true, Exits::Done)
        } else {
            let cond = text
                .strip_prefix("while")
                .map_or(text.as_str(), str::trim)
                .to_string();
            let forever = matches!(cond.as_str(), "True" | "1");
            let turkish = if forever {
                t!("diyagram.hep").to_string()
            } else {
                format!("{} ?", turkish_expr(&cond))
            };
            (
                Shape::Decision,
                Role::While,
                turkish,
                !forever,
                Exits::YesNo,
            )
        };
        let node = self.push(Node {
            shape,
            role,
            python: text,
            turkish,
            note: None,
            target: Some(target(head, end, alone)),
            calls: None,
            comment: None,
        });
        let body = self.child_body(head);
        let flow = Flow::Loop {
            head: node,
            body: Box::new(body),
            exits,
            labels,
        };
        // A loop's `else:` runs when the loop ends without `break`; drawn
        // after the loop.
        match clauses.get(1) {
            Some(other) if other.kind == Kind::Else => {
                let rest = self.child_body(other);
                Flow::Seq {
                    items: vec![flow, rest],
                    slots: vec![None; 3],
                    block: false,
                }
            }
            _ => flow,
        }
    }

    /// `try` as its body, then one decision per `except`: "ValueError hatası
    /// oldu mu?".
    fn try_(&mut self, clauses: &[Stmt], alone: bool) -> Flow {
        let head = &clauses[0];
        let end = clauses.last().map_or(head.end, |s| s.end);
        let node = self.push(Node {
            shape: Shape::Process,
            role: Role::Try,
            python: "try".to_string(),
            turkish: t!("diyagram.dene").to_string(),
            note: None,
            target: Some(target(head, end, alone)),
            calls: None,
            comment: None,
        });
        let body = self.child_body(head);
        let handlers: Vec<&Stmt> = clauses.iter().filter(|s| s.kind == Kind::Except).collect();
        let otherwise = clauses.iter().find(|s| s.kind == Kind::Else);
        let finally = clauses.iter().find(|s| s.kind == Kind::Finally);

        let mut chain: Flow = match otherwise {
            Some(o) => self.child_body(o),
            None => Flow::Seq {
                items: Vec::new(),
                slots: vec![None],
                block: false,
            },
        };
        for handler in handlers.iter().rev() {
            let kinds = one_line(handler.text.strip_prefix("except").unwrap_or("").trim());
            let kinds = kinds.split(" as ").next().unwrap_or("").trim().to_string();
            let kinds = kinds.trim_start_matches('*').trim();
            let kinds = kinds
                .strip_prefix('(')
                .and_then(|k| k.strip_suffix(')'))
                .unwrap_or(kinds);
            let turkish = if kinds.is_empty() {
                t!("diyagram.hata-oldu-mu").to_string()
            } else {
                t!("diyagram.hata-mi", tur = kinds)
            };
            let cond = self.push(Node {
                shape: Shape::Decision,
                role: Role::Except,
                python: one_line(&handler.text),
                turkish,
                note: None,
                target: Some(target(handler, handler.end, false)),
                calls: None,
                comment: None,
            });
            let yes = self.child_body(handler);
            chain = Flow::If {
                cond,
                yes: Box::new(yes),
                no: Box::new(chain),
            };
        }
        let mut items = vec![Flow::Node(node), body, chain];
        if let Some(f) = finally {
            items.push(self.child_body(f));
        }
        let slots = vec![None; items.len() + 1];
        Flow::Seq {
            items,
            slots,
            block: false,
        }
    }

    fn simple(&mut self, stmt: &Stmt, alone: bool) -> usize {
        let text = one_line(&stmt.text);
        let first_word = text
            .split(|c: char| !label::is_name_char(c))
            .next()
            .unwrap_or("");
        let mut node = Node {
            shape: Shape::Process,
            role: Role::Process,
            python: text.clone(),
            turkish: text.clone(),
            note: None,
            target: Some(target(stmt, stmt.end, alone)),
            calls: None,
            comment: None,
        };
        match first_word {
            "return" => {
                let value = text["return".len()..].trim();
                node.shape = Shape::Terminal;
                node.role = Role::Return;
                node.turkish = if value.is_empty() {
                    t!("diyagram.bitir").to_string()
                } else {
                    t!("diyagram.dondur", ne = turkish_expr(value))
                };
            }
            "break" if text == "break" => {
                node.shape = Shape::Jump;
                node.role = Role::Break;
                node.turkish = t!("diyagram.dongu-cik").to_string();
            }
            "continue" if text == "continue" => {
                node.shape = Shape::Jump;
                node.role = Role::Continue;
                node.turkish = t!("diyagram.dongu-basa").to_string();
            }
            "raise" => {
                node.shape = Shape::Terminal;
                node.role = Role::Raise;
                let what = text["raise".len()..].trim();
                node.turkish = t!("diyagram.hata-ver", ne = what);
            }
            _ if is_exit(&text) => {
                node.shape = Shape::Terminal;
                node.role = Role::Return;
                node.turkish = t!("diyagram.program-bitir").to_string();
            }
            "print" if call_args(&text, "print").is_some() => {
                let args = call_args(&text, "print").unwrap_or("");
                node.shape = Shape::Io;
                node.role = Role::Output;
                node.turkish = if args.trim().is_empty() {
                    t!("diyagram.bos-satir").to_string()
                } else {
                    t!("diyagram.yaz", ne = turkish_expr(args.trim()))
                };
            }
            _ => {
                if let Some(shape) = input_shape(&text) {
                    node.shape = Shape::Io;
                    node.role = Role::Input;
                    node.turkish = input_label(&shape);
                    node.note = shape.question;
                } else if mentions_input(&text) {
                    node.shape = Shape::Io;
                    node.role = Role::Input;
                    node.turkish = assigned_label(&text);
                } else if let Some(name) =
                    called_function(&text).filter(|n| self.functions.contains(*n))
                {
                    node.shape = Shape::Subprogram;
                    node.role = Role::Call;
                    node.calls = Some(name.to_string());
                    node.turkish = assigned_label(&text);
                } else {
                    node.turkish = assigned_label(&text);
                }
            }
        }
        self.push(node)
    }
}

/// `x = e` → `x ← e`, `x += e` → `x ← x + e`, in textbook notation.
pub fn assigned_label(text: &str) -> String {
    match assignment(text) {
        Some((at, op)) => {
            let target = annotation_free(text[..at - op.len()].trim());
            let value = turkish_expr(text[at + 1..].trim());
            if op.is_empty() {
                format!("{target} ← {value}")
            } else {
                format!("{target} ← {target} {} {value}", turkish_expr(op))
            }
        }
        None => turkish_expr(text),
    }
}

fn input_label(shape: &InputShape) -> String {
    let what = if shape.targets.is_empty() {
        t!("diyagram.enter-bekle").to_string()
    } else {
        t!("diyagram.oku", ne = &shape.targets)
    };
    match shape.number {
        Some(NumberKind::Int) => format!("{what} ({})", t!("diyagram.tam-sayi")),
        Some(NumberKind::Float) => format!("{what} ({})", t!("diyagram.ondalik")),
        None => what,
    }
}

/// `for i in range(1, n + 1)` → `i = 1 … n`; `for x in liste` → `liste
/// içindeki her x`.
pub fn for_label(header: &str) -> String {
    let Some((var, iterable)) = for_parts(header) else {
        return header.to_string();
    };
    if let Some(args) = range_args(iterable) {
        let label = match args.as_slice() {
            [end] => t!(
                "diyagram.aralik",
                ad = var,
                bas = "0",
                son = label::minus_one(end)
            ),
            [start, end] => t!(
                "diyagram.aralik",
                ad = var,
                bas = *start,
                son = label::minus_one(end)
            ),
            [start, end, step] => t!(
                "diyagram.aralik-adim",
                ad = var,
                bas = *start,
                adim = *step,
                son = *end
            ),
            _ => return header.to_string(),
        };
        return label;
    }
    t!("diyagram.her", liste = turkish_expr(iterable), ad = var)
}

fn target(stmt: &Stmt, end: usize, alone: bool) -> Target {
    Target {
        kind: stmt.kind,
        first: stmt.first,
        last: stmt.last,
        end,
        indent: stmt.indent_text.clone(),
        inline: stmt.inline || stmt.inline_body,
        alone,
    }
}

/// How many statements from `i` belong together: an `if` with its `elif`s
/// and `else`, a loop with its `else`, a `try` with its handlers.
fn group_len(stmts: &[Stmt], i: usize) -> usize {
    let head = &stmts[i];
    let indent = head.indent;
    let follows = |k: Kind| -> bool {
        match head.kind {
            Kind::If => matches!(k, Kind::Elif | Kind::Else),
            Kind::While | Kind::For => k == Kind::Else,
            Kind::Try => matches!(k, Kind::Except | Kind::Else | Kind::Finally),
            _ => false,
        }
    };
    let mut n = 1;
    let mut seen_else = false;
    while let Some(next) = stmts.get(i + n) {
        if next.indent != indent || !follows(next.kind) || seen_else && next.kind != Kind::Finally {
            break;
        }
        if next.kind == Kind::Else {
            seen_else = true;
        }
        n += 1;
        if next.kind == Kind::Finally {
            break;
        }
    }
    n
}

/// Statements without a symbol: `pass`, `...`, decorators, a docstring
/// first in a block, `global` lines.
fn skipped(stmt: &Stmt, first_in_block: bool) -> bool {
    let text = stmt.text.trim();
    if is_pass(stmt) || text.starts_with('@') {
        return true;
    }
    let word = text
        .split(|c: char| !label::is_name_char(c))
        .next()
        .unwrap_or("");
    if matches!(word, "global" | "nonlocal") {
        return true;
    }
    // A string alone is a docstring or a comment written as a string.
    first_in_block && {
        let parts = label::segments(text);
        matches!(parts.as_slice(), [(true, _)])
    }
}

fn is_pass(stmt: &Stmt) -> bool {
    stmt.kind == Kind::Simple && matches!(stmt.text.trim(), "pass" | "...")
}

fn is_exit(text: &str) -> bool {
    ["exit", "quit", "sys.exit"]
        .iter()
        .any(|name| call_args(text, name).is_some())
}

fn falls_through(flow: &Flow, nodes: &[Node]) -> bool {
    match flow {
        Flow::Node(n) => !matches!(
            nodes[*n].role,
            Role::Return | Role::Raise | Role::Break | Role::Continue
        ),
        Flow::Seq { items, .. } => items.iter().all(|f| falls_through(f, nodes)),
        Flow::If { yes, no, .. } => falls_through(yes, nodes) || falls_through(no, nodes),
        Flow::Loop { body, exits, .. } => *exits || contains_break(body, nodes),
    }
}

/// Whether a loop body has a `break` that leaves this loop (not an inner
/// one).
pub(crate) fn contains_break(flow: &Flow, nodes: &[Node]) -> bool {
    match flow {
        Flow::Node(n) => nodes[*n].role == Role::Break,
        Flow::Seq { items, .. } => items.iter().any(|f| contains_break(f, nodes)),
        Flow::If { yes, no, .. } => contains_break(yes, nodes) || contains_break(no, nodes),
        Flow::Loop { .. } => false,
    }
}

fn collect_functions(stmts: &[Stmt], out: &mut HashSet<String>) {
    for stmt in stmts {
        if stmt.kind == Kind::Def
            && let Some(name) = def_name(&stmt.text)
        {
            out.insert(name.to_string());
        }
        collect_functions(&stmt.body, out);
    }
}

fn def_name(header: &str) -> Option<&str> {
    let rest = header.strip_prefix("async").map_or(header, str::trim_start);
    let rest = rest.strip_prefix("def")?.trim_start();
    let len = rest
        .char_indices()
        .find(|&(_, c)| !label::is_name_char(c))
        .map_or(rest.len(), |(j, _)| j);
    (len > 0).then(|| &rest[..len])
}

/// `def f(a, b) -> int` → `f(a, b)`.
fn def_signature(header: &str) -> String {
    let rest = header.strip_prefix("async").map_or(header, str::trim_start);
    let rest = rest.strip_prefix("def").unwrap_or(rest).trim();
    let rest = match rest
        .find('(')
        .and_then(|open| label::matching_close(&rest[open..]).map(|close| open + close + 1))
    {
        Some(end) => &rest[..end],
        None => rest,
    };
    one_line(rest)
}

fn class_name(header: &str) -> &str {
    let rest = header.strip_prefix("class").unwrap_or(header).trim_start();
    let len = rest
        .char_indices()
        .find(|&(_, c)| !label::is_name_char(c))
        .map_or(rest.len(), |(j, _)| j);
    &rest[..len]
}

/// The first indentation step the file uses: the difference between a
/// header's indentation and its body's.
fn find_indent_unit(stmts: &[Stmt]) -> Option<String> {
    for stmt in stmts {
        if let Some(child) = stmt.body.iter().find(|s| !s.inline)
            && let Some(unit) = child.indent_text.strip_prefix(stmt.indent_text.as_str())
            && !unit.is_empty()
        {
            return Some(unit.to_string());
        }
        if let Some(unit) = find_indent_unit(&stmt.body) {
            return Some(unit);
        }
    }
    None
}
