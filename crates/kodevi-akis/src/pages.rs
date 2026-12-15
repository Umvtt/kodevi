//! Cuts a tall diagram into pages for a PDF.
//!
//! A cut goes only through a straight part of the main line: a height where
//! nothing but that one vertical line is drawn (no symbol, note, label or
//! other line). The line stops in a numbered Bağlantı circle at the bottom
//! of one page and starts again from a circle with the same number at the
//! top of the next, the way textbooks draw it.

use crate::layout::{CONNECTOR_RADIUS, Connector, Layout, MARGIN, Wire};

/// Room for a Bağlantı circle at the edge of a page.
const CIRCLE_ROOM: f32 = 2.0 * CONNECTOR_RADIUS;
/// A cut needs this much free height around it.
const CLEAR: f32 = 4.0;

/// The x of the main line: the middle of Başla.
fn main_x(layout: &Layout) -> Option<f32> {
    layout.boxes.first().map(|b| b.x + b.w / 2.0)
}

/// The heights where the diagram can be cut, top to bottom.
pub fn cuts(layout: &Layout) -> Vec<f32> {
    let Some(x) = main_x(layout) else {
        return Vec::new();
    };
    // Heights that something other than the main line is drawn at.
    let mut taken: Vec<(f32, f32)> = Vec::new();
    for b in &layout.boxes {
        taken.push((b.y, b.y + b.h));
    }
    for n in &layout.notes {
        taken.push((n.y, n.y + n.h));
        taken.push((n.link[0].1.min(n.link[1].1), n.link[0].1.max(n.link[1].1)));
    }
    for l in &layout.labels {
        taken.push((l.y, l.y + 18.0));
    }
    for &(_, y) in &layout.dots {
        taken.push((y - 4.0, y + 4.0));
    }
    // Pieces of the main line, the only thing a cut may go through.
    let mut main: Vec<(f32, f32)> = Vec::new();
    for w in &layout.wires {
        for pair in w.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (top, bottom) = (a.1.min(b.1), a.1.max(b.1));
            if (a.0 - b.0).abs() < 0.01 && (a.0 - x).abs() < 0.5 {
                main.push((top, bottom));
            } else {
                taken.push((top - 1.0, bottom + 1.0));
            }
        }
    }
    taken.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The free gaps between what is taken.
    let mut found = Vec::new();
    let mut free_from = MARGIN;
    let mut gaps = Vec::new();
    for (top, bottom) in taken {
        if top > free_from {
            gaps.push((free_from, top));
        }
        free_from = free_from.max(bottom);
    }
    for (top, bottom) in gaps {
        if bottom - top < 2.0 * CLEAR {
            continue;
        }
        let y = ((top + bottom) / 2.0).round();
        if main.iter().any(|&(t, b)| t < y - CLEAR && b > y + CLEAR) {
            found.push(y);
        }
    }
    found
}

/// The height of the page that shows `top..bottom` of the diagram.
fn page_height(layout: &Layout, top: f32, bottom: f32) -> f32 {
    let above = if top == 0.0 {
        0.0
    } else {
        MARGIN + CIRCLE_ROOM
    };
    let below = if bottom >= layout.height {
        0.0
    } else {
        CIRCLE_ROOM + MARGIN
    };
    above + (bottom - top) + below
}

/// Cuts the diagram into pages no taller than `first` for the first page
/// and `rest` for the others (in the diagram's own units), where it can. A
/// part with no cut in it stays whole even if it is taller. One page when
/// the diagram fits.
pub fn split(layout: &Layout, first: f32, rest: f32) -> Vec<Layout> {
    if layout.height <= first {
        return vec![layout.clone()];
    }
    let whole = || vec![layout.clone()];
    let cuts = cuts(layout);
    let mut ranges = Vec::new();
    let mut top = 0.0;
    loop {
        let height = if top == 0.0 { first } else { rest };
        if page_height(layout, top, layout.height) <= height {
            ranges.push((top, layout.height));
            break;
        }
        let later = cuts.iter().copied().filter(|&c| c > top);
        let fitting = later
            .clone()
            .filter(|&c| page_height(layout, top, c) <= height)
            .reduce(f32::max);
        // With no cut that fits, the page holds the next whole part and is
        // drawn smaller; it then also takes what follows while that keeps
        // it about as tall, so no tiny page is left at the end.
        let fallback = later.clone().reduce(f32::min).map(|first| {
            let bound = page_height(layout, top, first) * 1.15;
            if page_height(layout, top, layout.height) <= bound {
                layout.height
            } else {
                later
                    .filter(|&c| page_height(layout, top, c) <= bound)
                    .fold(first, f32::max)
            }
        });
        match fitting.or(fallback) {
            Some(cut) if cut >= layout.height => {
                ranges.push((top, layout.height));
                break;
            }
            Some(cut) => {
                ranges.push((top, cut));
                top = cut;
            }
            None => {
                ranges.push((top, layout.height));
                break;
            }
        }
    }
    // A very short page joins its neighbor when that page grows only a
    // little: one page less, and no page with only Bitir on it.
    let height = first.min(rest);
    let mut i = 0;
    while ranges.len() > 1 && i < ranges.len() {
        let (top, bottom) = ranges[i];
        if page_height(layout, top, bottom) >= height * 0.3 {
            i += 1;
            continue;
        }
        let joined = [i.checked_sub(1), (i + 1 < ranges.len()).then_some(i + 1)]
            .into_iter()
            .flatten()
            .map(|j| {
                let (a, b) = (ranges[i.min(j)].0, ranges[i.max(j)].1);
                let bound = height.max(page_height(layout, ranges[j].0, ranges[j].1)) * 1.15;
                (j, a, b, page_height(layout, a, b), bound)
            })
            .filter(|&(.., h, bound)| h <= bound)
            .min_by(|x, y| x.3.total_cmp(&y.3));
        match joined {
            Some((j, a, b, ..)) => {
                let keep = i.min(j);
                ranges[keep] = (a, b);
                ranges.remove(i.max(j));
                i = 0;
            }
            None => i += 1,
        }
    }
    if ranges.len() == 1 {
        return whole();
    }
    let x = main_x(layout).unwrap_or(layout.width / 2.0);
    ranges
        .iter()
        .enumerate()
        .map(|(i, &(top, bottom))| page(layout, x, top, bottom, i))
        .collect()
}

/// The part `top..bottom` as a layout of its own, with its circles.
fn page(layout: &Layout, x: f32, top: f32, bottom: f32, index: usize) -> Layout {
    let first = top == 0.0;
    let last = bottom >= layout.height;
    let shift = if first {
        0.0
    } else {
        MARGIN + CIRCLE_ROOM - top
    };
    let inside = |y: f32| y >= top - 0.5 && y < bottom;
    let mut out = Layout {
        width: layout.width,
        height: page_height(layout, top, bottom),
        ..Layout::default()
    };
    for b in layout.boxes.iter().filter(|b| inside(b.y)) {
        let mut b = b.clone();
        b.y += shift;
        out.boxes.push(b);
    }
    for n in layout.notes.iter().filter(|n| inside(n.y)) {
        let mut n = n.clone();
        n.y += shift;
        for p in &mut n.link {
            p.1 += shift;
        }
        out.notes.push(n);
    }
    for l in layout.labels.iter().filter(|l| inside(l.y)) {
        let mut l = l.clone();
        l.y += shift;
        out.labels.push(l);
    }
    for &(dx, dy) in layout.dots.iter().filter(|d| inside(d.1)) {
        out.dots.push((dx, dy + shift));
    }
    for w in &layout.wires {
        for mut piece in clip(w, top, bottom) {
            for p in &mut piece.points {
                p.1 += shift;
            }
            out.wires.push(piece);
        }
    }
    if !first {
        out.connectors.push(Connector {
            x,
            y: MARGIN + CONNECTOR_RADIUS,
            number: index,
        });
    }
    if !last {
        out.connectors.push(Connector {
            x,
            y: bottom + shift + CONNECTOR_RADIUS,
            number: index + 1,
        });
    }
    out
}

/// The parts of a line between `top` and `bottom`. Only vertical pieces
/// cross a cut, so only they are shortened.
fn clip(wire: &Wire, top: f32, bottom: f32) -> Vec<Wire> {
    let mut pieces: Vec<Wire> = Vec::new();
    let mut current: Vec<(f32, f32)> = Vec::new();
    let last = wire.points.len().saturating_sub(1);
    let mut ends_inside = false;
    for (i, pair) in wire.points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let (lo, hi) = (a.1.min(b.1), a.1.max(b.1));
        let kept = if (a.1 - b.1).abs() < 0.01 {
            (a.1 >= top && a.1 <= bottom).then_some((a, b))
        } else if hi <= top || lo >= bottom {
            None
        } else {
            let clamp = |p: (f32, f32)| (p.0, p.1.clamp(top, bottom));
            Some((clamp(a), clamp(b)))
        };
        match kept {
            Some((ka, kb)) => {
                if current.last() != Some(&ka) {
                    if current.len() >= 2 {
                        pieces.push(Wire {
                            points: std::mem::take(&mut current),
                            arrow: false,
                        });
                    }
                    current.clear();
                    current.push(ka);
                }
                current.push(kb);
                ends_inside = i + 1 == last && kb == b;
            }
            None => {
                if current.len() >= 2 {
                    pieces.push(Wire {
                        points: std::mem::take(&mut current),
                        arrow: false,
                    });
                }
                current.clear();
                ends_inside = false;
            }
        }
    }
    if current.len() >= 2 {
        pieces.push(Wire {
            points: current,
            arrow: wire.arrow && ends_inside,
        });
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::chart;
    use crate::layout::{Metrics, Words, layout};

    fn laid(source: &str) -> Layout {
        layout(
            &chart(source).diagrams[0],
            Words::Turkish,
            Metrics::default(),
        )
    }

    #[test]
    fn a_short_diagram_is_one_page() {
        let l = laid("a = 1\nprint(a)\n");
        assert_eq!(split(&l, 2000.0, 2000.0), [l]);
    }

    #[test]
    fn a_cut_is_never_inside_a_loop_or_a_branch() {
        let l = laid(
            "n = 3\nfor i in range(n):\n    print(i)\n    print(i * 2)\nif n > 2:\n    print('b')\nprint('son')\n",
        );
        let cuts = cuts(&l);
        assert!(!cuts.is_empty());
        // The loop runs from its head to its way out, two short lines
        // under its last step.
        let head = &l.boxes[2];
        let body = &l.boxes[4];
        let loop_end = body.y + body.h + 28.0;
        // The branch runs from its question to where its lines meet.
        let question = &l.boxes[5];
        let branch_end = l.boxes[6].y + l.boxes[6].h + 14.0;
        for c in &cuts {
            assert!(
                !(*c > head.y - 22.0 && *c < loop_end),
                "cut at {c} inside the loop"
            );
            assert!(
                !(*c > question.y && *c < branch_end),
                "cut at {c} inside the branch"
            );
        }
    }

    #[test]
    fn the_pages_hold_every_symbol_once_with_matching_circles() {
        let code: String = (0..40).map(|i| format!("print({i})\n")).collect();
        let l = laid(&code);
        let pages = split(&l, 500.0, 500.0);
        assert!(pages.len() >= 4, "{} pages", pages.len());
        let mut nodes: Vec<usize> = pages
            .iter()
            .flat_map(|p| p.boxes.iter().map(|b| b.node))
            .collect();
        nodes.sort();
        assert_eq!(nodes, (0..l.boxes.len()).collect::<Vec<_>>());
        for (i, page) in pages.iter().enumerate() {
            assert!(page.height <= 500.0, "page {i}: {}", page.height);
            let numbers: Vec<usize> = page.connectors.iter().map(|c| c.number).collect();
            let expected: Vec<usize> = match i {
                0 => vec![1],
                _ if i + 1 == pages.len() => vec![i],
                _ => vec![i, i + 1],
            };
            assert_eq!(numbers, expected, "page {i}");
            // The main line reaches the circles.
            for c in &page.connectors {
                let touching = page.wires.iter().any(|w| {
                    w.points.iter().any(|p| {
                        (p.0 - c.x).abs() < 0.5 && (p.1 - c.y).abs() <= CONNECTOR_RADIUS + 0.5
                    })
                });
                assert!(touching, "page {i}: circle {} is not on the line", c.number);
            }
        }
    }
}
