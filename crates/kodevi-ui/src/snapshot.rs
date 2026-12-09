//! Renders a screen to pixels with the software renderer, without a window.
//!
//! Used by `kodevi --snapshot` and by the snapshot tests, so every screen can
//! be checked in every theme, size and scale on any machine, including CI.

use std::path::Path;
use std::sync::Once;
use std::time::Instant;

use iced::advanced::renderer::{Headless, Style};
use iced::{Event, Size, mouse};
use iced_runtime::user_interface::{Cache, UserInterface};
use kodevi_theme::ThemeKind;

use crate::app::{Kodevi, Screen};
use crate::fonts;

/// What to render.
#[derive(Debug, Clone, Copy)]
pub struct SnapshotRequest {
    pub screen: Screen,
    pub theme: ThemeKind,
    /// Logical size in pixels at 100 % scale, for example 1366×768.
    pub width: u32,
    pub height: u32,
    /// 1.0 for 100 %, 1.5 for 150 %.
    pub scale: f32,
}

/// A rendered picture in RGBA order.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

static LOAD_FONTS: Once = Once::new();

fn load_fonts() {
    LOAD_FONTS.call_once(|| {
        let mut system = iced_renderer::graphics::text::font_system()
            .write()
            .expect("the font system lock is never poisoned");
        for file in fonts::all_files() {
            system.load_font(file.into());
        }
    });
}

/// Renders a screen with the software renderer.
pub fn render(request: SnapshotRequest) -> Result<Picture, String> {
    load_fonts();
    let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        fonts::UI,
        iced::Pixels(crate::style::metrics().ui_font_size),
        Some("tiny-skia"),
    ))
    .ok_or("the software renderer could not start")?;

    let app = Kodevi::for_screen(request.theme, request.screen);
    let theme = app.theme();
    let size = Size::new(request.width as f32, request.height as f32);
    let mut ui = UserInterface::build(app.view(), size, Cache::default(), &mut renderer);
    let mut messages = Vec::new();
    let _ = ui.update(
        &[Event::Window(iced::window::Event::RedrawRequested(
            Instant::now(),
        ))],
        mouse::Cursor::Unavailable,
        &mut renderer,
        &mut iced::advanced::clipboard::Null,
        &mut messages,
    );
    ui.draw(
        &mut renderer,
        &theme,
        &Style {
            text_color: theme.palette().text,
        },
        mouse::Cursor::Unavailable,
    );

    let width = (size.width * request.scale).round() as u32;
    let height = (size.height * request.scale).round() as u32;
    let rgba = renderer.screenshot(
        Size::new(width, height),
        request.scale,
        theme.palette().background,
    );
    Ok(Picture {
        width,
        height,
        rgba,
    })
}

impl Picture {
    /// Saves the picture as a PNG file.
    pub fn save_png(&self, path: &Path) -> Result<(), String> {
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(&self.rgba)
            .map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())
    }
}
