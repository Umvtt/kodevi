//! The code editor widget. It draws only the visible lines of a
//! [`Document`] and turns mouse and keyboard input into [`Action`]s; the app
//! applies them to the document's [`kodevi_editor::Editor`].
//!
//! The cursor does not blink: a blinking cursor needs a timer that wakes
//! the program twice a second, and Kodevi stays idle when nothing happens.

use iced::advanced::clipboard::{self, Clipboard};
use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse::click;
use iced::advanced::renderer::{self, Quad};
use iced::advanced::text::{self as core_text, Shaping, Text, Wrapping};
use iced::advanced::widget::operation::{Focusable, Operation};
use iced::advanced::widget::{Id, Tree, Widget, tree};
use iced::advanced::{Shell, mouse};
use iced::alignment;
use iced::keyboard::{self, Key, key};
use iced::{
    Border, Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Task, Theme,
    Vector,
};
use kodevi_editor::text::{column_at_visual, visual_width};
use kodevi_editor::{Motion, Position};
use kodevi_python::highlight::{TokenKind, highlight_line};
use kodevi_theme::Palette;

use crate::document::{CodeMetrics, Document};
use crate::fonts;
use crate::style::color;

/// What the student did in the code view.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// A click. `count` is 1, 2 or 3 (double-click selects a word,
    /// triple-click a line). `extend` is Shift, `add` is Alt.
    Click {
        at: usize,
        count: u8,
        extend: bool,
        add: bool,
    },
    /// The mouse moved with the button held.
    Drag(usize),
    /// Scroll by this many pixels.
    Scroll(Vector),
    /// Scroll so that this fraction (0 to 1) of the text is at the top.
    ScrollTo(f32),
    /// The view's size changed.
    Resize(Size),
    Command(Command),
    Type(String),
    Paste(String),
    /// Ctrl+X. The text is already on the clipboard.
    Cut,
    /// The mouse rested on the text ([`HOVER_DELAY`]): the character under
    /// it and where the mouse is in the window. `None` once it moves on.
    Hover(Option<(usize, Point)>),
}

impl Action {
    /// A key into the code: typing, pasting, cutting or a key command
    /// (arrows, Enter, Backspace…), not the mouse.
    pub fn is_edit(&self) -> bool {
        matches!(
            self,
            Action::Command(_) | Action::Type(_) | Action::Paste(_) | Action::Cut
        )
    }
}

/// How long the mouse rests on a word before its Rehber card shows.
pub const HOVER_DELAY: std::time::Duration = std::time::Duration::from_millis(600);

/// Editing commands bound to keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Move(Motion, bool),
    Newline,
    Backspace,
    Delete,
    DeleteWordBack,
    DeleteWordForward,
    Tab,
    Dedent,
    SelectAll,
    Undo,
    Redo,
    MoveLines(bool),
    DuplicateLines(bool),
    DeleteLines,
    ToggleComment,
    SelectNext,
    /// Ctrl+Space: open Kod önerileri at the cursor.
    Suggest,
    /// Esc with more than one cursor: keep only the main one.
    SingleCursor,
}

const SCROLLBAR: f32 = 10.0;
const WHEEL_LINES: f32 = 3.0;

pub struct CodeView<'a, Message> {
    doc: &'a Document,
    palette: &'a Palette,
    font_size: f32,
    /// False while a question box is open: keys must not reach the text.
    enabled: bool,
    /// Find matches to highlight, and the one that is selected.
    matches: &'a [std::ops::Range<usize>],
    /// The part of a line a crash came from, underlined.
    error: Option<std::ops::Range<usize>>,
    /// The line whose `input()` the running program waits on: lit, so the
    /// student sees which line asks.
    asking: Option<usize>,
    /// A faint line shown while the program is empty: what to do first.
    placeholder: Option<&'a str>,
    on_action: Box<dyn Fn(Action) -> Message + 'a>,
}

impl<'a, Message> CodeView<'a, Message> {
    pub fn new(
        doc: &'a Document,
        palette: &'a Palette,
        font_size: f32,
        on_action: impl Fn(Action) -> Message + 'a,
    ) -> Self {
        Self {
            doc,
            palette,
            font_size,
            enabled: true,
            matches: &[],
            error: None,
            asking: None,
            placeholder: None,
            on_action: Box::new(on_action),
        }
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn error(mut self, error: Option<std::ops::Range<usize>>) -> Self {
        self.error = error;
        self
    }

    pub fn asking(mut self, line: Option<usize>) -> Self {
        self.asking = line;
        self
    }

    pub fn matches(mut self, matches: &'a [std::ops::Range<usize>]) -> Self {
        self.matches = matches;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn metrics(&self) -> CodeMetrics {
        CodeMetrics::new(self.font_size)
    }

    /// Top-left of the text (line 0, column 0) on screen.
    fn origin(&self, bounds: Rectangle) -> Point {
        let m = self.metrics();
        Point::new(
            bounds.x + m.gutter(self.doc.editor.len_lines()) + m.padding - self.doc.scroll.x,
            bounds.y + m.padding - self.doc.scroll.y,
        )
    }

    /// The character position under a point.
    fn hit(&self, bounds: Rectangle, point: Point) -> usize {
        let m = self.metrics();
        let editor = &self.doc.editor;
        let origin = self.origin(bounds);
        let line = ((point.y - origin.y) / m.line_height).floor();
        if line < 0.0 {
            return 0;
        }
        let line = line as usize;
        if line >= editor.len_lines() {
            return editor.len_chars();
        }
        let goal = ((point.x - origin.x) / m.advance).round().max(0.0) as usize;
        let column = column_at_visual(editor.line(line).chars(), goal, editor.config.tab_width)
            .min(editor.line_len(line));
        editor.char_index(Position { line, column })
    }

    fn scrollbar(&self, bounds: Rectangle) -> Option<(Rectangle, Rectangle)> {
        let m = self.metrics();
        let text_height = self.doc.editor.len_lines() as f32 * m.line_height + m.padding;
        if text_height <= bounds.height {
            return None;
        }
        let content = text_height + bounds.height / 2.0;
        let track = Rectangle {
            x: bounds.x + bounds.width - SCROLLBAR,
            y: bounds.y,
            width: SCROLLBAR,
            height: bounds.height,
        };
        let height = (bounds.height / content * bounds.height).max(24.0);
        let y = bounds.y + self.doc.scroll.y / content * bounds.height;
        let thumb = Rectangle {
            x: track.x + 2.0,
            y: y.min(bounds.y + bounds.height - height),
            width: SCROLLBAR - 4.0,
            height,
        };
        Some((track, thumb))
    }
}

fn editor_id() -> Id {
    Id::new("kodevi-editor")
}

/// Gives the keyboard back to the code (after the find bar closes).
pub fn focus_editor<T>() -> Task<T> {
    iced::widget::operation::focus(editor_id())
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

#[derive(Default)]
struct State {
    focused: bool,
    dragging: bool,
    /// Dragging the scrollbar thumb; the offset of the grab inside the thumb.
    thumb_grab: Option<f32>,
    last_click: Option<mouse::Click>,
    last_size: Option<Size>,
    /// Where the mouse rests over the text, and since when.
    rest: Option<(Point, std::time::Instant)>,
    /// A [`Action::Hover`] was sent for the current rest.
    hover_sent: bool,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for CodeView<'_, Message>
where
    Renderer: core_text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            focused: true,
            ..State::default()
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State>();
        operation.focusable(Some(&editor_id()), layout.bounds(), state);
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        if state.last_size != Some(bounds.size()) {
            state.last_size = Some(bounds.size());
            shell.publish((self.on_action)(Action::Resize(bounds.size())));
        }
        match event {
            Event::Window(iced::window::Event::RedrawRequested(now)) => {
                if let Some((point, since)) = state.rest
                    && !state.hover_sent
                {
                    if *now >= since + HOVER_DELAY {
                        state.hover_sent = true;
                        let at = self.hit(bounds, point);
                        shell.publish((self.on_action)(Action::Hover(Some((at, point)))));
                    } else {
                        shell.request_redraw_at(since + HOVER_DELAY);
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if state.hover_sent {
                    state.hover_sent = false;
                    shell.publish((self.on_action)(Action::Hover(None)));
                }
                state.rest = None;
                let Some(point) = cursor.position_over(bounds) else {
                    state.focused = false;
                    return;
                };
                state.focused = true;
                if let Some((track, thumb)) = self.scrollbar(bounds)
                    && track.contains(point)
                {
                    let grab = if thumb.contains(point) {
                        point.y - thumb.y
                    } else {
                        thumb.height / 2.0
                    };
                    state.thumb_grab = Some(grab);
                    let fraction = (point.y - grab - bounds.y) / bounds.height;
                    shell.publish((self.on_action)(Action::ScrollTo(fraction)));
                    shell.capture_event();
                    return;
                }
                let click = mouse::Click::new(point, mouse::Button::Left, state.last_click);
                state.last_click = Some(click);
                let count = match click.kind() {
                    click::Kind::Single => 1,
                    click::Kind::Double => 2,
                    click::Kind::Triple => 3,
                };
                state.dragging = true;
                let mods = current_modifiers();
                shell.publish((self.on_action)(Action::Click {
                    at: self.hit(bounds, point),
                    count,
                    extend: mods.shift(),
                    add: mods.alt(),
                }));
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let over = cursor.position_over(bounds).is_some()
                    && !state.dragging
                    && state.thumb_grab.is_none()
                    && self.enabled;
                let moved = state
                    .rest
                    .is_none_or(|(at, _)| at.distance(*position) > 3.0);
                if moved || !over {
                    if state.hover_sent {
                        state.hover_sent = false;
                        shell.publish((self.on_action)(Action::Hover(None)));
                    }
                    state.rest = over.then(|| (*position, std::time::Instant::now()));
                    if over {
                        shell.request_redraw_at(std::time::Instant::now() + HOVER_DELAY);
                    }
                }
                if let Some(grab) = state.thumb_grab {
                    let fraction = (position.y - grab - bounds.y) / bounds.height;
                    shell.publish((self.on_action)(Action::ScrollTo(fraction)));
                } else if state.dragging {
                    shell.publish((self.on_action)(Action::Drag(self.hit(bounds, *position))));
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.dragging = false;
                state.thumb_grab = None;
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if cursor.position_over(bounds).is_none() || shell.is_event_captured() {
                    return;
                }
                if state.hover_sent {
                    state.hover_sent = false;
                    shell.publish((self.on_action)(Action::Hover(None)));
                }
                state.rest = None;
                let m = self.metrics();
                let (x, y) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (
                        x * m.advance * WHEEL_LINES * 2.0,
                        y * m.line_height * WHEEL_LINES,
                    ),
                    mouse::ScrollDelta::Pixels { x, y } => (x, y),
                };
                let shift = current_modifiers().shift();
                let by = if shift && x == 0.0 {
                    Vector::new(-y, 0.0)
                } else {
                    Vector::new(-x, -y)
                };
                shell.publish((self.on_action)(Action::Scroll(by)));
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(mods)) => {
                MODIFIERS.with(|m| m.set(*mods));
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                physical_key,
                modifiers,
                text,
                ..
            }) => {
                MODIFIERS.with(|m| m.set(*modifiers));
                if state.hover_sent {
                    state.hover_sent = false;
                    shell.publish((self.on_action)(Action::Hover(None)));
                }
                state.rest = None;
                if !state.focused || !self.enabled || shell.is_event_captured() {
                    return;
                }
                let m = self.metrics();
                let page = (bounds.height / m.line_height).floor().max(1.0) as usize;
                let action = key_action(
                    key,
                    *physical_key,
                    *modifiers,
                    text.as_deref(),
                    page,
                    self.doc.editor.selections().len() > 1,
                );
                let action = match action {
                    Some(KeyAction::Copy) => {
                        if let Some(text) = self.doc.editor.copy() {
                            clipboard.write(clipboard::Kind::Standard, text);
                        }
                        shell.capture_event();
                        return;
                    }
                    Some(KeyAction::Cut) => {
                        if let Some(text) = self.doc.editor.copy() {
                            clipboard.write(clipboard::Kind::Standard, text);
                        }
                        Action::Cut
                    }
                    Some(KeyAction::Paste) => match clipboard.read(clipboard::Kind::Standard) {
                        Some(text) => Action::Paste(text),
                        None => {
                            shell.capture_event();
                            return;
                        }
                    },
                    Some(KeyAction::Do(action)) => action,
                    None => return,
                };
                shell.publish((self.on_action)(action));
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        match cursor.position_over(bounds) {
            Some(point) => {
                let on_bar = self
                    .scrollbar(bounds)
                    .is_some_and(|(track, _)| track.contains(point));
                let in_gutter =
                    point.x < bounds.x + self.metrics().gutter(self.doc.editor.len_lines());
                if state.thumb_grab.is_some() || on_bar || in_gutter {
                    mouse::Interaction::Idle
                } else {
                    mouse::Interaction::Text
                }
            }
            None if state.dragging => mouse::Interaction::Text,
            None => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let p = self.palette;
        let m = self.metrics();
        let editor = &self.doc.editor;
        let tab = editor.config.tab_width;
        let lines = editor.len_lines();
        let gutter = m.gutter(lines);
        let origin = self.origin(bounds);

        fill(renderer, bounds, color(p.editor));

        let first = ((self.doc.scroll.y - m.padding) / m.line_height)
            .floor()
            .max(0.0) as usize;
        let visible = (bounds.height / m.line_height).ceil() as usize + 2;
        let last = (first + visible).min(lines);
        let line_top = |line: usize| origin.y + line as f32 * m.line_height;
        let x_of = |pos: usize| origin.x + editor.visual_column(pos) as f32 * m.advance;

        let selections = editor.selections();
        let primary = selections.primary();
        let primary_line = editor.line_of(primary.head);
        let text_area = Rectangle {
            x: bounds.x + gutter,
            width: bounds.width - gutter,
            ..bounds
        };

        renderer.with_layer(text_area, |r| {
            // The line that asks for input: a tinted band with a bar at its
            // start, under the current line and the selections.
            if let Some(line) = self.asking.filter(|l| (first..last).contains(l)) {
                let tint = color(p.accent);
                fill(
                    r,
                    Rectangle {
                        x: text_area.x,
                        y: line_top(line),
                        width: text_area.width,
                        height: m.line_height,
                    },
                    Color { a: 0.16, ..tint },
                );
                fill(
                    r,
                    Rectangle {
                        x: text_area.x,
                        y: line_top(line),
                        width: 3.0,
                        height: m.line_height,
                    },
                    tint,
                );
            }

            // Current line.
            if selections.len() == 1 && primary.is_empty() && (first..last).contains(&primary_line)
            {
                fill(
                    r,
                    Rectangle {
                        x: text_area.x,
                        y: line_top(primary_line),
                        width: text_area.width,
                        height: m.line_height,
                    },
                    color(p.current_line),
                );
            }

            // Selections.
            for s in selections.iter().filter(|s| !s.is_empty()) {
                let (a, b) = (editor.line_of(s.start()), editor.line_of(s.end()));
                for line in a.max(first)..=b.min(last.saturating_sub(1)) {
                    let start = if line == a {
                        s.start()
                    } else {
                        editor.line_start(line)
                    };
                    let end = if line == b {
                        s.end()
                    } else {
                        editor.line_end(line)
                    };
                    let mut width = x_of(end) - x_of(start);
                    if line != b {
                        width += m.advance * 0.5;
                    }
                    fill(
                        r,
                        Rectangle {
                            x: x_of(start),
                            y: line_top(line),
                            width: width.max(0.0),
                            height: m.line_height,
                        },
                        color(p.selection),
                    );
                }
            }

            // Find matches: only those on visible lines are drawn.
            let visible_start = editor.line_start(first);
            let visible_end = editor.line_end(last.saturating_sub(1).max(first));
            let from = self.matches.partition_point(|m| m.end < visible_start);
            for found in self.matches[from..]
                .iter()
                .take_while(|m| m.start <= visible_end)
            {
                let current = found.start == primary.start() && found.end == primary.end();
                let line = editor.line_of(found.start);
                let end = found.end.min(editor.line_end(line));
                let rect = Rectangle {
                    x: x_of(found.start),
                    y: line_top(line),
                    width: (x_of(end) - x_of(found.start)).max(m.advance * 0.5),
                    height: m.line_height,
                };
                r.fill_quad(
                    Quad {
                        bounds: rect,
                        border: Border {
                            color: if current {
                                color(p.accent)
                            } else {
                                Color::TRANSPARENT
                            },
                            width: if current { 1.0 } else { 0.0 },
                            radius: 2.0.into(),
                        },
                        ..Quad::default()
                    },
                    Color {
                        a: 0.35,
                        ..color(p.warning)
                    },
                );
            }

            // The crash's part of the line: a tinted box and a thick line
            // under it (a wavy line is hard to see on a weak projector).
            if let Some(error) = &self.error {
                let line = editor.line_of(error.start);
                if (first..last).contains(&line) {
                    let end = error.end.min(editor.line_end(line));
                    let x = x_of(error.start);
                    let width = (x_of(end) - x).max(m.advance);
                    let tint = color(p.error);
                    fill(
                        r,
                        Rectangle {
                            x,
                            y: line_top(line),
                            width,
                            height: m.line_height,
                        },
                        Color { a: 0.18, ..tint },
                    );
                    fill(
                        r,
                        Rectangle {
                            x,
                            y: line_top(line) + m.line_height - 2.0,
                            width,
                            height: 2.0,
                        },
                        tint,
                    );
                }
            }

            // Matching brackets.
            if selections.len() == 1
                && primary.is_empty()
                && let Some((open, close)) = editor.matching_bracket(primary.head)
            {
                for pos in [open, close] {
                    let line = editor.line_of(pos);
                    if (first..last).contains(&line) {
                        let rect = Rectangle {
                            x: x_of(pos),
                            y: line_top(line) + 1.0,
                            width: m.advance,
                            height: m.line_height - 2.0,
                        };
                        r.fill_quad(
                            Quad {
                                bounds: rect,
                                border: Border {
                                    color: color(p.muted_text),
                                    width: 1.0,
                                    radius: 2.0.into(),
                                },
                                ..Quad::default()
                            },
                            Color::TRANSPARENT,
                        );
                    }
                }
            }

            // Indent guides, then the text.
            let unit = match editor.config.indent {
                kodevi_editor::Indent::Spaces(n) => usize::from(n.max(1)),
                kodevi_editor::Indent::Tab => tab,
            };
            let guide = color(p.border);
            for line in first..last {
                let content = editor.line_string(line);
                let y = line_top(line);
                let indent =
                    visual_width(content.chars().take_while(|c| *c == ' ' || *c == '\t'), tab);
                if indent < content.chars().count() {
                    let mut col = 0;
                    while col < indent {
                        let x = (origin.x + col as f32 * m.advance).round();
                        fill(
                            r,
                            Rectangle {
                                x,
                                y,
                                width: 1.0,
                                height: m.line_height,
                            },
                            guide,
                        );
                        col += unit;
                    }
                }
                draw_line(r, self, &content, line, y, origin.x, text_area);
            }

            // An empty program says what to do first, on its first line,
            // in the interface's letters so it does not read as code.
            if let Some(hint) = self.placeholder
                && editor.len_chars() == 0
            {
                let x = origin.x + m.advance;
                r.fill_text(
                    Text {
                        content: hint.to_string(),
                        bounds: Size::new(f32::INFINITY, m.line_height),
                        size: Pixels(self.font_size),
                        line_height: core_text::LineHeight::Absolute(Pixels(m.line_height)),
                        font: fonts::UI,
                        align_x: core_text::Alignment::Left,
                        align_y: alignment::Vertical::Center,
                        shaping: Shaping::Advanced,
                        wrapping: Wrapping::None,
                    },
                    Point::new(x, line_top(0) + m.line_height / 2.0),
                    color(p.muted_text),
                    text_area,
                );
            }

            // Cursors (drawn last, on top of the text).
            if state.focused || selections.len() > 1 {
                for s in selections.iter() {
                    let line = editor.line_of(s.head);
                    if (first..last).contains(&line) {
                        fill(
                            r,
                            Rectangle {
                                x: x_of(s.head).round() - 1.0,
                                y: line_top(line) + 1.0,
                                width: 2.0,
                                height: m.line_height - 2.0,
                            },
                            color(p.accent),
                        );
                    }
                }
            }
        });

        // Line numbers.
        let gutter_area = Rectangle {
            width: gutter,
            ..bounds
        };
        renderer.with_layer(gutter_area, |r| {
            for line in first..last {
                let number_color = if self.asking == Some(line) {
                    color(p.accent_text)
                } else if line == primary_line {
                    color(p.text)
                } else {
                    color(p.muted_text)
                };
                r.fill_text(
                    Text {
                        content: (line + 1).to_string(),
                        bounds: Size::new(gutter - m.padding * 2.0, m.line_height),
                        size: Pixels(self.font_size),
                        line_height: core_text::LineHeight::Absolute(Pixels(m.line_height)),
                        font: fonts::CODE,
                        align_x: core_text::Alignment::Right,
                        align_y: alignment::Vertical::Center,
                        shaping: Shaping::Basic,
                        wrapping: Wrapping::None,
                    },
                    Point::new(
                        bounds.x + gutter - m.padding * 2.0,
                        line_top(line) + m.line_height / 2.0,
                    ),
                    number_color,
                    // Its own cell, so a half-visible number is clipped
                    // (see `draw_line`).
                    Rectangle {
                        y: line_top(line),
                        height: m.line_height,
                        ..gutter_area
                    },
                );
            }
        });

        // Scrollbar thumb.
        if let Some((_, thumb)) = self.scrollbar(bounds) {
            renderer.fill_quad(
                Quad {
                    bounds: thumb,
                    border: Border {
                        radius: 3.0.into(),
                        ..Border::default()
                    },
                    ..Quad::default()
                },
                Color {
                    a: 0.45,
                    ..color(p.muted_text)
                },
            );
        }
        // After the lines are drawn, so a test can time typed keys.
        crate::acilis::code_drawn();
    }
}

/// Draws one line of code, colored token by token. Tabs are drawn as spaces.
fn draw_line<Message, Renderer>(
    renderer: &mut Renderer,
    view: &CodeView<'_, Message>,
    content: &str,
    line: usize,
    y: f32,
    x0: f32,
    area: Rectangle,
) where
    Renderer: core_text::Renderer<Font = Font>,
{
    if content.is_empty() {
        return;
    }
    let p = view.palette;
    let m = view.metrics();
    let tab = view.doc.editor.config.tab_width;
    let (tokens, _) = highlight_line(content, view.doc.line_state(line));
    let syntax = &p.syntax;
    let mut column = 0usize;
    let mut byte = 0usize;
    for token in tokens {
        // Text between tokens (the highlighter covers the whole line, but
        // stay safe if it ever skips something).
        let pieces = [
            (byte, token.start, TokenKind::Plain),
            (token.start, token.end, token.kind),
        ];
        for (start, end, kind) in pieces {
            if start >= end {
                continue;
            }
            let piece = &content[start..end];
            // Expand tabs relative to where the piece starts.
            let shown: String = if piece.contains('\t') {
                let mut out = String::new();
                let mut col = column;
                for c in piece.chars() {
                    if c == '\t' {
                        let n = tab - col % tab;
                        out.extend(std::iter::repeat_n(' ', n));
                        col += n;
                    } else {
                        out.push(c);
                        col += 1;
                    }
                }
                out
            } else {
                piece.to_string()
            };
            let x = x0 + column as f32 * m.advance;
            let start_column = column;
            column = visual_width(content[..end].chars(), tab);
            // The piece's own box. The software renderer clips text only
            // where this box leaves the layer, so it must be tight: a box
            // as big as the whole area would let glyphs spill out of it.
            let clip = Rectangle {
                x,
                y,
                width: (column - start_column) as f32 * m.advance,
                height: m.line_height,
            };
            if shown.trim().is_empty() || x > area.x + area.width || clip.x + clip.width < area.x {
                continue;
            }
            let token_color = match kind {
                TokenKind::Keyword => syntax.keyword,
                TokenKind::Builtin => syntax.builtin,
                TokenKind::Function => syntax.function,
                TokenKind::String => syntax.string,
                TokenKind::Number => syntax.number,
                TokenKind::Comment => syntax.comment,
                TokenKind::Plain => p.text,
            };
            let font = if kind == TokenKind::Keyword {
                fonts::CODE_BOLD
            } else {
                fonts::CODE
            };
            // Basic shaping is fast and covers Turkish; other scripts and
            // emoji need fallback fonts, which only advanced shaping finds.
            let shaping = if shown.chars().all(|c| (c as u32) < 0x0250) {
                Shaping::Basic
            } else {
                Shaping::Advanced
            };
            renderer.fill_text(
                Text {
                    content: shown,
                    bounds: Size::new(f32::INFINITY, m.line_height),
                    size: Pixels(view.font_size),
                    line_height: core_text::LineHeight::Absolute(Pixels(m.line_height)),
                    font,
                    align_x: core_text::Alignment::Left,
                    align_y: alignment::Vertical::Center,
                    shaping,
                    wrapping: Wrapping::None,
                },
                Point::new(x, y + m.line_height / 2.0),
                color(token_color),
                clip,
            );
        }
        byte = token.end;
    }
}

fn fill<Renderer: renderer::Renderer>(renderer: &mut Renderer, bounds: Rectangle, c: Color) {
    renderer.fill_quad(
        Quad {
            bounds,
            ..Quad::default()
        },
        c,
    );
}

thread_local! {
    /// The modifier keys, so mouse events know about Shift and Alt.
    static MODIFIERS: std::cell::Cell<keyboard::Modifiers> =
        const { std::cell::Cell::new(keyboard::Modifiers::empty()) };
}

fn current_modifiers() -> keyboard::Modifiers {
    MODIFIERS.with(std::cell::Cell::get)
}

enum KeyAction {
    Copy,
    Cut,
    Paste,
    Do(Action),
}

/// Turns a key press into an editor action. Keys the editor does not use
/// (Ctrl+S, Ctrl+W, Ctrl+Tab, ...) return `None` and reach the app's
/// shortcuts. Ctrl+Alt is AltGr on Turkish keyboards, so it types.
fn key_action(
    key: &Key,
    physical: key::Physical,
    mods: keyboard::Modifiers,
    text: Option<&str>,
    page: usize,
    many_cursors: bool,
) -> Option<KeyAction> {
    use Command as C;
    let ctrl = mods.command() && !mods.alt();
    let shift = mods.shift();
    let command = |c: Command| Some(KeyAction::Do(Action::Command(c)));
    if let Key::Named(named) = key {
        use key::Named as N;
        let moving = |motion: Motion| command(C::Move(motion, shift));
        return match named {
            N::ArrowLeft if ctrl => moving(Motion::WordLeft),
            N::ArrowRight if ctrl => moving(Motion::WordRight),
            N::ArrowLeft => moving(Motion::Left),
            N::ArrowRight => moving(Motion::Right),
            N::ArrowUp if mods.alt() && shift => command(C::DuplicateLines(true)),
            N::ArrowDown if mods.alt() && shift => command(C::DuplicateLines(false)),
            N::ArrowUp if mods.alt() => command(C::MoveLines(true)),
            N::ArrowDown if mods.alt() => command(C::MoveLines(false)),
            N::ArrowUp => moving(Motion::Up),
            N::ArrowDown => moving(Motion::Down),
            N::Home if ctrl => moving(Motion::DocumentStart),
            N::End if ctrl => moving(Motion::DocumentEnd),
            N::Home => moving(Motion::Home),
            N::End => moving(Motion::End),
            N::PageUp => moving(Motion::PageUp(page)),
            N::PageDown => moving(Motion::PageDown(page)),
            N::Enter => command(C::Newline),
            N::Backspace if ctrl => command(C::DeleteWordBack),
            N::Backspace => command(C::Backspace),
            N::Delete if ctrl => command(C::DeleteWordForward),
            N::Delete if shift => Some(KeyAction::Cut),
            N::Delete => command(C::Delete),
            N::Insert if ctrl => Some(KeyAction::Copy),
            N::Insert if shift => Some(KeyAction::Paste),
            N::Tab if mods.command() => None,
            N::Tab if shift => command(C::Dedent),
            N::Tab => command(C::Tab),
            N::Escape if many_cursors => command(C::SingleCursor),
            N::Space if ctrl => command(C::Suggest),
            N::Space => Some(KeyAction::Do(Action::Type(" ".into()))),
            _ => None,
        };
    }
    if ctrl {
        let latin = key.to_latin(physical);
        let typed = match key {
            Key::Character(c) => c.chars().next(),
            _ => None,
        };
        if typed == Some('/') || (shift && latin == Some('7')) {
            return command(C::ToggleComment);
        }
        return match (latin?, shift) {
            ('a', false) => command(C::SelectAll),
            ('z', false) => command(C::Undo),
            ('z', true) | ('y', false) => command(C::Redo),
            ('c', false) => Some(KeyAction::Copy),
            ('x', false) => Some(KeyAction::Cut),
            ('v', false) => Some(KeyAction::Paste),
            ('d', false) => command(C::SelectNext),
            ('k', true) => command(C::DeleteLines),
            _ => None,
        };
    }
    let text = text?;
    if text.chars().all(|c| !c.is_control()) && !text.is_empty() {
        return Some(KeyAction::Do(Action::Type(text.to_string())));
    }
    None
}

impl<'a, Message: 'a> From<CodeView<'a, Message>> for Element<'a, Message> {
    fn from(view: CodeView<'a, Message>) -> Self {
        Element::new(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: Key, mods: keyboard::Modifiers, text: Option<&str>) -> Option<Action> {
        match key_action(
            &key,
            key::Physical::Unidentified(key::NativeCode::Unidentified),
            mods,
            text,
            20,
            false,
        ) {
            Some(KeyAction::Do(a)) => Some(a),
            _ => None,
        }
    }

    #[test]
    fn altgr_types_and_ctrl_letters_are_commands() {
        let altgr = keyboard::Modifiers::CTRL | keyboard::Modifiers::ALT;
        assert_eq!(
            press(Key::Character("{".into()), altgr, Some("{")),
            Some(Action::Type("{".into()))
        );
        assert_eq!(
            press(Key::Character("z".into()), keyboard::Modifiers::CTRL, None),
            Some(Action::Command(Command::Undo))
        );
        assert_eq!(
            press(
                Key::Character("/".into()),
                keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
                None
            ),
            Some(Action::Command(Command::ToggleComment))
        );
        // Ctrl+S and Ctrl+W are left to the app.
        assert_eq!(
            press(Key::Character("s".into()), keyboard::Modifiers::CTRL, None),
            None
        );
        assert_eq!(
            press(Key::Character("w".into()), keyboard::Modifiers::CTRL, None),
            None
        );
        assert_eq!(
            press(
                Key::Character("ğ".into()),
                keyboard::Modifiers::empty(),
                Some("ğ")
            ),
            Some(Action::Type("ğ".into()))
        );
    }
}
