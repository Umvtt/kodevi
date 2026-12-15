//! A small picture of a flowchart that fits the space it gets: the
//! thumbnails in the example gallery, and the preview beside the code in
//! Kod mode, which follows the cursor and moves it on a click.

use std::cell::Cell;

use iced::widget::canvas::{self, Cache, Canvas, Frame, Geometry, Path, Stroke, Text};
use iced::widget::text;
use iced::{Element, Length, Pixels, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use kodevi_akis::chart::Diagram;
use kodevi_akis::layout::{Layout, NodeBox};
use kodevi_theme::ThemeKind;

use super::flow::{TEXT_SIZE, paint_shape};
use crate::app::Message;
use crate::fonts;
use crate::style::{self, color};

/// Below this scale the words in the symbols are too small to read and are
/// left out: the shapes alone show how the program goes.
const TEXT_FROM: f32 = 0.55;

pub struct MiniChart<'a> {
    diagram: &'a Diagram,
    layout: &'a Layout,
    theme: ThemeKind,
    /// The symbol drawn with an outline (the one under the cursor).
    highlight: Option<usize>,
    /// Fit the width only and keep the highlighted symbol in the middle,
    /// instead of fitting the whole diagram.
    follow: bool,
    /// Clicking a symbol sends this with the symbol's first code line.
    on_click: Option<fn(usize) -> Message>,
    /// Changes whenever the picture must be drawn again (text revision,
    /// highlight); the picture is kept while it stays the same.
    key: u64,
}

impl<'a> MiniChart<'a> {
    pub fn new(diagram: &'a Diagram, layout: &'a Layout, theme: ThemeKind) -> Self {
        Self {
            diagram,
            layout,
            theme,
            highlight: None,
            follow: false,
            on_click: None,
            key: 0,
        }
    }

    /// Outlines this symbol and keeps it in view.
    pub fn following(mut self, highlight: Option<usize>, key: u64) -> Self {
        self.highlight = highlight;
        self.follow = true;
        self.key = key;
        self
    }

    pub fn on_click(mut self, message: fn(usize) -> Message) -> Self {
        self.on_click = Some(message);
        self
    }

    pub fn view(self, width: Length, height: Length) -> Element<'a, Message> {
        Canvas::new(self).width(width).height(height).into()
    }

    /// Scale and offset for these bounds.
    fn place(&self, bounds: Size) -> (f32, Vector) {
        if self.follow {
            follow(self.layout, bounds, self.highlight_box())
        } else {
            fit(self.layout, bounds)
        }
    }

    fn highlight_box(&self) -> Option<&NodeBox> {
        let node = self.highlight?;
        self.layout.boxes.iter().find(|b| b.node == node)
    }

    /// The symbol (node index) under a point of the canvas.
    fn node_at(&self, bounds: Size, point: Point) -> Option<usize> {
        let (z, offset) = self.place(bounds);
        let x = (point.x - offset.x) / z;
        let y = (point.y - offset.y) / z;
        self.layout
            .boxes
            .iter()
            .find(|b| b.contains(x, y))
            .map(|b| b.node)
    }

    /// The first code line of the symbol under a point, if it has one.
    fn line_at(&self, bounds: Size, point: Point) -> Option<usize> {
        let node = self.diagram.nodes.get(self.node_at(bounds, point)?)?;
        Some(node.target.as_ref()?.first)
    }
}

/// The scale (never above 1) and offset that put the whole layout in the
/// middle of `bounds`.
pub fn fit(layout: &Layout, bounds: Size) -> (f32, Vector) {
    if layout.width <= 0.0 || layout.height <= 0.0 {
        return (1.0, Vector::ZERO);
    }
    let zoom = (bounds.width / layout.width)
        .min(bounds.height / layout.height)
        .min(1.0);
    let offset = Vector::new(
        (bounds.width - layout.width * zoom) / 2.0,
        (bounds.height - layout.height * zoom) / 2.0,
    );
    (zoom, offset)
}

/// Space kept around a followed diagram.
const FOLLOW_PAD: f32 = 10.0;

/// Followed diagrams are never drawn smaller than this, so their words stay
/// readable; a wider diagram is cut at the sides around the highlight.
const FOLLOW_MIN_ZOOM: f32 = 0.6;

/// The scale that fits the width (between [`FOLLOW_MIN_ZOOM`] and 1), and
/// the offset that puts `center` (or the top, without one) in the middle
/// without leaving empty space beyond the diagram's edges.
pub fn follow(layout: &Layout, bounds: Size, center: Option<&NodeBox>) -> (f32, Vector) {
    if layout.width <= 0.0 || layout.height <= 0.0 {
        return (1.0, Vector::ZERO);
    }
    let zoom = ((bounds.width - 2.0 * FOLLOW_PAD) / layout.width).clamp(FOLLOW_MIN_ZOOM, 1.0);
    let axis = |room: f32, size: f32, middle: Option<f32>, centered: bool| {
        let size = size * zoom;
        if size + 2.0 * FOLLOW_PAD <= room {
            if centered {
                (room - size) / 2.0
            } else {
                FOLLOW_PAD
            }
        } else {
            let wanted = middle.map_or(FOLLOW_PAD, |m| room / 2.0 - m * zoom);
            wanted.clamp(room - size - FOLLOW_PAD, FOLLOW_PAD)
        }
    };
    let x = axis(
        bounds.width,
        layout.width,
        center.map(|b| b.x + b.w / 2.0),
        true,
    );
    let y = axis(
        bounds.height,
        layout.height,
        center.map(|b| b.y + b.h / 2.0),
        false,
    );
    (zoom, Vector::new(x, y))
}

/// The picture is drawn once and kept until the theme or the key changes
/// (the canvas cache already starts again when its size changes).
#[derive(Default)]
pub struct State {
    cache: Cache,
    drawn: Cell<Option<(ThemeKind, u64)>>,
}

impl canvas::Program<Message> for MiniChart<'_> {
    type State = State;

    fn draw(
        &self,
        state: &State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        if state.drawn.get() != Some((self.theme, self.key)) {
            state.cache.clear();
            state.drawn.set(Some((self.theme, self.key)));
        }
        vec![
            state
                .cache
                .draw(renderer, bounds.size(), |frame| self.paint(frame, bounds)),
        ]
    }

    fn update(
        &self,
        _: &mut State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let on_click = self.on_click?;
        let iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return None;
        };
        let point = cursor.position_in(bounds)?;
        let line = self.line_at(bounds.size(), point)?;
        Some(canvas::Action::publish(on_click(line)).and_capture())
    }

    fn mouse_interaction(
        &self,
        _: &State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        match cursor.position_in(bounds) {
            Some(point)
                if self.on_click.is_some() && self.line_at(bounds.size(), point).is_some() =>
            {
                mouse::Interaction::Pointer
            }
            _ => mouse::Interaction::default(),
        }
    }
}

impl MiniChart<'_> {
    fn paint(&self, frame: &mut Frame, bounds: Rectangle) {
        let p = style::palette(self.theme);
        let (z, offset) = self.place(bounds.size());
        let at = |x: f32, y: f32| Point::new(offset.x + x * z, offset.y + y * z);
        let wire = Stroke::default()
            .with_color(color(p.muted_text))
            .with_width((1.5 * z).max(1.0));
        for line in &self.layout.wires {
            if line.points.len() < 2 {
                continue;
            }
            let path = Path::new(|b| {
                b.move_to(at(line.points[0].0, line.points[0].1));
                for &(x, y) in &line.points[1..] {
                    b.line_to(at(x, y));
                }
            });
            frame.stroke(&path, wire);
        }
        for b in &self.layout.boxes {
            let Some(node) = self.diagram.nodes.get(b.node) else {
                continue;
            };
            let r = Rectangle::new(at(b.x, b.y), Size::new(b.w * z, b.h * z));
            if self.highlight == Some(b.node) {
                // A frame around the cursor's symbol, apart from the
                // symbol's own colour (a loop is already drawn in red).
                let pad = 5.0;
                let around = Path::rounded_rectangle(
                    Point::new(r.x - pad, r.y - pad),
                    Size::new(r.width + 2.0 * pad, r.height + 2.0 * pad),
                    4.0.into(),
                );
                frame.fill(
                    &around,
                    iced::Color {
                        a: 0.16,
                        ..color(p.accent)
                    },
                );
                frame.stroke(
                    &around,
                    Stroke::default()
                        .with_color(color(p.accent))
                        .with_width(2.0),
                );
            }
            paint_shape(frame, p, node.shape, r, z, None);
            if z < TEXT_FROM {
                continue;
            }
            let line_h = 18.0 * z;
            let total = b.lines.len() as f32 * line_h;
            let mut y = r.y + r.height / 2.0 - total / 2.0 + line_h / 2.0;
            for line in &b.lines {
                // Text is not cut at the canvas edge: a line that would
                // stick out (over the bottom panel) is left out.
                if y - line_h / 2.0 < 0.0 || y + line_h / 2.0 > bounds.height {
                    y += line_h;
                    continue;
                }
                frame.fill_text(Text {
                    content: line.clone(),
                    position: Point::new(r.x + r.width / 2.0, y),
                    color: color(p.text),
                    size: Pixels(TEXT_SIZE * z),
                    font: fonts::CODE,
                    align_x: text::Alignment::Center,
                    align_y: iced::alignment::Vertical::Center,
                    shaping: text::Shaping::Advanced,
                    ..Text::default()
                });
                y += line_h;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_followed_diagram_keeps_its_highlight_in_view_and_readable() {
        let layout = Layout {
            width: 600.0,
            height: 2000.0,
            ..Layout::default()
        };
        let target = NodeBox {
            node: 3,
            x: 400.0,
            y: 1500.0,
            w: 100.0,
            h: 40.0,
            lines: Vec::new(),
            note: Vec::new(),
        };
        let bounds = Size::new(260.0, 400.0);
        let (zoom, offset) = follow(&layout, bounds, Some(&target));
        assert!(zoom >= FOLLOW_MIN_ZOOM, "{zoom}");
        let (cx, cy) = target.center();
        let (x, y) = (offset.x + cx * zoom, offset.y + cy * zoom);
        assert!((0.0..=bounds.width).contains(&x), "{x}");
        assert!((y - bounds.height / 2.0).abs() < 1.0, "{y}");
        // Without a highlight it starts at the top.
        let (_, offset) = follow(&layout, bounds, None);
        assert_eq!(offset.y, FOLLOW_PAD);
        // A small diagram is not enlarged and sits at the top, centred.
        let small = Layout {
            width: 100.0,
            height: 100.0,
            ..Layout::default()
        };
        let (zoom, offset) = follow(&small, bounds, Some(&target));
        assert_eq!(zoom, 1.0);
        assert_eq!(offset, Vector::new(80.0, FOLLOW_PAD));
    }

    #[test]
    fn a_click_on_a_symbol_gives_its_code_line() {
        use kodevi_akis::layout::{Metrics, Words, layout};

        let chart = kodevi_akis::chart::chart("x = 1\nif x > 0:\n    print(x)\n");
        let diagram = &chart.diagrams[0];
        let placed = layout(diagram, Words::Turkish, Metrics::default());
        let print = diagram
            .nodes
            .iter()
            .position(|n| n.python == "print(x)")
            .unwrap();
        let mini = MiniChart::new(diagram, &placed, ThemeKind::Gece).following(Some(print), 1);
        let bounds = Size::new(260.0, 300.0);
        let (zoom, offset) = mini.place(bounds);
        let b = placed.boxes.iter().find(|b| b.node == print).unwrap();
        let (cx, cy) = b.center();
        let point = Point::new(offset.x + cx * zoom, offset.y + cy * zoom);
        assert_eq!(mini.line_at(bounds, point), Some(2));
        assert_eq!(mini.line_at(bounds, Point::new(1.0, 1.0)), None);
    }

    #[test]
    fn a_layout_fits_inside_and_is_never_made_larger() {
        let layout = Layout {
            width: 400.0,
            height: 1000.0,
            ..Layout::default()
        };
        let (zoom, offset) = fit(&layout, Size::new(100.0, 100.0));
        assert!((zoom - 0.1).abs() < 1e-6);
        assert!((offset.x - 30.0).abs() < 1e-4 && offset.y.abs() < 1e-4);
        let (zoom, _) = fit(&layout, Size::new(4000.0, 4000.0));
        assert_eq!(zoom, 1.0);
    }
}
