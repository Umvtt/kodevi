//! A small, read-only picture of a flowchart that fits the space it gets:
//! the thumbnails in the example gallery.

use std::cell::Cell;

use iced::widget::canvas::{self, Cache, Canvas, Frame, Geometry, Path, Stroke, Text};
use iced::widget::text;
use iced::{Element, Length, Pixels, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use kodevi_akis::chart::Diagram;
use kodevi_akis::layout::Layout;
use kodevi_theme::ThemeKind;

use super::flow::{TEXT_SIZE, paint_shape};
use crate::app::Message;
use crate::fonts;
use crate::style::{self, color};

/// Below this scale the words in the symbols are too small to read and are
/// left out: the shapes alone show how the program goes.
const TEXT_FROM: f32 = 0.55;

pub struct MiniChart<'a> {
    pub diagram: &'a Diagram,
    pub layout: &'a Layout,
    pub theme: ThemeKind,
}

impl<'a> MiniChart<'a> {
    pub fn view(self, width: Length, height: Length) -> Element<'a, Message> {
        Canvas::new(self).width(width).height(height).into()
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

/// The picture is drawn once and kept until the theme changes (the
/// canvas cache already starts again when its size changes).
#[derive(Default)]
pub struct State {
    cache: Cache,
    theme: Cell<Option<ThemeKind>>,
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
        if state.theme.get() != Some(self.theme) {
            state.cache.clear();
            state.theme.set(Some(self.theme));
        }
        vec![
            state
                .cache
                .draw(renderer, bounds.size(), |frame| self.paint(frame, bounds)),
        ]
    }
}

impl MiniChart<'_> {
    fn paint(&self, frame: &mut Frame, bounds: Rectangle) {
        let p = style::palette(self.theme);
        let (z, offset) = fit(self.layout, bounds.size());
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
            paint_shape(frame, p, node.shape, r, z, None);
            if z < TEXT_FROM {
                continue;
            }
            let line_h = 18.0 * z;
            let total = b.lines.len() as f32 * line_h;
            let mut y = r.y + r.height / 2.0 - total / 2.0 + line_h / 2.0;
            for line in &b.lines {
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
