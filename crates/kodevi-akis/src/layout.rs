//! Places a diagram's symbols and lines: top to bottom, the "Evet" branch
//! straight down, "Hayır" to the right, loops with a tidy return line on
//! the left and their exit on the right.
//!
//! The layout follows the code's structure instead of guessing it from a
//! graph, so it is fast (a few microseconds per symbol) and stable: a
//! small edit moves only what is below or beside it.

use kodevi_i18n::t;

use crate::chart::{Diagram, Exits, Flow, Node, Role, Shape};

/// Text sizes, in pixels at 100 % zoom. Symbols use a monospaced font so
/// that widths are exact.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub char_width: f32,
    pub line_height: f32,
}

impl Default for Metrics {
    fn default() -> Self {
        // JetBrains Mono at 13 px.
        Self {
            char_width: 7.8,
            line_height: 18.0,
        }
    }
}

/// Which words the symbols show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Words {
    /// "Oku: ad", "toplam ← toplam + i".
    #[default]
    Turkish,
    /// The code as written.
    Python,
}

/// A placed symbol.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeBox {
    pub node: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub lines: Vec<String>,
    /// Quieter lines under the text (the question of an `input`).
    pub note: Vec<String>,
}

impl NodeBox {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// An Açıklama note beside a symbol: the step's `#` comment in an open
/// bracket, joined to the symbol by a dashed line.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteBox {
    pub node: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub lines: Vec<String>,
    /// Where the note is; its bracket is on the side that faces the symbol.
    pub side: NoteSide,
    /// The dashed line, from the symbol's edge to the bracket.
    pub link: [(f32, f32); 2],
}

impl NoteBox {
    /// The note's bracket: an open box on the side that faces the symbol,
    /// as four points of one line.
    pub fn bracket(&self) -> [(f32, f32); 4] {
        let (x, y, w, h, b) = (self.x, self.y, self.w, self.h, NOTE_BRACKET);
        match self.side {
            NoteSide::Right => [(x + b, y), (x, y), (x, y + h), (x + b, y + h)],
            NoteSide::Left => [
                (x + w - b, y),
                (x + w, y),
                (x + w, y + h),
                (x + w - b, y + h),
            ],
            NoteSide::Below => [(x, y + b), (x, y), (x + w, y), (x + w, y + b)],
        }
    }

    /// The middle of each text line, at its left end.
    pub fn line_starts(&self, line_height: f32) -> impl Iterator<Item = (&str, f32, f32)> {
        let x = self.x + NOTE_PAD;
        let top = self.y + NOTE_PAD / 2.0 + line_height / 2.0;
        self.lines
            .iter()
            .enumerate()
            .map(move |(i, l)| (l.as_str(), x, top + i as f32 * line_height))
    }
}

/// The length of a note bracket's ends.
pub const NOTE_BRACKET: f32 = 8.0;

/// Where a note is, from its symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteSide {
    /// The usual place.
    Right,
    /// Decisions and loops: their way out is on the right.
    Left,
    /// `break` and `continue`: their lines go sideways, and nothing comes
    /// after them.
    Below,
}

/// A Bağlantı circle: the main line stops here and goes on at the circle
/// with the same number on the next page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Connector {
    /// The center.
    pub x: f32,
    pub y: f32,
    pub number: usize,
}

/// The radius of a Bağlantı circle.
pub const CONNECTOR_RADIUS: f32 = 13.0;

/// A line made of straight pieces.
#[derive(Debug, Clone, PartialEq)]
pub struct Wire {
    pub points: Vec<(f32, f32)>,
    /// Ends with an arrowhead.
    pub arrow: bool,
}

/// "Evet", "Hayır" or "Bitti" next to a line.
#[derive(Debug, Clone, PartialEq)]
pub struct WireLabel {
    pub text: &'static str,
    /// Top-left corner.
    pub x: f32,
    pub y: f32,
}

/// Where a slot's "+" button is drawn (its center).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotPoint {
    pub slot: usize,
    pub x: f32,
    pub y: f32,
}

/// The outline of a symbol, shared by the screen and the exports.
#[derive(Debug, Clone, PartialEq)]
pub enum Outline {
    /// A rectangle with rounded corners.
    Rounded { radius: f32 },
    /// A closed polygon, its corners in order.
    Polygon(Vec<(f32, f32)>),
}

/// The outline of `shape` drawn in the rectangle `x, y, w, h`. `scale` is
/// the zoom, for the corner radius and the slant of a parallelogram.
pub fn outline(shape: Shape, x: f32, y: f32, w: f32, h: f32, scale: f32) -> Outline {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    match shape {
        Shape::Terminal => Outline::Rounded { radius: h / 2.0 },
        Shape::Process | Shape::Subprogram => Outline::Rounded {
            radius: 3.0 * scale,
        },
        Shape::Jump => Outline::Rounded { radius: h / 3.0 },
        Shape::Io => {
            let skew = (SKEW * scale).min(w / 4.0);
            Outline::Polygon(vec![
                (x + skew, y),
                (x + w, y),
                (x + w - skew, y + h),
                (x, y + h),
            ])
        }
        Shape::Decision => Outline::Polygon(vec![(cx, y), (x + w, cy), (cx, y + h), (x, cy)]),
        Shape::Loop => {
            let inset = (h / 2.0).min(w / 4.0);
            Outline::Polygon(vec![
                (x + inset, y),
                (x + w - inset, y),
                (x + w, cy),
                (x + w - inset, y + h),
                (x + inset, y + h),
                (x, cy),
            ])
        }
    }
}

/// The inset of a subprogram's two side bars.
pub const SUBPROGRAM_BAR: f32 = 8.0;

/// A laid-out diagram. Coordinates start at (0, 0), top left.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    /// One per node, in node order.
    pub boxes: Vec<NodeBox>,
    pub wires: Vec<Wire>,
    pub labels: Vec<WireLabel>,
    pub slots: Vec<SlotPoint>,
    /// Where lines join.
    pub dots: Vec<(f32, f32)>,
    /// Açıklama notes, in node order.
    pub notes: Vec<NoteBox>,
    /// Bağlantı circles where a diagram split over pages goes on (only on
    /// pages made by [`crate::pages::split`]).
    pub connectors: Vec<Connector>,
    pub width: f32,
    pub height: f32,
}

impl Layout {
    pub fn node_at(&self, x: f32, y: f32) -> Option<usize> {
        self.boxes.iter().find(|b| b.contains(x, y)).map(|b| b.node)
    }

    /// The slot whose button is under (x, y), within `radius`.
    pub fn slot_at(&self, x: f32, y: f32, radius: f32) -> Option<usize> {
        self.slots
            .iter()
            .find(|s| (s.x - x).powi(2) + (s.y - y).powi(2) <= radius * radius)
            .map(|s| s.slot)
    }
}

/// Room for an arrow with a "+" button on it.
pub const GAP: f32 = 34.0;
/// Room between the Evet branch and the Hayır line.
const BRANCH: f32 = 36.0;
/// Distance of a loop's return and exit lines from its contents.
const LANE: f32 = 22.0;
/// Length of the short lines where branches join.
const MERGE: f32 = 14.0;
/// Room above a loop's head for the return line to come in.
const LOOP_TOP: f32 = 22.0;
/// Space around the whole diagram.
pub const MARGIN: f32 = 24.0;
/// The widest text in a symbol, in characters.
const WIDTH_CHARS: usize = 26;
const DECISION_CHARS: usize = 18;
const MAX_LINES: usize = 4;
/// How far a parallelogram leans.
pub const SKEW: f32 = 12.0;
/// The widest line of an Açıklama note, in characters, and its most lines.
const NOTE_CHARS: usize = 24;
const NOTE_LINES: usize = 3;
/// The dashed line between a symbol and its note.
const NOTE_GAP: f32 = 26.0;
/// Room inside a note's bracket.
pub const NOTE_PAD: f32 = 8.0;

pub fn layout(diagram: &Diagram, words: Words, metrics: Metrics) -> Layout {
    let mut ctx = Ctx {
        diagram,
        words,
        metrics,
    };
    let frag = ctx.flow(&diagram.flow);
    let mut out = frag.out;
    let dx = frag.left + MARGIN;
    out.shift(dx, MARGIN);
    let mut boxes = out.boxes;
    boxes.sort_by_key(|b| b.node);
    let mut notes = out.notes;
    notes.sort_by_key(|n| n.node);
    Layout {
        boxes,
        notes,
        connectors: Vec::new(),
        wires: out.wires,
        labels: out.labels,
        slots: out.slots,
        dots: out.dots,
        width: (frag.left + frag.right + 2.0 * MARGIN).ceil(),
        height: (frag.height + 2.0 * MARGIN).ceil(),
    }
}

#[derive(Default)]
struct Out {
    boxes: Vec<NodeBox>,
    wires: Vec<Wire>,
    labels: Vec<WireLabel>,
    slots: Vec<SlotPoint>,
    dots: Vec<(f32, f32)>,
    notes: Vec<NoteBox>,
}

impl Out {
    fn shift(&mut self, dx: f32, dy: f32) {
        for b in &mut self.boxes {
            b.x += dx;
            b.y += dy;
        }
        for w in &mut self.wires {
            for p in &mut w.points {
                p.0 += dx;
                p.1 += dy;
            }
        }
        for l in &mut self.labels {
            l.x += dx;
            l.y += dy;
        }
        for s in &mut self.slots {
            s.x += dx;
            s.y += dy;
        }
        for d in &mut self.dots {
            d.0 += dx;
            d.1 += dy;
        }
        for n in &mut self.notes {
            n.x += dx;
            n.y += dy;
            for p in &mut n.link {
                p.0 += dx;
                p.1 += dy;
            }
        }
    }

    fn append(&mut self, mut other: Out, dx: f32, dy: f32) {
        other.shift(dx, dy);
        self.boxes.extend(other.boxes);
        self.wires.extend(other.wires);
        self.labels.extend(other.labels);
        self.slots.extend(other.slots);
        self.dots.extend(other.dots);
        self.notes.extend(other.notes);
    }

    fn wire(&mut self, points: Vec<(f32, f32)>, arrow: bool) {
        self.wires.push(Wire { points, arrow });
    }
}

/// A laid-out piece. Its entry is at (0, 0), its exit (if it has one) at
/// (0, height).
struct Frag {
    out: Out,
    left: f32,
    right: f32,
    height: f32,
    exits: bool,
    /// Where `break` and `continue` lines start, for the loop around them.
    breaks: Vec<(f32, f32)>,
    continues: Vec<(f32, f32)>,
    /// Starts with a symbol, so the line into it ends in an arrowhead.
    starts_with_node: bool,
}

impl Frag {
    fn empty() -> Self {
        Self {
            out: Out::default(),
            left: 0.0,
            right: 0.0,
            height: 0.0,
            exits: true,
            breaks: Vec::new(),
            continues: Vec::new(),
            starts_with_node: false,
        }
    }

    fn take_jumps(&mut self, other: &mut Frag, dx: f32, dy: f32) {
        self.breaks
            .extend(other.breaks.drain(..).map(|(x, y)| (x + dx, y + dy)));
        self.continues
            .extend(other.continues.drain(..).map(|(x, y)| (x + dx, y + dy)));
    }
}

struct Ctx<'a> {
    diagram: &'a Diagram,
    words: Words,
    metrics: Metrics,
}

impl Ctx<'_> {
    fn flow(&mut self, flow: &Flow) -> Frag {
        match flow {
            Flow::Node(n) => self.node(*n),
            Flow::Seq {
                items,
                slots,
                block,
            } => self.seq(items, slots, *block),
            Flow::If { cond, yes, no } => self.branch(*cond, yes, no),
            Flow::Loop {
                head,
                body,
                exits,
                labels,
            } => self.loop_(*head, body, *exits, *labels),
        }
    }

    fn node_box(&self, n: usize) -> NodeBox {
        let node: &Node = &self.diagram.nodes[n];
        let m = self.metrics;
        let width_chars = if node.shape == Shape::Decision {
            DECISION_CHARS
        } else {
            WIDTH_CHARS
        };
        let text = match self.words {
            Words::Turkish => &node.turkish,
            Words::Python => &node.python,
        };
        let lines = crate::label::wrap(text, width_chars, MAX_LINES);
        let note = match (&node.note, self.words) {
            (Some(note), Words::Turkish) => crate::label::wrap(note, WIDTH_CHARS, 2),
            _ => Vec::new(),
        };
        let chars = lines
            .iter()
            .chain(&note)
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0) as f32;
        let tw = chars * m.char_width;
        let th = (lines.len() + note.len()) as f32 * m.line_height;
        let (w, h) = match node.shape {
            Shape::Process | Shape::Jump => ((tw + 28.0).max(120.0), (th + 18.0).max(38.0)),
            Shape::Subprogram => ((tw + 44.0).max(136.0), (th + 18.0).max(38.0)),
            Shape::Io => ((tw + 28.0).max(120.0) + 2.0 * SKEW, (th + 18.0).max(38.0)),
            Shape::Terminal => ((tw + 40.0).max(100.0), (th + 16.0).max(36.0)),
            Shape::Decision => ((tw * 1.5 + 36.0).max(120.0), (th + 38.0).max(60.0)),
            Shape::Loop => ((tw + 52.0).max(140.0), (th + 20.0).max(40.0)),
        };
        // Even widths keep the center on a whole pixel.
        let w = (w / 2.0).ceil() * 2.0;
        let h = h.ceil();
        NodeBox {
            node: n,
            x: -w / 2.0,
            y: 0.0,
            w,
            h,
            lines,
            note,
        }
    }

    /// The Açıklama note of the symbol `b`, on its `side`.
    fn note(&self, b: &NodeBox, side: NoteSide) -> Option<NoteBox> {
        let text = self.diagram.nodes[b.node].comment.as_deref()?;
        let m = self.metrics;
        let lines = crate::label::wrap(text, NOTE_CHARS, NOTE_LINES);
        let chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
        let w = (chars * m.char_width + 2.0 * NOTE_PAD).ceil();
        let h = (lines.len() as f32 * m.line_height + NOTE_PAD).ceil();
        let mid = b.y + b.h / 2.0;
        // Beside the middle of the symbol; a note taller than the symbol
        // starts at its top and reaches into the gap below it.
        let y = if h <= b.h { mid - h / 2.0 } else { b.y };
        let shape = self.diagram.nodes[b.node].shape;
        // The edge of the outline at the symbol's middle.
        let inset = if shape == Shape::Io { SKEW / 2.0 } else { 0.0 };
        let (x, y, link) = match side {
            NoteSide::Left => {
                let edge = b.x + inset;
                let x = edge - NOTE_GAP - w;
                (x, y, [(edge, mid), (x + w, mid)])
            }
            NoteSide::Right => {
                let edge = b.x + b.w - inset;
                let x = edge + NOTE_GAP;
                (x, y, [(edge, mid), (x, mid)])
            }
            NoteSide::Below => {
                let center = b.x + b.w / 2.0;
                let top = b.y + b.h + NOTE_GAP / 2.0;
                (
                    (center - w / 2.0).round(),
                    top,
                    [(center, b.y + b.h), (center, top)],
                )
            }
        };
        Some(NoteBox {
            node: b.node,
            x,
            y,
            w,
            h,
            lines,
            side,
            link,
        })
    }

    fn node(&mut self, n: usize) -> Frag {
        let b = self.node_box(n);
        let (w, h) = (b.w, b.h);
        let mut frag = Frag::empty();
        frag.left = w / 2.0;
        frag.right = w / 2.0;
        frag.height = h;
        let side = if self.diagram.nodes[n].shape == Shape::Jump {
            NoteSide::Below
        } else {
            NoteSide::Right
        };
        if let Some(note) = self.note(&b, side) {
            frag.left = frag.left.max(-note.x);
            frag.right = frag.right.max(note.x + note.w);
            if side == NoteSide::Below {
                frag.height = note.y + note.h;
            }
            frag.out.notes.push(note);
        }
        frag.starts_with_node = true;
        match self.diagram.nodes[n].role {
            Role::Return | Role::Raise => frag.exits = false,
            Role::Break => {
                frag.exits = false;
                frag.breaks.push((w / 2.0, h / 2.0));
            }
            Role::Continue => {
                frag.exits = false;
                frag.continues.push((-w / 2.0, h / 2.0));
            }
            _ => {}
        }
        frag.out.boxes.push(b);
        frag
    }

    fn seq(&mut self, items: &[Flow], slots: &[Option<usize>], block: bool) -> Frag {
        let mut frag = Frag::empty();
        let mut y = 0.0;
        let mut open = true;
        let mut previous_is_seq = true;
        for k in 0..=items.len() {
            let next = items.get(k);
            let next_is_seq = matches!(next, Some(Flow::Seq { .. }) | None);
            let gap = block || (k > 0 && !previous_is_seq && !next_is_seq);
            if gap {
                if open {
                    let next_frag_starts_with_node =
                        matches!(next, Some(Flow::Node(_) | Flow::If { .. }));
                    frag.out
                        .wire(vec![(0.0, y), (0.0, y + GAP)], next_frag_starts_with_node);
                    if let Some(Some(slot)) = slots.get(k) {
                        frag.out.slots.push(SlotPoint {
                            slot: *slot,
                            x: 0.0,
                            y: y + GAP / 2.0,
                        });
                    }
                } else if k == 0 {
                    // Not reachable; nothing to draw.
                }
                y += GAP;
            }
            let Some(item) = next else { break };
            let mut sub = self.flow(item);
            if k == 0 && !gap {
                frag.starts_with_node = sub.starts_with_node;
            }
            if !open {
                // Code after a `return` or `break` never runs; it is drawn
                // without a line into it.
            }
            frag.left = frag.left.max(sub.left);
            frag.right = frag.right.max(sub.right);
            frag.take_jumps(&mut sub, 0.0, y);
            frag.out.append(sub.out, 0.0, y);
            y += sub.height;
            open = sub.exits;
            previous_is_seq = matches!(item, Flow::Seq { .. });
        }
        frag.height = y;
        frag.exits = open;
        if block && items.is_empty() {
            frag.left = frag.left.max(12.0);
            frag.right = frag.right.max(12.0);
        }
        frag
    }

    fn branch(&mut self, cond: usize, yes: &Flow, no: &Flow) -> Frag {
        let d = self.node_box(cond);
        let (wd, hd) = (d.w, d.h);
        let mut frag = Frag::empty();
        frag.starts_with_node = true;
        // The Hayır line leaves to the right, so the note goes left.
        let note = self.note(&d, NoteSide::Left);
        let note_left = note.as_ref().map_or(0.0, |n| -n.x);
        frag.out.notes.extend(note);
        frag.out.boxes.push(d);

        let mut yes = self.flow(yes);
        let mut no = self.flow(no);
        let x_no = (yes.right.max(wd / 2.0) + BRANCH + no.left).max(wd / 2.0 + 48.0);

        // Hayır: from the right corner, across and down.
        frag.out.wire(
            vec![(wd / 2.0, hd / 2.0), (x_no, hd / 2.0), (x_no, hd)],
            no.starts_with_node,
        );
        frag.out.labels.push(WireLabel {
            text: t!("diyagram.hayir"),
            x: wd / 2.0 + 6.0,
            y: hd / 2.0 - self.metrics.line_height,
        });
        frag.out.labels.push(WireLabel {
            text: t!("diyagram.evet"),
            x: 12.0,
            y: hd + 1.0,
        });

        let bottom = hd + yes.height.max(no.height);
        let merge = bottom + MERGE;
        if yes.exits {
            frag.out
                .wire(vec![(0.0, hd + yes.height), (0.0, merge)], false);
        }
        if no.exits {
            frag.out.wire(
                vec![(x_no, hd + no.height), (x_no, merge), (0.0, merge)],
                !yes.exits,
            );
        }
        if yes.exits && no.exits {
            frag.out.dots.push((0.0, merge));
        }
        frag.exits = yes.exits || no.exits;
        frag.height = if frag.exits { merge } else { bottom };
        frag.left = yes.left.max(wd / 2.0).max(note_left);
        frag.right = (x_no + no.right.max(4.0)).max(wd / 2.0 + 60.0);
        frag.take_jumps(&mut yes, 0.0, hd);
        frag.take_jumps(&mut no, x_no, hd);
        frag.out.append(yes.out, 0.0, hd);
        frag.out.append(no.out, x_no, hd);
        frag
    }

    fn loop_(&mut self, head: usize, body: &Flow, exits: bool, labels: Exits) -> Frag {
        let mut h = self.node_box(head);
        let (wh, hh) = (h.w, h.h);
        h.y = LOOP_TOP;
        let mut frag = Frag::empty();
        // The way out is on the right, so the note goes left, between the
        // head and the line back to it.
        let note = self.note(&h, NoteSide::Left);
        let note_left = note.as_ref().map_or(0.0, |n| -n.x);
        frag.out.notes.extend(note);
        frag.out.boxes.push(h);
        frag.out.wire(vec![(0.0, 0.0), (0.0, LOOP_TOP)], true);
        let join = LOOP_TOP / 2.0 - 2.0;

        let mut inner = self.flow(body);
        let top = LOOP_TOP + hh;
        let body_bottom = top + inner.height;
        let x_l = -(inner.left.max(wh / 2.0).max(note_left) + LANE);
        let x_r = inner.right.max(wh / 2.0 + 48.0) + LANE;
        let breaks: Vec<(f32, f32)> = inner.breaks.drain(..).map(|(x, y)| (x, y + top)).collect();
        let continues: Vec<(f32, f32)> = inner
            .continues
            .drain(..)
            .map(|(x, y)| (x, y + top))
            .collect();

        if labels == Exits::YesNo {
            frag.out.labels.push(WireLabel {
                text: t!("diyagram.evet"),
                x: 12.0,
                y: top + 1.0,
            });
        }

        // `break` and `continue` lines: straight to their lane when nothing
        // is in the way, else around what is in the way (round 4, C3).
        let rects: Vec<Rect> = inner
            .out
            .boxes
            .iter()
            .map(|b| (b.x, b.y + top, b.w, b.h))
            .chain(inner.out.notes.iter().map(|n| (n.x, n.y + top, n.w, n.h)))
            .collect();
        let mut taken = Vec::new();
        let continues: Vec<Vec<(f32, f32)>> = continues
            .iter()
            .map(|&from| jump_route(&rects, &mut taken, from, x_l))
            .collect();
        let breaks: Vec<Vec<(f32, f32)>> = breaks
            .iter()
            .map(|&from| jump_route(&rects, &mut taken, from, x_r))
            .collect();
        let lowest = |routes: &[Vec<(f32, f32)>]| {
            routes
                .iter()
                .filter_map(|r| r.last().map(|p| p.1))
                .reduce(f32::max)
        };

        // The line back to the head, on the left.
        let back_y = body_bottom + MERGE;
        let lane_bottom = if inner.exits {
            Some(lowest(&continues).map_or(back_y, |y| y.max(back_y)))
        } else {
            lowest(&continues)
        };
        if inner.exits {
            frag.out.wire(
                vec![(0.0, body_bottom), (0.0, back_y), (x_l, back_y)],
                false,
            );
        }
        if let Some(bottom) = lane_bottom {
            frag.out
                .wire(vec![(x_l, bottom), (x_l, join), (0.0, join)], true);
            frag.out.dots.push((0.0, join));
        }
        for route in continues.iter() {
            let end = *route.last().unwrap_or(&(x_l, 0.0));
            frag.out.wire(route.clone(), false);
            frag.out.dots.push(end);
        }

        // The way out, on the right.
        let exit_y = if inner.exits || !continues.is_empty() {
            back_y + MERGE
        } else {
            body_bottom + MERGE
        };
        // Below every line that turned down to get around something.
        let exit_y = [lowest(&continues), lowest(&breaks)]
            .into_iter()
            .flatten()
            .fold(exit_y, |e, y| e.max(y + MERGE));
        let mid = LOOP_TOP + hh / 2.0;
        let leaves = exits || !breaks.is_empty();
        if exits {
            frag.out.wire(
                vec![(wh / 2.0, mid), (x_r, mid), (x_r, exit_y), (0.0, exit_y)],
                false,
            );
            frag.out.labels.push(WireLabel {
                text: match labels {
                    Exits::YesNo => t!("diyagram.hayir"),
                    Exits::Done => t!("diyagram.bitti"),
                },
                x: wh / 2.0 + 6.0,
                y: mid - self.metrics.line_height,
            });
        } else if let Some(first) = breaks
            .iter()
            .filter_map(|r| r.last().map(|p| p.1))
            .reduce(f32::min)
        {
            frag.out
                .wire(vec![(x_r, first), (x_r, exit_y), (0.0, exit_y)], false);
        }
        for route in breaks.iter() {
            let end = *route.last().unwrap_or(&(x_r, 0.0));
            frag.out.wire(route.clone(), false);
            frag.out.dots.push(end);
        }

        frag.exits = leaves;
        frag.height = if leaves {
            exit_y
        } else {
            lane_bottom.unwrap_or(body_bottom).max(body_bottom)
        };
        frag.left = -x_l + 4.0;
        frag.right = x_r + 4.0;
        frag.out.append(inner.out, 0.0, top);
        frag
    }
}

/// A rectangle: x, y, width, height.
type Rect = (f32, f32, f32, f32);

/// Whether the straight, level or upright line from `a` to `b` runs through
/// the inside of `r` (touching its border is fine).
fn cuts(a: (f32, f32), b: (f32, f32), r: Rect) -> bool {
    const EPS: f32 = 0.5;
    let (x0, x1) = (r.0 + EPS, r.0 + r.2 - EPS);
    let (y0, y1) = (r.1 + EPS, r.1 + r.3 - EPS);
    if (a.1 - b.1).abs() < 0.01 {
        let (l, rr) = (a.0.min(b.0), a.0.max(b.0));
        a.1 > y0 && a.1 < y1 && rr > x0 && l < x1
    } else {
        let (t, d) = (a.1.min(b.1), a.1.max(b.1));
        a.0 > x0 && a.0 < x1 && d > y0 && t < y1
    }
}

/// How far a `break` or `continue` line steps aside before it turns down.
const JUMP_STUB: f32 = 12.0;

/// The room a turned line keeps from symbols and notes.
const JUMP_ROOM: f32 = 6.0;

/// The line from a `break` or `continue` (its side, at `from`) to the
/// loop's lane at `lane_x`: straight across when nothing is in the way;
/// otherwise a short step aside, down below what is in the way, then across,
/// never along another such line (`taken`: level, left, right). If no such
/// way is found the straight line is kept.
fn jump_route(
    rects: &[Rect],
    taken: &mut Vec<(f32, f32, f32)>,
    from: (f32, f32),
    lane_x: f32,
) -> Vec<(f32, f32)> {
    let route = jump_route_inner(rects, taken, from, lane_x);
    if let [.., a, b] = route.as_slice() {
        taken.push((b.1, a.0.min(b.0), a.0.max(b.0)));
    }
    route
}

fn jump_route_inner(
    rects: &[Rect],
    taken: &[(f32, f32, f32)],
    from: (f32, f32),
    lane_x: f32,
) -> Vec<(f32, f32)> {
    let straight = vec![from, (lane_x, from.1)];
    if !rects.iter().any(|&r| cuts(from, (lane_x, from.1), r)) {
        return straight;
    }
    let roomy: Vec<Rect> = rects
        .iter()
        .map(|r| {
            (
                r.0 - JUMP_ROOM,
                r.1 - JUMP_ROOM,
                r.2 + 2.0 * JUMP_ROOM,
                r.3 + 2.0 * JUMP_ROOM,
            )
        })
        .collect();
    let clear = |a: (f32, f32), b: (f32, f32)| !roomy.iter().any(|&r| cuts(a, b, r));
    let free = |y: f32, l: f32, r: f32| {
        !taken
            .iter()
            .any(|&(ty, tl, tr)| (ty - y).abs() < JUMP_ROOM && tl < r && l < tr)
    };
    let dir = if lane_x < from.0 { -1.0 } else { 1.0 };
    let mut levels: Vec<f32> = rects
        .iter()
        .flat_map(|r| {
            let y = r.1 + r.3 + MERGE;
            [y, y + MERGE]
        })
        .filter(|&y| y > from.1)
        .collect();
    levels.sort_by(f32::total_cmp);
    levels.dedup();
    let mut stub = from.0 + dir * JUMP_STUB;
    for _ in 0..6 {
        if (lane_x - stub) * dir <= 0.0 || rects.iter().any(|&r| cuts(from, (stub, from.1), r)) {
            break;
        }
        let found = levels.iter().find(|&&y| {
            clear((stub, from.1), (stub, y))
                && clear((stub, y), (lane_x, y))
                && free(y, stub.min(lane_x), stub.max(lane_x))
        });
        if let Some(&y) = found {
            return vec![from, (stub, from.1), (stub, y), (lane_x, y)];
        }
        // Something below blocks the step down: step past its far side.
        let past = roomy
            .iter()
            .filter(|r| r.0 < stub && stub < r.0 + r.2 && r.1 + r.3 > from.1)
            .map(|r| if dir < 0.0 { r.0 } else { r.0 + r.2 })
            .reduce(|a, b| if dir < 0.0 { a.min(b) } else { a.max(b) });
        match past {
            Some(edge) => stub = edge + dir * JUMP_STUB,
            None => break,
        }
    }
    straight
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::chart;

    fn laid(source: &str) -> Layout {
        let chart = chart(source);
        layout(&chart.diagrams[0], Words::Turkish, Metrics::default())
    }

    #[test]
    fn a_straight_program_is_one_column() {
        let l = laid("ad = input('Adın? ')\nprint('Merhaba', ad)\n");
        assert_eq!(l.boxes.len(), 4);
        let centers: Vec<f32> = l.boxes.iter().map(|b| b.center().0).collect();
        assert!(
            centers.windows(2).all(|w| (w[0] - w[1]).abs() < 0.5),
            "{centers:?}"
        );
        let ys: Vec<f32> = l.boxes.iter().map(|b| b.y).collect();
        assert!(ys.windows(2).all(|w| w[0] < w[1]), "{ys:?}");
        assert_eq!(l.boxes[1].lines, ["Oku: ad"]);
        assert_eq!(l.boxes[1].note, ["'Adın? '"]);
        // A "+" before, between and after the two steps.
        assert_eq!(l.slots.len(), 3);
    }

    #[test]
    fn nothing_overlaps_in_branches_and_loops() {
        let source = "n = int(input())\ntoplam = 0\nfor i in range(1, n + 1):\n    if i % 2 == 0:\n        toplam += i\n    else:\n        print('tek', i)\n        if i > 5:\n            break\nwhile toplam > 0:\n    toplam -= 1\n    if toplam == 3:\n        continue\nprint(toplam)\n";
        let l = laid(source);
        for (i, a) in l.boxes.iter().enumerate() {
            for b in &l.boxes[i + 1..] {
                let apart =
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{:?} overlaps {:?}", a.lines, b.lines);
            }
        }
        for b in &l.boxes {
            assert!(b.x >= 0.0 && b.x + b.w <= l.width, "{:?}", b.lines);
            assert!(b.y >= 0.0 && b.y + b.h <= l.height, "{:?}", b.lines);
        }
    }

    #[test]
    fn two_hundred_symbols_are_laid_out_quickly() {
        let mut source = String::new();
        for i in 0..50 {
            source.push_str(&format!(
                "x{i} = int(input())\nif x{i} > {i}:\n    print(x{i})\nelse:\n    x{i} += 1\n"
            ));
        }
        let chart = chart(&source);
        let start = std::time::Instant::now();
        let l = layout(&chart.diagrams[0], Words::Turkish, Metrics::default());
        let took = start.elapsed();
        assert!(l.boxes.len() >= 200);
        // The budget is 150 ms on a weak school PC; a debug build here must
        // be far under it.
        assert!(took.as_millis() < 150, "{took:?}");
    }
}
