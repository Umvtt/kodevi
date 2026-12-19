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

fn software_renderer() -> Result<iced::Renderer, String> {
    load_fonts();
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        fonts::UI,
        iced::Pixels(crate::style::metrics().ui_font_size),
        Some("tiny-skia"),
    ))
    .ok_or_else(crate::internal_problem)
}

/// Renders a screen with the software renderer.
pub fn render(request: SnapshotRequest) -> Result<Picture, String> {
    let mut app = Kodevi::for_screen(request.theme, request.screen);
    let size = Size::new(request.width as f32, request.height as f32);
    settle(&mut app, size)?;
    let theme = app.theme();
    let background = theme.palette().background;
    draw(app.view(), &theme, size, request.scale, background)
}

/// One layout pass before the picture, as the real window has before the
/// student sees it: the editor reports its size, so what depends on it
/// (the error card's room) is placed as in use.
fn settle(app: &mut Kodevi, size: Size) -> Result<(), String> {
    let mut renderer = software_renderer()?;
    let mut messages = Vec::new();
    {
        let mut ui = UserInterface::build(app.view(), size, Cache::default(), &mut renderer);
        let _ = ui.update(
            &[Event::Window(iced::window::Event::RedrawRequested(
                Instant::now(),
            ))],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut iced::advanced::clipboard::Null,
            &mut messages,
        );
    }
    // Only the editor's and the flowchart's size: a hover or a click in this pass would undo
    // what the screen set up. Learning the size also clears the Rehber card
    // under the mouse and moves the code to the cursor, so the card and
    // the screen's own scroll are put back.
    let hover = app.hover;
    let scrolls: Vec<iced::Vector> = app.documents.iter().map(|d| d.scroll).collect();
    for message in messages {
        if matches!(
            message,
            crate::app::Message::Editor(_, crate::code_view::Action::Resize(_))
                | crate::app::Message::Flow(crate::flow::FlowMessage::Resized(_))
        ) {
            let _ = app.update(message);
        }
    }
    app.hover = hover;
    for (doc, scroll) in app.documents.iter_mut().zip(scrolls) {
        doc.scroll = scroll;
    }
    Ok(())
}

/// Draws any element with the software renderer: a screen for a snapshot,
/// or a flowchart for export. `size` is logical; the picture is `scale`
/// times larger.
pub(crate) fn draw(
    element: iced::Element<'_, crate::app::Message>,
    theme: &iced::Theme,
    size: Size,
    scale: f32,
    background: iced::Color,
) -> Result<Picture, String> {
    let mut renderer = software_renderer()?;
    let mut ui = UserInterface::build(element, size, Cache::default(), &mut renderer);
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
        theme,
        &Style {
            text_color: theme.palette().text,
        },
        mouse::Cursor::Unavailable,
    );

    let width = (size.width * scale).round() as u32;
    let height = (size.height * scale).round() as u32;
    let rgba = renderer.screenshot(Size::new(width, height), scale, background);
    Ok(Picture {
        width,
        height,
        rgba,
    })
}

/// The renderer's colours are premultiplied by their alpha; PNG wants
/// them straight, or the soft edges of a see-through picture turn dark.
fn straight_alpha(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[r, g, b, a]| {
            let straight = |c: u8| match a {
                0 | 255 => c,
                a => ((u16::from(c) * 255 + u16::from(a) / 2) / u16::from(a)).min(255) as u8,
            };
            [straight(r), straight(g), straight(b), a]
        })
        .collect()
}

impl Picture {
    /// Saves the picture as a PNG file.
    pub fn save_png(&self, path: &Path) -> Result<(), String> {
        let bytes = self.png(true)?;
        std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The picture as PNG bytes, with or without its alpha channel. Pictures
    /// drawn on an opaque background lose nothing without it.
    pub fn png(&self, alpha: bool) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.width, self.height);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer;
        if alpha {
            encoder.set_color(png::ColorType::Rgba);
            writer = encoder
                .write_header()
                .map_err(|_| crate::internal_problem())?;
            writer
                .write_image_data(&straight_alpha(&self.rgba))
                .map_err(|_| crate::internal_problem())?;
        } else {
            encoder.set_color(png::ColorType::Rgb);
            let rgb: Vec<u8> = self
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|&[r, g, b, _]| [r, g, b])
                .collect();
            writer = encoder
                .write_header()
                .map_err(|_| crate::internal_problem())?;
            writer
                .write_image_data(&rgb)
                .map_err(|_| crate::internal_problem())?;
        }
        writer.finish().map_err(|_| crate::internal_problem())?;
        Ok(bytes)
    }
}

/// Drives the whole app without a window: events go through the real widget
/// tree, and the messages they produce go through `Kodevi::update`, as in
/// the running program.
#[cfg(test)]
pub(crate) mod simulator {
    use iced::keyboard::{self, Key, Location, key};
    use iced::{Event, Point, Size, mouse};
    use iced_runtime::user_interface::{Cache, UserInterface};

    use crate::app::Kodevi;

    #[derive(Default)]
    pub struct TestClipboard(pub Option<String>);

    impl iced::advanced::Clipboard for TestClipboard {
        fn read(&self, _kind: iced::advanced::clipboard::Kind) -> Option<String> {
            self.0.clone()
        }

        fn write(&mut self, _kind: iced::advanced::clipboard::Kind, contents: String) {
            self.0 = Some(contents);
        }
    }

    pub struct Simulator {
        pub app: Kodevi,
        pub clipboard: TestClipboard,
        renderer: iced::Renderer,
        cache: Cache,
        size: Size,
        cursor: mouse::Cursor,
    }

    impl Simulator {
        pub fn new(app: Kodevi) -> Self {
            let mut sim = Self {
                app,
                clipboard: TestClipboard::default(),
                renderer: super::software_renderer().expect("renderer"),
                cache: Cache::default(),
                size: Size::new(1366.0, 768.0),
                cursor: mouse::Cursor::Unavailable,
            };
            sim.send(Event::Window(iced::window::Event::RedrawRequested(
                std::time::Instant::now(),
            )));
            sim
        }

        /// Sends one event and applies every message it caused (and the
        /// messages those caused) until the app is quiet.
        pub fn send(&mut self, event: Event) {
            let mut events = vec![event];
            for _ in 0..4 {
                let mut ui = UserInterface::build(
                    self.app.view(),
                    self.size,
                    std::mem::take(&mut self.cache),
                    &mut self.renderer,
                );
                let mut messages = Vec::new();
                let (_, statuses) = ui.update(
                    &events,
                    self.cursor,
                    &mut self.renderer,
                    &mut self.clipboard,
                    &mut messages,
                );
                self.cache = ui.into_cache();
                // Keys no widget used go to the app's shortcuts, as the
                // keyboard subscription does in the running program.
                for (event, status) in events.iter().zip(statuses) {
                    let Event::Keyboard(key_event) = event else {
                        continue;
                    };
                    if let Some(message) = crate::app::escape(key_event) {
                        messages.push(message);
                    } else if self.app.palette.is_some()
                        && let Some(message) = crate::app::palette_key(key_event)
                    {
                        messages.push(message);
                    } else if status == iced::event::Status::Ignored
                        && let Some(message) = crate::app::shortcut(key_event.clone())
                    {
                        messages.push(message);
                    }
                }
                if messages.is_empty() {
                    return;
                }
                for message in messages {
                    self.apply(message);
                }
                events = vec![Event::Window(iced::window::Event::RedrawRequested(
                    std::time::Instant::now(),
                ))];
            }
        }

        /// Runs a message through the app, then the widget operations (such
        /// as moving the focus) and messages its task produces.
        pub fn apply(&mut self, message: crate::app::Message) {
            use iced::futures::StreamExt;
            use iced_runtime::Action;

            let task = self.app.update(message);
            let Some(stream) = iced_runtime::task::into_stream(task) else {
                return;
            };
            for action in iced::futures::executor::block_on(stream.collect::<Vec<_>>()) {
                match action {
                    Action::Output(message) => self.apply(message),
                    Action::Widget(mut operation) => {
                        // An operation can come in steps (focus_next first
                        // counts the fields), as the running program runs it.
                        loop {
                            let mut ui = UserInterface::build(
                                self.app.view(),
                                self.size,
                                std::mem::take(&mut self.cache),
                                &mut self.renderer,
                            );
                            ui.operate(&self.renderer, operation.as_mut());
                            self.cache = ui.into_cache();
                            match operation.finish() {
                                iced::advanced::widget::operation::Outcome::Chain(next) => {
                                    operation = next;
                                }
                                _ => break,
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        pub fn click(&mut self, x: f32, y: f32) {
            self.cursor = mouse::Cursor::Available(Point::new(x, y));
            self.send(Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(x, y),
            }));
            self.send(Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            )));
            self.send(Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left,
            )));
        }

        pub fn key(&mut self, key: Key, modifiers: keyboard::Modifiers, text: Option<&str>) {
            self.send(Event::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                location: Location::Standard,
                modifiers,
                text: text.map(Into::into),
                repeat: false,
            }));
        }

        /// Types text the way a keyboard sends it: one key press per character.
        pub fn type_text(&mut self, text: &str) {
            for c in text.chars() {
                let s = c.to_string();
                if c == '\n' {
                    self.key(
                        Key::Named(key::Named::Enter),
                        keyboard::Modifiers::empty(),
                        None,
                    );
                } else {
                    self.key(
                        Key::Character(s.as_str().into()),
                        keyboard::Modifiers::empty(),
                        Some(&s),
                    );
                }
            }
        }

        pub fn ctrl(&mut self, letter: &str) {
            self.key(
                Key::Character(letter.into()),
                keyboard::Modifiers::CTRL,
                None,
            );
        }

        /// Presses Ctrl+Shift+A, the Akış ⇄ Kod switch, until Kod mode is on.
        /// The app starts in Akış mode, where there is no code editor to type
        /// into.
        pub fn kod_modu(&mut self) {
            if self.app.mode != crate::flow::Mode::Kod {
                self.key(
                    Key::Character("a".into()),
                    keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
                    None,
                );
            }
            assert_eq!(self.app.mode, crate::flow::Mode::Kod, "Ctrl+Shift+A");
        }
    }
}
