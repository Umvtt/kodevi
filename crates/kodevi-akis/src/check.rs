//! Kontroller: gentle notes on a flowchart, in Hata Yardımcısı's voice.
//!
//! The diagram is drawn from the code, so it always has Başla and Bitir and
//! every Karar has two exits. What can still be wrong is the program's
//! flow: a step that is never reached, a loop that never ends. Every check
//! here is careful: when in doubt it says nothing.

use std::collections::HashSet;

use kodevi_i18n::t;

use crate::chart::{Diagram, Flow, Node, Role, contains_break};
use crate::label::{assignment, is_keyword, matching_close};
use crate::layout::Words;
use crate::parse::{is_word, split_top, walk};

/// A note on one symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The symbol, in [`Diagram::nodes`].
    pub node: usize,
    pub kind: Check,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    /// The step before it never lets the program come here. `after` is the
    /// symbol that leads away (`return`, `break`...), if it is one symbol:
    /// its index in [`Diagram::nodes`].
    Unreachable { after: Option<usize> },
    /// `while True:` with no way out.
    Endless,
    /// A `while` whose condition's names never change inside the loop.
    Unchanged { names: Vec<String> },
}

impl Finding {
    /// A short title for the side card.
    pub fn title(&self) -> String {
        match self.kind {
            Check::Unreachable { .. } => t!("kontrol.ulasilamaz"),
            Check::Endless => t!("kontrol.bitmez"),
            Check::Unchanged { .. } => t!("kontrol.bitmeyebilir"),
        }
        .to_string()
    }

    /// What is wrong and what to do, in plain words: the words the
    /// symbols show (`words`), so the note names what the student sees.
    /// `nodes` are the diagram's symbols.
    pub fn explain(&self, nodes: &[Node], words: Words) -> String {
        let python = words == Words::Python;
        match &self.kind {
            Check::Unreachable { after: Some(step) } => match nodes.get(*step) {
                Some(node) => {
                    let shown = if python { &node.python } else { &node.turkish };
                    t!("kontrol.ulasilamaz-adim", adim = shown.as_str())
                }
                None => t!("kontrol.ulasilamaz-yollar").to_string(),
            },
            Check::Unreachable { after: None } => t!("kontrol.ulasilamaz-yollar").to_string(),
            Check::Endless if python => t!("kontrol.bitmez-aciklama-python").to_string(),
            Check::Endless => t!("kontrol.bitmez-aciklama").to_string(),
            Check::Unchanged { names } => {
                let example = |name: &str| {
                    let arrow = if python { "=" } else { "←" };
                    format!("{name} {arrow} {name} + 1")
                };
                match names.as_slice() {
                    [one] => t!(
                        "kontrol.degismiyor",
                        ad = one.as_str(),
                        ornek = example(one).as_str()
                    ),
                    [first, ..] => {
                        // "a, b ve c"
                        let (last, rest) = names.split_last().unwrap_or((first, &[]));
                        let list = format!("{} {} {last}", rest.join(", "), t!("kontrol.ve"));
                        t!(
                            "kontrol.degismiyor-hepsi",
                            adlar = list.as_str(),
                            ornek = example(first).as_str()
                        )
                    }
                    [] => String::new(),
                }
            }
        }
    }
}

/// The notes on `diagram`. `functions` are the names of the file's own
/// functions: a loop that calls one may change anything, so it is left
/// alone.
pub fn check(diagram: &Diagram, functions: &HashSet<&str>) -> Vec<Finding> {
    let mut out = Vec::new();
    visit(&diagram.flow, &diagram.nodes, functions, false, &mut out);
    out.sort_by_key(|f| f.node);
    out.dedup_by_key(|f| f.node);
    out
}

/// `guarded`: inside a `try`, where an error may leave any loop.
fn visit(
    flow: &Flow,
    nodes: &[Node],
    functions: &HashSet<&str>,
    guarded: bool,
    out: &mut Vec<Finding>,
) {
    match flow {
        Flow::Node(_) => {}
        Flow::Seq { items, .. } => {
            // In `try`, an `except` is reached from anywhere in its body.
            let try_ = is_try(items, nodes);
            for (i, item) in items.iter().enumerate() {
                visit(item, nodes, functions, guarded || try_, out);
                if try_ || can_finish(item, nodes) {
                    continue;
                }
                let next = items[i + 1..].iter().find_map(first_node);
                // An endless loop has its own note; one is enough.
                let endless = matches!(item, Flow::Loop { head, .. }
                    if out.iter().any(|f| f.node == *head));
                if let Some(next) = next
                    && !endless
                {
                    let after = match item {
                        Flow::Node(n) => Some(*n),
                        _ => None,
                    };
                    out.push(Finding {
                        node: next,
                        kind: Check::Unreachable { after },
                    });
                }
                break;
            }
        }
        Flow::If { yes, no, .. } => {
            visit(yes, nodes, functions, guarded, out);
            visit(no, nodes, functions, guarded, out);
        }
        Flow::Loop {
            head, body, exits, ..
        } => {
            visit(body, nodes, functions, guarded, out);
            let leaves = contains_break(body, nodes) || has_role(body, nodes, LEAVE);
            // A generator's `while True` hands out values forever on
            // purpose.
            let yields = {
                let mut found = false;
                each_node(body, &mut |n| {
                    found |= nodes[n]
                        .python
                        .split(|c: char| !is_word(c))
                        .any(|w| w == "yield");
                });
                found
            };
            if !*exits && !leaves && !guarded && !yields {
                out.push(Finding {
                    node: *head,
                    kind: Check::Endless,
                });
            } else if *exits
                && !leaves
                && nodes[*head].role == Role::While
                && let Some(names) = unchanged(&nodes[*head], body, nodes, functions)
            {
                out.push(Finding {
                    node: *head,
                    kind: Check::Unchanged { names },
                });
            }
        }
    }
}

const LEAVE: &[Role] = &[Role::Return, Role::Raise];

/// Whether the program can go on after `flow`. Careful the other way from
/// the chart's own test: a `try` may jump to its `except` from anywhere, and
/// a `with` may swallow an error (`suppress`), so they always can.
fn can_finish(flow: &Flow, nodes: &[Node]) -> bool {
    match flow {
        Flow::Node(n) => !matches!(
            nodes[*n].role,
            Role::Return | Role::Raise | Role::Break | Role::Continue
        ),
        Flow::Seq { items, block, .. } => {
            if is_try(items, nodes)
                || matches!(items.first(), Some(Flow::Node(n)) if nodes[*n].role == Role::With)
            {
                return true;
            }
            // A loop and its `else:`, which `break` jumps over.
            if let (false, [Flow::Loop { body, exits, .. }, otherwise]) = (*block, items.as_slice())
            {
                return contains_break(body, nodes) || (*exits && can_finish(otherwise, nodes));
            }
            items.iter().all(|f| can_finish(f, nodes))
        }
        Flow::If { yes, no, .. } => can_finish(yes, nodes) || can_finish(no, nodes),
        Flow::Loop { body, exits, .. } => *exits || contains_break(body, nodes),
    }
}

fn is_try(items: &[Flow], nodes: &[Node]) -> bool {
    matches!(items.first(), Some(Flow::Node(n)) if nodes[*n].role == Role::Try)
}

fn first_node(flow: &Flow) -> Option<usize> {
    match flow {
        Flow::Node(n) => Some(*n),
        Flow::Seq { items, .. } => items.iter().find_map(first_node),
        Flow::If { cond, .. } => Some(*cond),
        Flow::Loop { head, .. } => Some(*head),
    }
}

fn has_role(flow: &Flow, nodes: &[Node], roles: &[Role]) -> bool {
    let mut found = false;
    each_node(flow, &mut |n| found |= roles.contains(&nodes[n].role));
    found
}

fn each_node(flow: &Flow, visit: &mut impl FnMut(usize)) {
    match flow {
        Flow::Node(n) => visit(*n),
        Flow::Seq { items, .. } => items.iter().for_each(|f| each_node(f, visit)),
        Flow::If { cond, yes, no } => {
            visit(*cond);
            each_node(yes, visit);
            each_node(no, visit);
        }
        Flow::Loop { head, body, .. } => {
            visit(*head);
            each_node(body, visit);
        }
    }
}

/// Calls whose result depends only on their arguments.
const PURE: &[&str] = &[
    "len", "abs", "int", "float", "str", "round", "min", "max", "sum", "bool",
];

/// The names in a `while` condition, if none of them changes in the body.
fn unchanged(
    head: &Node,
    body: &Flow,
    nodes: &[Node],
    functions: &HashSet<&str>,
) -> Option<Vec<String>> {
    let cond = head.python.strip_prefix("while")?.trim();
    let mut names = Vec::new();
    for (_, word) in words(cond) {
        match word {
            Word::Call(name) if PURE.contains(&name) => {}
            // Objects can be changed in many ways: left alone.
            Word::Call(_) | Word::Method(_) | Word::Attr(_) => return None,
            Word::Name(name) => {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    if names.is_empty() {
        return None;
    }
    let mut changed = HashSet::new();
    // `while (n := n - 1) > 0` changes n itself.
    changes(cond, &mut changed);
    let mut unsure = false;
    each_node(body, &mut |n| {
        let text = nodes[n].python.as_str();
        unsure |= words(text).iter().any(|(_, w)| match w {
            Word::Call(name) => {
                functions.contains(name)
                    || matches!(*name, "exec" | "eval" | "globals" | "setattr" | "vars")
            }
            _ => false,
        });
        changes(text, &mut changed);
    });
    if unsure || names.iter().any(|n| changed.contains(n)) {
        return None;
    }
    Some(names.into_iter().map(str::to_string).collect())
}

#[derive(Debug, PartialEq, Eq)]
enum Word<'a> {
    /// A name read: `i`, or `liste` in `liste[0]`.
    Name(&'a str),
    /// `kisi.ad` — an attribute read, named by its object.
    Attr(&'a str),
    /// `len(` — a call of a plain name.
    Call(&'a str),
    /// `liste.pop(`, `a.b.c(` — a method call, named by its object.
    Method(&'a str),
}

/// The names in an expression, outside strings, with where each starts and
/// how it is used. Attribute names after the dot and keywords are left out.
fn words(text: &str) -> Vec<(usize, Word<'_>)> {
    let mut starts = Vec::new();
    let mut prev: Option<char> = None;
    walk(text, |i, c, _| {
        if is_word(c) && !prev.is_some_and(is_word) {
            starts.push(i);
        }
        prev = Some(c);
        true
    });
    let word_at = |at: usize| {
        let end = text[at..]
            .find(|c: char| !is_word(c))
            .map_or(text.len(), |e| at + e);
        &text[at..end]
    };
    let mut out = Vec::new();
    for start in starts {
        let word = word_at(start);
        let before = text[..start].trim_end().chars().next_back();
        if word.starts_with(|c: char| c.is_ascii_digit()) || is_keyword(word) || before == Some('.')
        {
            continue;
        }
        let mut rest = text[start + word.len()..].trim_start();
        if rest.starts_with('(') {
            out.push((start, Word::Call(word)));
            continue;
        }
        // Follow `.a.b` to see whether it ends in a call.
        let mut attribute = false;
        while let Some(after_dot) = rest.strip_prefix('.') {
            let after_dot = after_dot.trim_start();
            let len = after_dot
                .find(|c: char| !is_word(c))
                .unwrap_or(after_dot.len());
            if len == 0 {
                break;
            }
            attribute = true;
            rest = after_dot[len..].trim_start();
        }
        out.push((
            start,
            match (attribute, rest.starts_with('(')) {
                (true, true) => Word::Method(word),
                (true, false) => Word::Attr(word),
                _ => Word::Name(word),
            },
        ));
    }
    out
}

/// Calls that never change their arguments.
const READS_ONLY: &[&str] = &["print", "input", "range", "type", "isinstance", "repr"];

/// Adds the names a statement may change: assignment targets, `for` and
/// `as` names, `del`, `:=`, objects whose methods it calls and names handed
/// to a call (a list given to a function can be changed by it).
fn changes<'a>(text: &'a str, out: &mut HashSet<&'a str>) {
    let base = |target: &'a str| {
        let t = target
            .trim()
            .trim_start_matches(['(', '[', '*'])
            .trim_start();
        let end = t.find(|c: char| !is_word(c)).unwrap_or(t.len());
        &t[..end]
    };
    let add_targets = |targets: &'a str, out: &mut HashSet<&'a str>| {
        for part in split_top(targets, ',') {
            let name = base(part);
            if !name.is_empty() {
                out.insert(name);
            }
        }
    };
    let found = words(text);
    for (at, word) in &found {
        match word {
            Word::Method(name) => {
                out.insert(name);
            }
            Word::Call(name) if !PURE.contains(name) && !READS_ONLY.contains(name) => {
                let open = at + name.len() + text[at + name.len()..].find('(').unwrap_or(0);
                let close = matching_close(&text[open..]).map_or(text.len(), |c| open + c);
                for (inner, word) in &found {
                    if let Word::Name(arg) | Word::Attr(arg) = word
                        && (open..close).contains(inner)
                    {
                        out.insert(arg);
                    }
                }
            }
            _ => {}
        }
    }
    let first = text.split(|c: char| !is_word(c)).next().unwrap_or("");
    match first {
        "for" => {
            let rest = &text[3..];
            if let Some(at) = rest.find(" in ") {
                add_targets(&rest[..at], out);
            }
        }
        "del" => add_targets(&text[3..], out),
        "with" | "except" => {
            for part in text.split(" as ").skip(1) {
                add_targets(part.split(',').next().unwrap_or(""), out);
            }
        }
        _ => {
            // `a = b = 0` has two targets.
            let mut rest = text;
            while let Some((at, op)) = assignment(rest) {
                add_targets(&rest[..at - op.len()], out);
                rest = &rest[at + 1..];
            }
        }
    }
    // `(n := n - 1)`
    let mut from = 0;
    while let Some(at) = text[from..].find(":=") {
        let head = text[..from + at].trim_end();
        let start = head
            .char_indices()
            .rev()
            .take_while(|(_, c)| is_word(*c))
            .last()
            .map_or(head.len(), |(i, _)| i);
        out.insert(&head[start..]);
        from += at + 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::chart;

    fn findings(source: &str) -> Vec<(String, Check)> {
        let chart = chart(source);
        let functions: HashSet<&str> = chart
            .diagrams
            .iter()
            .filter_map(|d| d.function.as_deref())
            .collect();
        chart
            .diagrams
            .iter()
            .flat_map(|d| {
                check(d, &functions)
                    .into_iter()
                    .map(|f| (d.nodes[f.node].python.clone(), f.kind))
            })
            .collect()
    }

    #[test]
    fn a_step_after_return_or_break_is_never_reached() {
        let source = "def f(x):\n    return x\n    print(x)\n";
        let found = findings(source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, "print(x)");
        let Check::Unreachable { after: Some(after) } = found[0].1 else {
            panic!("{found:?}");
        };
        // The note names the leaving step in the words the symbols show.
        let chart = chart(source);
        let nodes = &chart.diagrams[1].nodes;
        assert_eq!(nodes[after].python, "return x");
        let note = |words| {
            Finding {
                node: 0,
                kind: found[0].1.clone(),
            }
            .explain(nodes, words)
        };
        assert!(
            note(Words::Turkish).contains("“Döndür: x”"),
            "{}",
            note(Words::Turkish)
        );
        assert!(
            note(Words::Python).contains("“return x”"),
            "{}",
            note(Words::Python)
        );
        let found = findings("for i in range(3):\n    break\n    i += 1\n");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, "i += 1");
        // Both ways of an if leave: what follows is never reached.
        let found = findings(
            "def f(x):\n    if x:\n        return 1\n    else:\n        return 2\n    print(x)\n",
        );
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0],
            ("print(x)".to_string(), Check::Unreachable { after: None })
        );
    }

    #[test]
    fn try_and_one_way_returns_are_not_flagged() {
        let clean = [
            "def f(x):\n    if x:\n        return 1\n    print(x)\n",
            "def f(x):\n    try:\n        return int(x)\n    except ValueError:\n        print('olmadı')\n    return 0\n",
            "while True:\n    s = input()\n    if s == 'q':\n        break\nprint('bitti')\n",
            "for i in range(3):\n    if i == 1:\n        continue\n    print(i)\n",
            "for v in x:\n    if v:\n        break\nelse:\n    raise ValueError\nprint(v)\n",
            "def f():\n    with suppress(KeyError):\n        return d[1]\n    return 0\n",
            "try:\n    while True:\n        x = next(it)\nexcept StopIteration:\n    pass\n",
            "def g():\n    while True:\n        yield 1\n",
        ];
        for source in clean {
            assert_eq!(findings(source), [], "{source}");
        }
    }

    #[test]
    fn a_while_true_without_a_way_out_never_ends() {
        let found = findings("while True:\n    print('merhaba')\nprint('son')\n");
        assert_eq!(found, [("while True".to_string(), Check::Endless)]);
        // A break of an inner loop does not leave the outer one.
        let found = findings("while True:\n    for i in range(3):\n        break\n");
        assert_eq!(found, [("while True".to_string(), Check::Endless)]);
        // return and exit() do.
        assert_eq!(
            findings("def f():\n    while True:\n        return 1\n"),
            []
        );
        assert_eq!(findings("while True:\n    exit()\n"), []);
    }

    #[test]
    fn a_condition_that_never_changes_is_noted() {
        let found = findings("i = 0\nwhile i < 10:\n    print(i)\n");
        assert_eq!(
            found,
            [(
                "while i < 10".to_string(),
                Check::Unchanged {
                    names: vec!["i".into()]
                }
            )]
        );
        let found = findings("a = 1\nb = 5\nwhile a < b and len(s) > 0:\n    print(a)\n");
        assert_eq!(
            found[0].1,
            Check::Unchanged {
                names: vec!["a".into(), "b".into(), "s".into()]
            }
        );
    }

    #[test]
    fn any_change_of_the_condition_is_enough() {
        let clean = [
            "while i < 10:\n    i += 1\n",
            "while i < 10:\n    if i % 2:\n        print(i)\n    i = i + 1\n",
            "while sayi > 0:\n    sayi, kalan = divmod(sayi, 10)\n",
            "while liste:\n    liste.pop()\n",
            "while not bitti:\n    bitti = input() == 'e'\n",
            "while n > 1:\n    for n in range(1):\n        pass\n",
            "while (n := n - 1) > 0:\n    print(n)\n",
            "while kisi.yas < 18:\n    kisi.yas += 1\n",
            "while a < 3:\n    del a\n",
            // Calls that may change things: left alone.
            "while devam():\n    print(1)\n",
            "while x < 3:\n    artir()\ndef artir():\n    global x\n    x += 1\n",
            "while i < 3:\n    if i:\n        break\n",
            "while len(h) > 1:\n    heappop(h)\n",
            "while kisi.yas < 18:\n    print(kisi)\n",
            "def f(i):\n    while i < 3:\n        return i\n",
            "while s != 'q':\n    s = input('?')\n",
        ];
        for source in clean {
            assert_eq!(findings(source), [], "{source}");
        }
    }

    #[test]
    fn the_notes_name_what_to_change() {
        let note = |names: &[&str], words| {
            Finding {
                node: 0,
                kind: Check::Unchanged {
                    names: names.iter().map(|n| n.to_string()).collect(),
                },
            }
            .explain(&[], words)
        };
        let one = note(&["i"], Words::Turkish);
        assert!(one.contains("“i ← i + 1”"), "{one}");
        let many = note(&["i", "j", "sayi"], Words::Turkish);
        assert!(many.starts_with("Koşuldaki i, j ve sayi "), "{many}");
        assert!(many.contains("“i ← i + 1”"), "{many}");
        // With Python words on the symbols, the example is Python too.
        let python = note(&["i"], Words::Python);
        assert!(python.contains("“i = i + 1”"), "{python}");
        let endless = |words| {
            Finding {
                node: 0,
                kind: Check::Endless,
            }
            .explain(&[], words)
        };
        assert!(endless(Words::Turkish).contains("“Hep tekrarla”"));
        assert!(
            endless(Words::Python).contains("“while True”"),
            "{}",
            endless(Words::Python)
        );
        assert!(!endless(Words::Python).contains("Hep tekrarla"));
    }

    #[test]
    fn words_skip_strings_attributes_and_keywords() {
        assert_eq!(
            words("not x.ad and len(y) > 0 or 'z' in t.k(1) + a.b.c()")
                .into_iter()
                .map(|(_, w)| w)
                .collect::<Vec<_>>(),
            [
                Word::Attr("x"),
                Word::Call("len"),
                Word::Name("y"),
                Word::Method("t"),
                Word::Method("a"),
            ]
        );
    }
}
