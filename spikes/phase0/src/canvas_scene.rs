//! A flowchart-like canvas with 200 boxes, Turkish labels and orthogonal
//! arrows, drawn with a pan and zoom transform.

use iced::widget::canvas::{self, Frame, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

pub const BOX_COUNT: usize = 200;
const BOX_W: f32 = 160.0;
const BOX_H: f32 = 44.0;
const GAP_Y: f32 = 36.0;
const GAP_X: f32 = 220.0;
const PER_COLUMN: usize = 25;

#[derive(Debug, Clone, Copy)]
pub struct Flowchart {
    pub offset: Vector,
    pub zoom: f32,
}

impl Flowchart {
    pub fn new() -> Self {
        Self {
            offset: Vector::new(40.0, 40.0),
            zoom: 1.0,
        }
    }
}

const LABELS: [&str; 6] = [
    "Başla",
    "sayı = int(girdi)",
    "Çıktı: öğrenci",
    "ışık şiddeti ölç",
    "İşlem: ğüşıöç",
    "Karar: toplam > 10?",
];

fn box_origin(i: usize) -> Point {
    let col = i / PER_COLUMN;
    let row = i % PER_COLUMN;
    Point::new(col as f32 * GAP_X, row as f32 * (BOX_H + GAP_Y))
}

impl<Message> canvas::Program<Message> for Flowchart {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(self.offset);
        frame.scale(self.zoom);

        let line = Stroke::default()
            .with_width(1.5)
            .with_color(Color::from_rgb8(0xA1, 0xA7, 0xB3));
        let border = Stroke::default()
            .with_width(1.0)
            .with_color(Color::from_rgb8(0xE0, 0x67, 0x4A));
        let fill = Color::from_rgb8(0x23, 0x27, 0x30);

        for i in 0..BOX_COUNT {
            let origin = box_origin(i);
            let rect = Path::rounded_rectangle(origin, Size::new(BOX_W, BOX_H), 6.0.into());
            frame.fill(&rect, fill);
            frame.stroke(&rect, border);
            frame.fill_text(Text {
                content: LABELS[i % LABELS.len()].to_string(),
                position: Point::new(origin.x + 10.0, origin.y + 13.0),
                color: Color::from_rgb8(0xE7, 0xE9, 0xEE),
                size: 14.0.into(),
                ..Text::default()
            });

            // Orthogonal arrow to the next box (down, or over to the next column).
            if i + 1 < BOX_COUNT {
                let next = box_origin(i + 1);
                let from = Point::new(origin.x + BOX_W / 2.0, origin.y + BOX_H);
                let to = Point::new(next.x + BOX_W / 2.0, next.y);
                let path = Path::new(|b| {
                    b.move_to(from);
                    if (from.x - to.x).abs() < f32::EPSILON {
                        b.line_to(to);
                    } else {
                        let mid_y = from.y + GAP_Y / 2.0;
                        b.line_to(Point::new(from.x, mid_y));
                        b.line_to(Point::new(from.x + GAP_X / 2.0, mid_y));
                        b.line_to(Point::new(from.x + GAP_X / 2.0, to.y - GAP_Y / 2.0));
                        b.line_to(Point::new(to.x, to.y - GAP_Y / 2.0));
                        b.line_to(to);
                    }
                });
                frame.stroke(&path, line);
            }
        }
        vec![frame.into_geometry()]
    }
}
