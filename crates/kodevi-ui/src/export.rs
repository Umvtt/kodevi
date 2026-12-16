//! Saves a flowchart for homework: a PNG picture, an A4 PDF page, or an
//! SVG drawing.
//!
//! PNG and PDF are drawn by the same canvas code as the screen, with the
//! software renderer, so they look exactly like what the student sees. A
//! PDF page is A4 holding that picture at 180 dpi; a diagram too tall to
//! read on one page is cut into pages joined by numbered Bağlantı circles
//! ([`kodevi_akis::pages`]); it is written here
//! by hand (the PNG's compressed rows go into the PDF unchanged), so no PDF
//! library is needed. The SVG is a real drawing, with the two fonts it uses
//! embedded, so Turkish letters show on any computer.
//!
//! Everything stays on the computer: the name, class and number the
//! student types are only drawn into the file they save.

use std::fmt::Write as _;

use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Border, Element, Fill, Length, Size};
use kodevi_akis::chart::{Diagram, Shape};
use kodevi_akis::layout::{Layout, Outline, SUBPROGRAM_BAR, outline};
use kodevi_i18n::t;
use kodevi_theme::ThemeKind;

use crate::app::Message;
use crate::fonts;
use crate::style::{self, color};
use crate::view::flow::{TEXT_SIZE, printable, shape_tint};

/// Exports are always light: they are printed or pasted into documents.
pub const THEME: ThemeKind = ThemeKind::Gunduz;

/// The kind of file to save.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    /// A picture, to paste into a document or send.
    #[default]
    Png,
    /// An A4 page, to print.
    Pdf,
    /// A drawing that stays sharp at any size.
    Svg,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Png, Format::Pdf, Format::Svg];

    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Pdf => "pdf",
            Format::Svg => "svg",
        }
    }
}

/// How big a PNG is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PngSize {
    /// Twice the screen size: sharp in a document or when printed.
    #[default]
    Normal,
    /// Four times the screen size, for a poster or a projector.
    Buyuk,
}

impl PngSize {
    pub const ALL: [PngSize; 2] = [PngSize::Normal, PngSize::Buyuk];

    pub fn key(self) -> &'static str {
        match self {
            PngSize::Normal => "normal",
            PngSize::Buyuk => "buyuk",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }

    /// Pixels per diagram pixel.
    pub fn scale(self) -> f32 {
        match self {
            PngSize::Normal => PNG_SCALE,
            PngSize::Buyuk => 2.0 * PNG_SCALE,
        }
    }
}

/// The PNG choices of the Dışa aktar card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PngOptions {
    pub size: PngSize,
    /// No white behind the diagram (the symbols keep their fill).
    pub transparent: bool,
}

/// The lines above the diagram: its title and, for homework, who drew it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Header {
    pub title: String,
    pub name: String,
    pub class: String,
    pub number: String,
    pub date: String,
}

/// Space around the drawing, in pixels (PNG, SVG) or points (PDF).
const MARGIN: f32 = 28.0;
const PAGE_MARGIN: f32 = 36.0;
/// Height of the header block, with the gap under it.
const HEADER_HEIGHT: f32 = 84.0;
/// Height of the small "Kodevi" line at the bottom of a page.
const FOOTER_HEIGHT: f32 = 18.0;
/// The header needs some room even above a tiny diagram.
const MIN_WIDTH_WITH_HEADER: f32 = 520.0;
/// A4 in points.
const A4: Size = Size::new(595.0, 842.0);
/// Below this zoom a tall diagram is put on several pages instead.
const MIN_PAGE_ZOOM: f32 = 0.6;
/// Pixels per point in a PDF page picture: 2.5 × 72 = 180 dpi.
const PAGE_SCALE: f32 = 2.5;
/// PNG pictures are drawn at twice the screen size, sharp when printed.
const PNG_SCALE: f32 = 2.0;
/// The most pixels a PNG may have (160 MB while drawn): a huge diagram at
/// Büyük is drawn smaller rather than run a school PC out of memory.
const MAX_PIXELS: f32 = 40_000_000.0;

/// Saves `diagram` in `format`. Runs the software renderer, so call it off
/// the UI thread.
pub fn export(
    format: Format,
    diagram: &Diagram,
    layout: &Layout,
    header: Option<&Header>,
    options: PngOptions,
) -> Result<Vec<u8>, String> {
    match format {
        Format::Png => png(diagram, layout, header, options),
        Format::Pdf => pdf(diagram, layout, header),
        Format::Svg => Ok(svg(diagram, layout, header).into_bytes()),
    }
}

/// The size of a PNG or SVG: the diagram at 100 % with a margin, and the
/// header above it.
fn picture_size(layout: &Layout, header: Option<&Header>) -> Size {
    let mut width = layout.width + 2.0 * MARGIN;
    let mut height = layout.height + 2.0 * MARGIN;
    if header.is_some() {
        width = width.max(MIN_WIDTH_WITH_HEADER);
        height += HEADER_HEIGHT;
    }
    Size::new(width.ceil(), height.ceil())
}

fn png(
    diagram: &Diagram,
    layout: &Layout,
    header: Option<&Header>,
    options: PngOptions,
) -> Result<Vec<u8>, String> {
    picture(diagram, layout, header, options)?.png(options.transparent)
}

/// The scale for a picture of `size`: the one asked for, unless that
/// passes [`MAX_PIXELS`] (never below 1).
fn png_scale(size: Size, wanted: f32) -> f32 {
    let room = (MAX_PIXELS / (size.width * size.height).max(1.0)).sqrt();
    wanted.min(room).max(1.0)
}

/// The PNG's pixels: the diagram at 2× (or 4×), on white or on nothing,
/// with the header if any.
pub fn picture(
    diagram: &Diagram,
    layout: &Layout,
    header: Option<&Header>,
    options: PngOptions,
) -> Result<crate::snapshot::Picture, String> {
    let size = picture_size(layout, header);
    let chart = Size::new(size.width - 2.0 * MARGIN, layout.height);
    let background = if options.transparent {
        iced::Color::TRANSPARENT
    } else {
        iced::Color::WHITE
    };
    let sheet = sheet(
        diagram, layout, header, size, MARGIN, chart, 1.0, None, background,
    );
    crate::snapshot::draw(
        sheet,
        &style::iced_theme(THEME),
        size,
        png_scale(size, options.size.scale()),
        background,
    )
}

/// The zoom that fits the diagram in `area`, at most 100 %.
fn fit(layout: &Layout, area: Size) -> f32 {
    (area.width / layout.width.max(1.0))
        .min(area.height / layout.height.max(1.0))
        .min(1.0)
}

/// An A4 page, upright or on its side, whichever shows the diagram larger.
/// Returns the page size and the zoom.
fn page(layout: &Layout, header: bool) -> (Size, f32) {
    let area = |page: Size| {
        let header = if header { HEADER_HEIGHT } else { 0.0 };
        Size::new(
            page.width - 2.0 * PAGE_MARGIN,
            page.height - 2.0 * PAGE_MARGIN - header - FOOTER_HEIGHT,
        )
    };
    let upright = fit(layout, area(A4));
    let side = Size::new(A4.height, A4.width);
    let sideways = fit(layout, area(side));
    // Upright unless lying down is clearly better.
    if sideways > upright * 1.15 {
        (side, sideways)
    } else {
        (A4, upright)
    }
}

fn pdf(diagram: &Diagram, layout: &Layout, header: Option<&Header>) -> Result<Vec<u8>, String> {
    let header_height = if header.is_some() { HEADER_HEIGHT } else { 0.0 };
    let area = |page: Size, header_height: f32| {
        Size::new(
            page.width - 2.0 * PAGE_MARGIN,
            page.height - 2.0 * PAGE_MARGIN - header_height - FOOTER_HEIGHT,
        )
    };
    let mut parts: Vec<(Layout, Size, f32)> = Vec::new();
    let (page, zoom) = page(layout, header.is_some());
    if zoom < MIN_PAGE_ZOOM {
        // Too small to read on one page: pages as wide as the page allows,
        // cut at straight parts of the main line. Upright pages first; a
        // diagram too wide for them gets pages on their side.
        for sheet in [A4, Size::new(A4.height, A4.width)] {
            let room = area(sheet, header_height);
            let wide = (room.width / layout.width.max(1.0)).min(1.0);
            if wide < MIN_PAGE_ZOOM {
                continue;
            }
            let rest = area(sheet, 0.0);
            let pages = kodevi_akis::pages::split(layout, room.height / wide, rest.height / wide);
            if pages.len() > 1 {
                for (i, part) in pages.into_iter().enumerate() {
                    let room = area(sheet, if i == 0 { header_height } else { 0.0 });
                    let zoom = wide.min(fit(&part, room));
                    parts.push((part, sheet, zoom));
                }
                break;
            }
        }
    }
    if parts.is_empty() {
        parts.push((layout.clone(), page, zoom));
    }
    let count = parts.len();
    let mut pictures = Vec::with_capacity(count);
    for (i, (part, page, zoom)) in parts.iter().enumerate() {
        let header = if i == 0 { header } else { None };
        let header_height = if header.is_some() { HEADER_HEIGHT } else { 0.0 };
        let chart = area(*page, header_height);
        let footer = if count == 1 {
            t!("disa-aktar.kodevi-ile").to_string()
        } else {
            t!("disa-aktar.kodevi-ile-sayfa", no = i + 1, toplam = count)
        };
        let sheet = sheet(
            diagram,
            part,
            header,
            *page,
            PAGE_MARGIN,
            chart,
            *zoom,
            Some(footer),
            iced::Color::WHITE,
        );
        let picture = crate::snapshot::draw(
            sheet,
            &style::iced_theme(THEME),
            *page,
            PAGE_SCALE,
            iced::Color::WHITE,
        )?;
        let png = picture.png(false)?;
        pictures.push((png, picture.width, picture.height, *page));
    }
    pdf_pages(&pictures)
}

/// The page or picture as widgets: header, diagram, and on a page the
/// small Kodevi line.
#[allow(clippy::too_many_arguments)]
fn sheet<'a>(
    diagram: &'a Diagram,
    layout: &'a Layout,
    header: Option<&'a Header>,
    size: Size,
    margin: f32,
    chart: Size,
    zoom: f32,
    footer: Option<String>,
    background: iced::Color,
) -> Element<'a, Message> {
    let p = style::palette(THEME);
    let mut content = column![];
    if let Some(header) = header {
        content = content.push(header_view(header));
    }
    content = content.push(printable(diagram, layout, zoom, chart));
    if let Some(footer) = footer {
        content = content.push(
            row![
                Space::new().width(Fill),
                text(footer)
                    .size(9)
                    .font(fonts::UI)
                    .style(style::text_color(color(p.muted_text))),
            ]
            .height(Length::Fixed(FOOTER_HEIGHT))
            .align_y(Alignment::End),
        );
    }
    container(content)
        .padding(margin)
        .width(Length::Fixed(size.width))
        .height(Length::Fixed(size.height))
        .style(move |_| container::Style {
            background: Some(background.into()),
            ..container::Style::default()
        })
        .into()
}

/// Title and date, then Ad Soyad, Sınıf and No. Empty fields are left as
/// lines to write on by hand.
fn header_view(header: &Header) -> Element<'_, Message> {
    let p = style::palette(THEME);
    let label = |words: &'static str| {
        text(words)
            .size(11)
            .font(fonts::UI)
            .style(style::text_color(color(p.muted_text)))
    };
    let blank = |value: &str, width: Length| {
        column![
            text(value.to_string())
                .size(13)
                .font(fonts::UI_MEDIUM)
                .style(style::text_color(color(p.text)))
                .height(Length::Fixed(18.0)),
            container(Space::new())
                .width(Fill)
                .height(Length::Fixed(1.0))
                .style(move |_| container::Style {
                    background: Some(color(p.strong_border).into()),
                    ..container::Style::default()
                }),
        ]
        .width(width)
    };
    let field = |words: &'static str, value: &str, width: Length| {
        row![label(words), blank(value, Fill)]
            .spacing(6)
            .align_y(Alignment::End)
            .width(width)
    };
    let title = if header.title.is_empty() {
        t!("disa-aktar.baslik-yok").to_string()
    } else {
        header.title.clone()
    };
    container(
        column![
            row![
                text(title)
                    .size(17)
                    .font(fonts::UI_SEMIBOLD)
                    .style(style::text_color(color(p.text)))
                    .width(Fill),
                field(t!("disa-aktar.tarih"), &header.date, Length::Fixed(150.0)),
            ]
            .spacing(16)
            .align_y(Alignment::End),
            row![
                field(t!("disa-aktar.ad-soyad"), &header.name, Fill),
                field(t!("disa-aktar.sinif"), &header.class, Length::Fixed(110.0)),
                field(t!("disa-aktar.no"), &header.number, Length::Fixed(90.0)),
            ]
            .spacing(16),
            container(Space::new())
                .width(Fill)
                .height(Length::Fixed(1.0))
                .style(move |_| container::Style {
                    background: Some(color(p.border).into()),
                    border: Border::default(),
                    ..container::Style::default()
                }),
        ]
        .spacing(12),
    )
    .height(Length::Fixed(HEADER_HEIGHT))
    .into()
}

/// A PDF with one page for each picture, the picture over the whole page.
///
/// Each picture is an RGB PNG: its IDAT chunks are a zlib stream of rows,
/// each starting with its PNG filter byte, which a PDF reader decodes
/// itself with `/Predictor 15`.
fn pdf_pages(pictures: &[(Vec<u8>, u32, u32, Size)]) -> Result<Vec<u8>, String> {
    let mut out: Vec<u8> = Vec::new();
    let mut offsets = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n");
    let mut object = |out: &mut Vec<u8>, body: &[u8]| {
        offsets.push(out.len());
        let number = offsets.len();
        out.extend_from_slice(format!("{number} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    // Objects: 1 catalog, 2 page list, then page, contents and picture
    // for each page (3 + 3i, 4 + 3i, 5 + 3i), and the file's details.
    let kids: Vec<String> = (0..pictures.len())
        .map(|i| format!("{} 0 R", 3 + 3 * i))
        .collect();
    object(&mut out, b"<< /Type /Catalog /Pages 2 0 R >>");
    object(
        &mut out,
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pictures.len()
        )
        .as_bytes(),
    );
    for (i, (png, width, height, page)) in pictures.iter().enumerate() {
        let data = idat(png)?;
        let (w, h) = (page.width, page.height);
        let (contents, image) = (4 + 3 * i, 5 + 3 * i);
        object(
            &mut out,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] \
                 /Resources << /XObject << /Im0 {image} 0 R >> >> /Contents {contents} 0 R >>"
            )
            .as_bytes(),
        );
        let content = format!("q {w} 0 0 {h} 0 0 cm /Im0 Do Q");
        object(
            &mut out,
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            )
            .as_bytes(),
        );
        let mut picture = format!(
            "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} \
             /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode \
             /DecodeParms << /Predictor 15 /Colors 3 /BitsPerComponent 8 /Columns {width} >> \
             /Length {} >>\nstream\n",
            data.len()
        )
        .into_bytes();
        picture.extend_from_slice(&data);
        picture.extend_from_slice(b"\nendstream");
        object(&mut out, &picture);
    }
    object(&mut out, b"<< /Producer (Kodevi) >>");

    let xref = out.len();
    let count = offsets.len() + 1;
    let mut table = format!("xref\n0 {count}\n0000000000 65535 f \n");
    for offset in &offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size {count} /Root 1 0 R /Info {} 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        count - 1
    );
    out.extend_from_slice(table.as_bytes());
    Ok(out)
}

/// The joined IDAT data of a PNG file.
fn idat(png: &[u8]) -> Result<Vec<u8>, String> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    let mut rest = png
        .strip_prefix(SIGNATURE)
        .ok_or_else(crate::internal_problem)?;
    let mut data = Vec::new();
    while rest.len() >= 12 {
        let length = u32::from_be_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
        let kind = &rest[4..8];
        let body = rest
            .get(8..8 + length)
            .ok_or_else(crate::internal_problem)?;
        if kind == b"IDAT" {
            data.extend_from_slice(body);
        }
        rest = &rest[(12 + length).min(rest.len())..];
    }
    if data.is_empty() {
        return Err(crate::internal_problem());
    }
    Ok(data)
}

/// The diagram as an SVG drawing, the same as the PNG.
pub fn svg(diagram: &Diagram, layout: &Layout, header: Option<&Header>) -> String {
    let p = style::palette(THEME);
    let size = picture_size(layout, header);
    let top = MARGIN + if header.is_some() { HEADER_HEIGHT } else { 0.0 };
    // The diagram is centered like in the PNG.
    let left = MARGIN + ((size.width - 2.0 * MARGIN - layout.width) / 2.0).max(0.0);
    let at = |x: f32, y: f32| (left + x, top + y);

    let mut out = String::new();
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
         viewBox=\"0 0 {w} {h}\">",
        w = size.width,
        h = size.height
    );
    let _ = write!(
        out,
        "<style>\n\
         @font-face {{ font-family: \"Kodevi Mono\"; src: url(data:font/ttf;base64,{}); }}\n\
         @font-face {{ font-family: \"Kodevi Sans\"; src: url(data:font/ttf;base64,{}); }}\n\
         text {{ white-space: pre; }}\n\
         .k {{ font-family: \"Kodevi Mono\", \"JetBrains Mono\", Consolas, monospace; font-size: {TEXT_SIZE}px; }}\n\
         .s {{ font-family: \"Kodevi Sans\", \"IBM Plex Sans\", \"Segoe UI\", sans-serif; font-weight: 500; }}\n\
         </style>\n",
        base64(fonts::CODE_FILES[0]),
        base64(fonts::UI_FILES[1]),
    );
    let _ = writeln!(
        out,
        "<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>"
    );

    if let Some(header) = header {
        svg_header(&mut out, header, size.width);
    }

    let wire = hex(color(p.muted_text));
    for w in &layout.wires {
        if w.points.len() < 2 {
            continue;
        }
        let points: Vec<String> = w
            .points
            .iter()
            .map(|&(x, y)| {
                let (x, y) = at(x, y);
                format!("{x},{y}")
            })
            .collect();
        let _ = writeln!(
            out,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{wire}\" stroke-width=\"1.5\"/>",
            points.join(" ")
        );
        if w.arrow {
            let (tx, ty) = at(
                w.points[w.points.len() - 1].0,
                w.points[w.points.len() - 1].1,
            );
            let (fx, fy) = at(
                w.points[w.points.len() - 2].0,
                w.points[w.points.len() - 2].1,
            );
            let (dx, dy) = (tx - fx, ty - fy);
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let (ux, uy) = (dx / len, dy / len);
            let size = 7.0;
            let (bx, by) = (tx - ux * size, ty - uy * size);
            let _ = writeln!(
                out,
                "<polygon points=\"{tx},{ty} {},{} {},{}\" fill=\"{wire}\"/>",
                bx - uy * size * 0.55,
                by + ux * size * 0.55,
                bx + uy * size * 0.55,
                by - ux * size * 0.55
            );
        }
    }
    for &(x, y) in &layout.dots {
        let (x, y) = at(x, y);
        let _ = writeln!(
            out,
            "<circle cx=\"{x}\" cy=\"{y}\" r=\"3\" fill=\"{wire}\"/>"
        );
    }
    for label in &layout.labels {
        let tint = if label.text == t!("diyagram.evet") {
            p.success
        } else if label.text == t!("diyagram.hayir") {
            p.error
        } else {
            p.muted_text
        };
        let (x, y) = at(label.x, label.y);
        // The screen places the text's top here; IBM Plex Sans's baseline
        // is 1.025 em below it.
        let _ = writeln!(
            out,
            "<text class=\"s\" x=\"{x}\" y=\"{}\" font-size=\"12\" fill=\"{}\">{}</text>",
            y + 12.0 * 1.025,
            hex(color(tint)),
            escape(label.text)
        );
    }
    for note in &layout.notes {
        let [a, b] = note.link;
        let (ax, ay) = at(a.0, a.1);
        let (bx, by) = at(b.0, b.1);
        let _ = writeln!(
            out,
            "<line x1=\"{ax}\" y1=\"{ay}\" x2=\"{bx}\" y2=\"{by}\" stroke=\"{wire}\" \
             stroke-width=\"1.2\" stroke-dasharray=\"4 3\"/>"
        );
        let points: Vec<String> = note
            .bracket()
            .iter()
            .map(|&(x, y)| {
                let (x, y) = at(x, y);
                format!("{x},{y}")
            })
            .collect();
        let _ = writeln!(
            out,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{wire}\" stroke-width=\"1.5\"/>",
            points.join(" ")
        );
        for (line, x, y) in note.line_starts(18.0) {
            let (x, y) = at(x, y);
            let _ = writeln!(
                out,
                "<text class=\"k\" x=\"{x}\" y=\"{y}\" dominant-baseline=\"central\" \
                 fill=\"{wire}\">{}</text>",
                escape(line)
            );
        }
    }
    let paper = hex(color(p.editor));
    for b in &layout.boxes {
        let node = &diagram.nodes[b.node];
        let tint = shape_tint(p, node.shape);
        let (x, y) = at(b.x, b.y);
        let shape = match outline(node.shape, x, y, b.w, b.h, 1.0) {
            Outline::Rounded { radius } => format!(
                "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" rx=\"{radius}\"",
                b.w, b.h
            ),
            Outline::Polygon(points) => {
                let points: Vec<String> =
                    points.iter().map(|(px, py)| format!("{px},{py}")).collect();
                format!("<polygon points=\"{}\"", points.join(" "))
            }
        };
        // A white base, the tint at 16 % over it, and the outline.
        let _ = writeln!(out, "{shape} fill=\"{paper}\"/>");
        let _ = writeln!(
            out,
            "{shape} fill=\"{}\" fill-opacity=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
            hex(tint),
            kodevi_theme::SHAPE_FILL_ALPHA,
            hex(tint)
        );
        if node.shape == Shape::Subprogram {
            for bx in [x + SUBPROGRAM_BAR, x + b.w - SUBPROGRAM_BAR] {
                let _ = writeln!(
                    out,
                    "<line x1=\"{bx}\" y1=\"{y}\" x2=\"{bx}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                    y + b.h,
                    hex(tint)
                );
            }
        }
        let line_h = 18.0;
        let total = (b.lines.len() + b.note.len()) as f32 * line_h;
        let mut ty = y + b.h / 2.0 - total / 2.0 + line_h / 2.0;
        let cx = x + b.w / 2.0;
        for (i, line) in b.lines.iter().chain(&b.note).enumerate() {
            let fill = if i >= b.lines.len() {
                p.muted_text
            } else {
                p.text
            };
            let _ = writeln!(
                out,
                "<text class=\"k\" x=\"{cx}\" y=\"{ty}\" text-anchor=\"middle\" \
                 dominant-baseline=\"central\" fill=\"{}\">{}</text>",
                hex(color(fill)),
                escape(line)
            );
            ty += line_h;
        }
    }
    out.push_str("</svg>\n");
    out
}

/// The header of an SVG, laid out like [`header_view`].
fn svg_header(out: &mut String, header: &Header, width: f32) {
    let p = style::palette(THEME);
    let text_color = hex(color(p.text));
    let muted = hex(color(p.muted_text));
    let line = hex(color(p.strong_border));
    let title = if header.title.is_empty() {
        t!("disa-aktar.baslik-yok")
    } else {
        header.title.as_str()
    };
    let right = width - MARGIN;
    let _ = writeln!(
        out,
        "<text class=\"s\" x=\"{MARGIN}\" y=\"{}\" font-size=\"17\" font-weight=\"600\" fill=\"{text_color}\">{}</text>",
        MARGIN + 22.0,
        escape(title)
    );
    let mut field = |words: &str, value: &str, x: f32, end: f32, y: f32| {
        let _ = writeln!(
            out,
            "<text class=\"s\" x=\"{x}\" y=\"{y}\" font-size=\"11\" font-weight=\"400\" fill=\"{muted}\">{}</text>",
            escape(words)
        );
        let start = x + words.chars().count() as f32 * 6.2 + 8.0;
        let _ = writeln!(
            out,
            "<text class=\"s\" x=\"{start}\" y=\"{}\" font-size=\"13\" fill=\"{text_color}\">{}</text>",
            y - 1.0,
            escape(value)
        );
        let _ = writeln!(
            out,
            "<line x1=\"{start}\" y1=\"{}\" x2=\"{end}\" y2=\"{}\" stroke=\"{line}\" stroke-width=\"1\"/>",
            y + 4.0,
            y + 4.0
        );
    };
    let first = MARGIN + 22.0;
    field(
        t!("disa-aktar.tarih"),
        &header.date,
        right - 150.0,
        right,
        first,
    );
    let second = first + 32.0;
    field(
        t!("disa-aktar.no"),
        &header.number,
        right - 90.0,
        right,
        second,
    );
    field(
        t!("disa-aktar.sinif"),
        &header.class,
        right - 90.0 - 16.0 - 110.0,
        right - 90.0 - 16.0,
        second,
    );
    field(
        t!("disa-aktar.ad-soyad"),
        &header.name,
        MARGIN,
        right - 90.0 - 16.0 - 110.0 - 16.0,
        second,
    );
    let rule = MARGIN + HEADER_HEIGHT - 12.0;
    let _ = writeln!(
        out,
        "<line x1=\"{MARGIN}\" y1=\"{rule}\" x2=\"{right}\" y2=\"{rule}\" stroke=\"{}\" stroke-width=\"1\"/>",
        hex(color(p.border))
    );
}

fn hex(c: iced::Color) -> String {
    let [r, g, b, _] = c.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Today's date on the local clock (see [`crate::clock`]), as
/// `GG.AA.YYYY`. The student can change it before saving.
pub fn today() -> String {
    let (year, month, day) = civil(crate::clock::local_days());
    kodevi_i18n::format::date(year, month, day)
}

/// The calendar date of a day counted from 1970-01-01 (Howard Hinnant's
/// algorithm).
fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kodevi_akis::chart::chart;
    use kodevi_akis::layout::{Metrics, Words, layout};

    fn sample() -> (Diagram, Layout) {
        let source = "n = int(input(\"Kaça kadar? \"))\ntoplam = 0\nfor i in range(1, n + 1):\n    toplam += i\nif toplam > 10:\n    print(\"Büyük\", toplam)\nelse:\n    print(\"Küçük\")\n";
        let chart = chart(source);
        let diagram = chart.diagrams[0].clone();
        let layout = layout(&diagram, Words::Turkish, Metrics::default());
        (diagram, layout)
    }

    fn header() -> Header {
        Header {
            title: "Toplam <1..n> & ötesi".to_string(),
            name: "Öğrenci Şahin".to_string(),
            class: "9-A".to_string(),
            number: "42".to_string(),
            date: "14.12.2026".to_string(),
        }
    }

    #[test]
    fn base64_matches_the_rfc_examples() {
        for (input, output) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), output);
        }
    }

    #[test]
    fn days_become_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(19_723), (2024, 1, 1));
        assert_eq!(civil(20_801), (2026, 12, 14));
        assert_eq!(civil(-1), (1969, 12, 31));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }

    #[test]
    fn a_png_has_the_diagram_and_the_header() {
        let (diagram, layout) = sample();
        let header = header();
        let bytes = export(
            Format::Png,
            &diagram,
            &layout,
            Some(&header),
            PngOptions::default(),
        )
        .unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(&bytes));
        let reader = decoder.read_info().unwrap();
        let info = reader.info();
        let size = picture_size(&layout, Some(&header));
        assert_eq!(info.width, (size.width * PNG_SCALE) as u32);
        assert_eq!(info.height, (size.height * PNG_SCALE) as u32);
        assert_eq!(info.color_type, png::ColorType::Rgb);
    }

    #[test]
    fn a_big_or_see_through_png() {
        let (diagram, layout) = sample();
        let decode = |options: PngOptions| {
            let bytes = export(Format::Png, &diagram, &layout, None, options).unwrap();
            let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
                .read_info()
                .unwrap();
            let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
            let info = reader.next_frame(&mut pixels).unwrap();
            pixels.truncate(info.buffer_size());
            (info, pixels)
        };
        let (normal, _) = decode(PngOptions::default());
        let (big, _) = decode(PngOptions {
            size: PngSize::Buyuk,
            transparent: false,
        });
        assert_eq!(big.width, normal.width * 2);
        assert_eq!(big.height, normal.height * 2);

        let (clear, pixels) = decode(PngOptions {
            size: PngSize::Normal,
            transparent: true,
        });
        assert_eq!(clear.color_type, png::ColorType::Rgba);
        let px = |x: u32, y: u32| {
            let i = ((y * clear.width + x) * 4) as usize;
            [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
        };
        // The corner is empty; the symbols keep their own solid fill.
        assert_eq!(px(0, 0)[3], 0);
        assert!(pixels.chunks(4).any(|p| p[3] == 255));
        // Soft edges are stored with straight alpha: a half-covered dark
        // line keeps its dark colour instead of turning black.
        assert_eq!(straight_alpha_of([50, 50, 50, 128]), [100, 100, 100, 128]);
    }

    fn straight_alpha_of(p: [u8; 4]) -> [u8; 4] {
        let picture = crate::snapshot::Picture {
            width: 1,
            height: 1,
            rgba: p.to_vec(),
        };
        let bytes = picture.png(true).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap();
        let mut out = vec![0; 4];
        reader.next_frame(&mut out).unwrap();
        [out[0], out[1], out[2], out[3]]
    }

    #[test]
    fn a_huge_png_is_drawn_smaller_rather_than_too_big() {
        let small = Size::new(800.0, 600.0);
        assert_eq!(png_scale(small, 4.0), 4.0);
        let huge = Size::new(1_500.0, 20_000.0);
        let scale = png_scale(huge, 4.0);
        assert!((1.0..4.0).contains(&scale), "{scale}");
        assert!(huge.width * huge.height * scale * scale <= MAX_PIXELS * 1.001);
    }

    #[test]
    fn a_pdf_is_one_a4_page_with_the_picture() {
        let (diagram, layout) = sample();
        let bytes = export(
            Format::Pdf,
            &diagram,
            &layout,
            Some(&header()),
            PngOptions::default(),
        )
        .unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.ends_with("%%EOF\n"));
        assert!(text.contains("/MediaBox [0 0 595 842]"), "upright A4");
        assert!(text.contains("/Width 1488 /Height 2105"), "180 dpi");
        assert!(text.contains("/Predictor 15"));
        // The cross-reference table points at each object (byte offsets).
        let tail = &bytes[bytes.len() - 40..];
        let tail = String::from_utf8_lossy(tail);
        let xref: usize = tail
            .rsplit("startxref\n")
            .next()
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let table = String::from_utf8(bytes[xref..].to_vec()).unwrap();
        assert!(table.starts_with("xref\n0 7\n"));
        for (i, line) in table.lines().skip(3).take(6).enumerate() {
            let offset: usize = line[..10].parse().unwrap();
            assert!(
                bytes[offset..].starts_with(format!("{} 0 obj", i + 1).as_bytes()),
                "object {}",
                i + 1
            );
        }
        // Nothing personal in the file's own details.
        assert!(!text.contains("Öğrenci") && !text.contains("/Author"));
    }

    #[test]
    fn notes_are_in_the_svg_and_the_png() {
        let c = chart("toplam = 0  # başlangıç <0>\nprint(toplam)\n");
        let layout = layout(&c.diagrams[0], Words::Turkish, Metrics::default());
        assert_eq!(layout.notes.len(), 1);
        let svg = svg(&c.diagrams[0], &layout, None);
        assert!(svg.contains(">başlangıç &lt;0&gt;</text>"), "{svg}");
        assert!(svg.contains("stroke-dasharray=\"4 3\""));
        assert_eq!(svg.matches("<text").count(), svg.matches("</text>").count());
        // The PNG is drawn by the same canvas as the screen: the note's
        // place is not white.
        let picture = picture(&c.diagrams[0], &layout, None, PngOptions::default()).unwrap();
        let note = &layout.notes[0];
        let scale = picture.width as f32 / picture_size(&layout, None).width;
        let inked = (0..note.w as u32)
            .flat_map(|dx| (0..note.h as u32).map(move |dy| (dx, dy)))
            .filter(|&(dx, dy)| {
                let x = ((MARGIN + note.x + dx as f32) * scale) as usize;
                let y = ((MARGIN + note.y + dy as f32) * scale) as usize;
                picture.rgba[(y * picture.width as usize + x) * 4] < 200
            })
            .count();
        assert!(inked > 30, "only {inked} dark pixels where the note is");
    }

    /// A program long enough that one page would show it too small.
    fn tall() -> (Diagram, Layout) {
        let code: String = (0..30)
            .map(|i| format!("print('Satır {i}')\n"))
            .chain(["for i in range(3):\n    print(i)\n".to_string()])
            .collect();
        let c = chart(&code);
        let l = layout(&c.diagrams[0], Words::Turkish, Metrics::default());
        (c.diagrams[0].clone(), l)
    }

    #[test]
    fn a_tall_diagram_goes_on_several_pages() {
        let (diagram, layout) = tall();
        assert!(page(&layout, true).1 < MIN_PAGE_ZOOM);
        let bytes = pdf(&diagram, &layout, Some(&header())).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let count: usize = text
            .split("/Type /Pages /Kids [")
            .nth(1)
            .and_then(|rest| rest.split("/Count ").nth(1))
            .and_then(|rest| rest.split(' ').next())
            .and_then(|n| n.parse().ok())
            .unwrap();
        assert!(count >= 2, "{count} pages");
        assert_eq!(text.matches("/Type /Page ").count(), count);
        assert_eq!(text.matches("/Subtype /Image").count(), count);
        // Every object the table lists is where it says.
        let table = &text[text.rfind("\nxref\n").unwrap() + 1..];
        let objects = 3 + 3 * count;
        assert!(
            table.starts_with(&format!("xref\n0 {}\n", objects + 1)),
            "{table}"
        );
        for (i, line) in table.lines().skip(3).take(objects).enumerate() {
            let offset: usize = line[..10].parse().unwrap();
            assert!(
                bytes[offset..].starts_with(format!("{} 0 obj", i + 1).as_bytes()),
                "object {}",
                i + 1
            );
        }
        // A short diagram stays one page.
        let (diagram, layout) = sample();
        let text = String::from_utf8_lossy(&pdf(&diagram, &layout, None).unwrap()).into_owned();
        assert!(text.contains("/Count 1 "));
    }

    #[test]
    fn a_wide_diagram_lies_down_on_the_page() {
        let wide = Layout {
            width: 1400.0,
            height: 500.0,
            ..Layout::default()
        };
        assert_eq!(page(&wide, true).0, Size::new(842.0, 595.0));
        let tall = Layout {
            width: 300.0,
            height: 2000.0,
            ..Layout::default()
        };
        let (size, zoom) = page(&tall, true);
        assert_eq!(size, A4);
        assert!(zoom < 1.0);
        let small = Layout {
            width: 200.0,
            height: 200.0,
            ..Layout::default()
        };
        assert_eq!(page(&small, false).1, 1.0, "never larger than on screen");
    }

    #[test]
    fn an_svg_is_a_drawing_with_its_fonts() {
        let (diagram, layout) = sample();
        let svg = svg(&diagram, &layout, Some(&header()));
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("@font-face"));
        // Every symbol and its text, escaped.
        assert_eq!(
            svg.matches("fill-opacity=\"0.16\"").count(),
            layout.boxes.len()
        );
        assert!(svg.contains("Toplam &lt;1..n&gt; &amp; ötesi"));
        assert!(svg.contains("Öğrenci Şahin"));
        assert!(svg.contains(">Evet<") && svg.contains(">Hayır<"));
        assert!(svg.contains("Oku: n (tam sayı)"), "{svg}");
        // Balanced tags: every opened text element is closed.
        assert_eq!(svg.matches("<text").count(), svg.matches("</text>").count());
    }

    /// Wider than an upright page allows at 60 %, and too tall for one
    /// page on its side.
    fn wide_and_tall() -> (Diagram, Layout) {
        let mut code = String::from(
            "puan = int(input('Puan? '))\nif puan >= 85:\n    print('Pekiyi')\nelif puan >= 70:\n    print('İyi')\nelif puan >= 50:\n    print('Orta')\nelse:\n    print('Geliştirmeli')\n",
        );
        for i in 0..24 {
            code.push_str(&format!("print('Satır {i}')\n"));
        }
        let c = chart(&code);
        let l = layout(&c.diagrams[0], Words::Turkish, Metrics::default());
        (c.diagrams[0].clone(), l)
    }

    #[test]
    fn a_wide_and_tall_diagram_gets_pages_on_their_side() {
        let (diagram, layout) = wide_and_tall();
        let upright = (A4.width - 2.0 * PAGE_MARGIN) / layout.width;
        let sideways = (A4.height - 2.0 * PAGE_MARGIN) / layout.width;
        assert!(
            upright < MIN_PAGE_ZOOM && sideways >= MIN_PAGE_ZOOM,
            "{}",
            layout.width
        );
        assert!(page(&layout, true).1 < MIN_PAGE_ZOOM);
        let bytes = pdf(&diagram, &layout, Some(&header())).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let pages = text.matches("/Type /Page ").count();
        assert!(pages >= 2, "{pages} pages");
        assert_eq!(
            text.matches("/MediaBox [0 0 842 595]").count(),
            pages,
            "all on their side"
        );
        // A diagram that fits upright pages keeps them.
        let (diagram, layout) = tall();
        let text = String::from_utf8_lossy(&pdf(&diagram, &layout, None).unwrap()).into_owned();
        assert!(!text.contains("/MediaBox [0 0 842 595]"));
    }

    /// Writes one file of each kind to `target/disa-aktar/`, to look at by
    /// hand: `cargo test -p kodevi-ui --lib write_samples -- --ignored`.
    #[test]
    #[ignore = "writes files to look at by hand"]
    fn write_samples() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/disa-aktar");
        std::fs::create_dir_all(&folder).unwrap();
        let (diagram, layout) = sample();
        let blank = Header {
            title: "toplam.py".to_string(),
            date: today(),
            ..Header::default()
        };
        for format in Format::ALL {
            for (name, header) in [
                ("bos", Some(&blank)),
                ("dolu", Some(&header())),
                ("yalin", None),
            ] {
                let bytes =
                    export(format, &diagram, &layout, header, PngOptions::default()).unwrap();
                let path = folder.join(format!("ornek-{name}.{}", format.extension()));
                std::fs::write(path, bytes).unwrap();
            }
        }
        let options = PngOptions {
            size: PngSize::Buyuk,
            transparent: true,
        };
        let bytes = export(Format::Png, &diagram, &layout, Some(&blank), options).unwrap();
        std::fs::write(folder.join("ornek-buyuk-saydam.png"), bytes).unwrap();
        // Açıklama notes on every kind of symbol.
        let source = include_str!("../../kodevi-akis/golden/programlar/aciklama.py");
        let c = chart(&source.replace("\r\n", "\n"));
        let laid = kodevi_akis::layout::layout(&c.diagrams[0], Words::Turkish, Metrics::default());
        for format in Format::ALL {
            let bytes = export(format, &c.diagrams[0], &laid, None, PngOptions::default()).unwrap();
            let path = folder.join(format!("aciklama.{}", format.extension()));
            std::fs::write(path, bytes).unwrap();
        }
        let (diagram, layout) = tall();
        let bytes = pdf(&diagram, &layout, Some(&header())).unwrap();
        std::fs::write(folder.join("uzun.pdf"), bytes).unwrap();
        let source = include_str!("../../../examples/sayi-tahmin.py").replace("\r\n", "\n");
        let c = chart(&source);
        let laid = kodevi_akis::layout::layout(&c.diagrams[0], Words::Turkish, Metrics::default());
        let bytes = pdf(&c.diagrams[0], &laid, Some(&header())).unwrap();
        std::fs::write(folder.join("sayi-tahmin.pdf"), bytes).unwrap();
        let (diagram, layout) = wide_and_tall();
        let bytes = pdf(&diagram, &layout, Some(&header())).unwrap();
        std::fs::write(folder.join("genis-ve-uzun.pdf"), bytes).unwrap();
    }
}
