//! A tiny headless frame loop: build the UI, feed events, draw, rasterize.
//!
//! This is what a real frame costs on the software renderer (tiny-skia),
//! without a window. Times are measured around each step.

use std::time::{Duration, Instant};

use iced::advanced::renderer::{Headless, Style};
use iced::{Element, Event, Size, Theme, mouse};
use iced_runtime::user_interface::{Cache, UserInterface};

pub type Renderer = iced::Renderer;

pub struct Harness {
    pub renderer: Renderer,
    cache: Option<Cache>,
    pub size: Size,
    pub scale: f32,
}

/// Timing of one frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameTime {
    /// Building the widget tree, layout and event handling.
    pub ui: Duration,
    /// Turning the drawing into pixels.
    pub raster: Duration,
}

impl FrameTime {
    pub fn total(&self) -> Duration {
        self.ui + self.raster
    }
}

impl Harness {
    pub fn new(size: Size, scale: f32, backend: &str, default_font: iced::Font) -> Self {
        let renderer = iced::futures::executor::block_on(<Renderer as Headless>::new(
            default_font,
            iced::Pixels(13.0),
            Some(backend),
        ))
        .expect("create the headless renderer");
        Self {
            renderer,
            cache: Some(Cache::default()),
            size,
            scale,
        }
    }

    /// Runs one frame and returns the messages it produced, the timing and the pixels.
    pub fn frame<'a, M>(
        &mut self,
        view: impl Into<Element<'a, M, Theme, Renderer>>,
        events: &[Event],
        cursor: mouse::Cursor,
        theme: &Theme,
    ) -> (Vec<M>, FrameTime, Vec<u8>) {
        let start = Instant::now();
        let cache = self.cache.take().unwrap_or_default();
        let mut ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        let mut messages = Vec::new();
        let mut all_events = events.to_vec();
        all_events.push(Event::Window(iced::window::Event::RedrawRequested(
            Instant::now(),
        )));
        let _ = ui.update(
            &all_events,
            cursor,
            &mut self.renderer,
            &mut iced::advanced::clipboard::Null,
            &mut messages,
        );
        ui.draw(
            &mut self.renderer,
            theme,
            &Style {
                text_color: theme.palette().text,
            },
            cursor,
        );
        self.cache = Some(ui.into_cache());
        let ui_time = start.elapsed();

        let start = Instant::now();
        let physical = Size::new(
            (self.size.width * self.scale).round() as u32,
            (self.size.height * self.scale).round() as u32,
        );
        let pixels = self
            .renderer
            .screenshot(physical, self.scale, theme.palette().background);
        let raster = start.elapsed();
        (
            messages,
            FrameTime {
                ui: ui_time,
                raster,
            },
            pixels,
        )
    }

    /// Saves RGBA pixels as a PNG.
    pub fn save_png(&self, pixels: &[u8], path: &std::path::Path) {
        let width = (self.size.width * self.scale).round() as u32;
        let height = (self.size.height * self.scale).round() as u32;
        let file = std::fs::File::create(path).expect("create png");
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(pixels).expect("png data");
    }
}

/// Median and worst of a list of durations, in milliseconds.
pub fn summary(times: &[Duration]) -> (f64, f64) {
    let mut ms: Vec<f64> = times.iter().map(|d| d.as_secs_f64() * 1000.0).collect();
    ms.sort_by(f64::total_cmp);
    let median = ms[ms.len() / 2];
    let worst = *ms.last().unwrap_or(&0.0);
    (median, worst)
}

/// Resident memory of this process in MB (Linux only).
pub fn rss_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kb: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024.0)
}
