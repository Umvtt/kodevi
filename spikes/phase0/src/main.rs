//! Phase 0 spike for Kodevi (see docs/DECISIONS.md, entry D-003).
//!
//! `phase0-spike` runs headless measurements on the software renderer and
//! writes pictures to `target/phase0/`.
//! `phase0-spike window [--exit-after-first-frame]` opens a real window.
//!
//! This crate is throwaway measurement code: it is not part of the app and
//! its labels are test data, not user-facing text.

mod canvas_scene;
mod harness;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use iced::keyboard::{self, Key, Modifiers, key};
use iced::widget::{canvas, row, text_editor};
use iced::{Element, Event, Fill, Font, Point, Size, Theme, Vector, mouse};

use canvas_scene::Flowchart;
use harness::{Harness, Renderer, rss_mb, summary};

static START: OnceLock<Instant> = OnceLock::new();

const PLEX: &[u8] = include_bytes!("../../../assets/fonts/IBMPlexSans-Regular.ttf");
const MONO: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMonoNL-Regular.ttf");
const UI_FONT: Font = Font::with_name("IBM Plex Sans");
const CODE_FONT: Font = Font::with_name("JetBrains Mono NL");

fn main() {
    START.get_or_init(Instant::now);
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("window") {
        let exit = args.iter().any(|a| a == "--exit-after-first-frame");
        run_window(exit).expect("window runs");
    } else {
        run_headless();
    }
}

/// 5,000 lines of beginner-style Python with Turkish names and strings.
fn sample_code(lines: usize) -> String {
    const BLOCK: &[&str] = &[
        "def ortalama_hesapla(notlar):",
        "    # Notların ortalamasını bulur.",
        "    toplam = 0",
        "    for not_degeri in notlar:",
        "        toplam = toplam + not_degeri",
        "    if len(notlar) == 0:",
        "        return 0",
        "    return toplam / len(notlar)",
        "",
        "öğrenci_adı = input(\"Adın ne? \")",
        "yaş = int(input(\"Kaç yaşındasın? \"))",
        "print(\"Merhaba\", öğrenci_adı, \"— şu an\", yaş, \"yaşındasın.\")",
        "sayılar = [3, 14, 15, 92, 65]",
        "while yaş < 18:",
        "    yaş += 1",
        "print(f\"Ortalama: {ortalama_hesapla(sayılar):.2f}\")",
    ];
    (0..lines)
        .map(|i| BLOCK[i % BLOCK.len()])
        .collect::<Vec<_>>()
        .join("\n")
}

fn load_fonts() {
    let mut system = iced_renderer::graphics::text::font_system()
        .write()
        .expect("font system");
    system.load_font(PLEX.into());
    system.load_font(MONO.into());
}

fn key_event(ch: &str, modifiers: Modifiers) -> [Event; 2] {
    let key = Key::Character(ch.into());
    let physical = key::Physical::Unidentified(key::NativeCode::Unidentified);
    [
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers,
            text: Some(ch.into()),
            repeat: false,
        }),
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers,
        }),
    ]
}

fn editor_view(
    content: &text_editor::Content<Renderer>,
) -> Element<'_, text_editor::Action, Theme, Renderer> {
    text_editor(content)
        .font(CODE_FONT)
        .size(15)
        .height(Fill)
        .on_action(|a| a)
        .into()
}

fn run_headless() {
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/phase0");
    std::fs::create_dir_all(&out).expect("output folder");
    let backend = std::env::var("PHASE0_BACKEND").unwrap_or_else(|_| "tiny-skia".into());
    load_fonts();
    let theme = Theme::Dark;
    let size = Size::new(1366.0, 768.0);
    let mut h = Harness::new(size, 1.0, &backend, UI_FONT);
    println!("renderer: {backend}, viewport 1366x768 @ 100 %");
    println!("rss at start: {:.1} MB", rss_mb().unwrap_or(f64::NAN));

    // --- 1. A 5,000-line text view -------------------------------------
    let code = sample_code(5_000);
    let t = Instant::now();
    let mut content = text_editor::Content::<Renderer>::with_text(&code);
    let load = t.elapsed();
    let (_, first, pixels) = h.frame(
        editor_view(&content),
        &[],
        mouse::Cursor::Unavailable,
        &theme,
    );
    h.save_png(&pixels, &out.join("editor-5000.png"));
    println!(
        "editor: {} lines, {:.1} KB; load {:.1} ms; first frame {:.1} ms (ui {:.1} + raster {:.1})",
        content.line_count(),
        code.len() as f64 / 1024.0,
        ms(load),
        ms(first.total()),
        ms(first.ui),
        ms(first.raster)
    );

    // Scroll to the middle and click to place the cursor there.
    content.perform(text_editor::Action::Scroll { lines: 2_500 });
    let _ = h.frame(
        editor_view(&content),
        &[],
        mouse::Cursor::Unavailable,
        &theme,
    );
    let click_at = Point::new(300.0, 200.0);
    let cursor = mouse::Cursor::Available(click_at);
    let click = [
        Event::Mouse(mouse::Event::CursorMoved { position: click_at }),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ];
    let (actions, _, _) = h.frame(editor_view(&content), &click, cursor, &theme);
    for a in actions {
        content.perform(a);
    }
    let line_before = content.cursor().position.line;

    // --- 2. Typing latency (event -> update -> next frame drawn) --------
    let typed = "toplam = sayı + 1 # ğüşıöç İ";
    let mut latencies = Vec::new();
    for ch in typed.chars() {
        let s = ch.to_string();
        let t = Instant::now();
        let (actions, _, _) = h.frame(
            editor_view(&content),
            &key_event(&s, Modifiers::empty()),
            cursor,
            &theme,
        );
        for a in actions {
            content.perform(a);
        }
        let _ = h.frame(editor_view(&content), &[], cursor, &theme);
        latencies.push(t.elapsed());
    }
    let (median, worst) = summary(&latencies);
    println!(
        "typing in line {line_before} of 5,000: median {median:.1} ms, worst {worst:.1} ms per key (includes 2 UI passes + raster)"
    );

    // --- 3. AltGr characters arrive as Ctrl+Alt + text on Windows --------
    let altgr = "{[]}\\|@~₺";
    for ch in altgr.chars() {
        let s = ch.to_string();
        let (actions, _, _) = h.frame(
            editor_view(&content),
            &key_event(&s, Modifiers::CTRL | Modifiers::ALT),
            cursor,
            &theme,
        );
        for a in actions {
            content.perform(a);
        }
    }
    let (_, _, pixels) = h.frame(editor_view(&content), &[], cursor, &theme);
    h.save_png(&pixels, &out.join("editor-typed.png"));
    let line = content
        .line(line_before)
        .map(|l| l.text.to_string())
        .unwrap_or_default();
    let ok_turkish = line.contains("ğüşıöç İ");
    let ok_altgr = line.contains(altgr);
    println!("typed line: {line:?}");
    println!(
        "turkish letters typed: {}",
        if ok_turkish { "OK" } else { "FAILED" }
    );
    println!(
        "AltGr (Ctrl+Alt) characters typed: {}",
        if ok_altgr { "OK" } else { "FAILED" }
    );

    // --- 4. Canvas with 200 boxes: pan and zoom ---------------------------
    let mut chart = Flowchart::new();
    let mut pan = Vec::new();
    for i in 0..60 {
        chart.offset = Vector::new(40.0 - i as f32 * 8.0, 40.0 - i as f32 * 5.0);
        let view = canvas::Canvas::<_, (), Theme, Renderer>::new(chart)
            .width(Fill)
            .height(Fill);
        let (_, time, pixels) = h.frame(view, &[], mouse::Cursor::Unavailable, &theme);
        if i == 0 {
            h.save_png(&pixels, &out.join("canvas-200.png"));
        }
        pan.push(time.total());
    }
    let mut zoom = Vec::new();
    for i in 0..60 {
        chart.zoom = 0.4 + i as f32 * 0.02;
        let view = canvas::Canvas::<_, (), Theme, Renderer>::new(chart)
            .width(Fill)
            .height(Fill);
        let (_, time, pixels) = h.frame(view, &[], mouse::Cursor::Unavailable, &theme);
        if i == 0 {
            h.save_png(&pixels, &out.join("canvas-200-zoomed-out.png"));
        }
        zoom.push(time.total());
    }
    let (pm, pw) = summary(&pan);
    let (zm, zw) = summary(&zoom);
    println!(
        "canvas {} boxes, pan: median {pm:.1} ms, worst {pw:.1} ms per frame",
        canvas_scene::BOX_COUNT
    );
    println!(
        "canvas {} boxes, zoom: median {zm:.1} ms, worst {zw:.1} ms per frame",
        canvas_scene::BOX_COUNT
    );

    // --- 5. 150 % scale -----------------------------------------------------
    let mut hi = Harness::new(size, 1.5, &backend, UI_FONT);
    let (_, t150, pixels) = hi.frame(
        editor_view(&content),
        &[],
        mouse::Cursor::Unavailable,
        &theme,
    );
    hi.save_png(&pixels, &out.join("editor-150.png"));
    println!("editor frame at 150 %: {:.1} ms", ms(t150.total()));
    println!("rss at end: {:.1} MB", rss_mb().unwrap_or(f64::NAN));
    println!("pictures: {}", out.display());
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

// ----------------------------------------------------------- windowed mode

struct App {
    content: text_editor::Content,
    chart: Flowchart,
    exit_after_first_frame: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Frame,
}

fn run_window(exit_after_first_frame: bool) -> iced::Result {
    iced::application(
        move || App {
            content: text_editor::Content::with_text(&sample_code(5_000)),
            chart: Flowchart::new(),
            exit_after_first_frame,
        },
        update,
        view,
    )
    .title("Kodevi Phase 0")
    .font(PLEX)
    .font(MONO)
    .default_font(UI_FONT)
    .theme(|_: &App| Theme::Dark)
    .window_size(Size::new(1366.0, 768.0))
    .subscription(|app: &App| {
        if app.exit_after_first_frame {
            iced::window::frames().map(|_| Message::Frame)
        } else {
            iced::Subscription::none()
        }
    })
    .run()
}

fn update(app: &mut App, message: Message) -> iced::Task<Message> {
    match message {
        Message::Edit(action) => {
            app.content.perform(action);
            iced::Task::none()
        }
        Message::Frame => {
            let start = START.get().copied().unwrap_or_else(Instant::now);
            println!(
                "first frame after {:.0} ms, rss {:.1} MB",
                ms(start.elapsed()),
                rss_mb().unwrap_or(f64::NAN)
            );
            iced::exit()
        }
    }
}

fn view(app: &App) -> Element<'_, Message> {
    row![
        text_editor(&app.content)
            .font(CODE_FONT)
            .size(15)
            .height(Fill)
            .on_action(Message::Edit),
        canvas(app.chart).width(Fill).height(Fill),
    ]
    .into()
}
