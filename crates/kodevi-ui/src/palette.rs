//! The command palette (Ctrl+Shift+P or F1): every command with its
//! shortcut, filtered as the student types. It doubles as the shortcut cheat
//! sheet: opening it with nothing typed lists them all.

use iced::widget::{Id, column, container, mouse_area, opaque, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Fill, Length, Task};
use kodevi_akis::layout::Words;
use kodevi_i18n::{fold_loose, t};
use kodevi_theme::ThemeKind;

use crate::app::{BottomTab, Kodevi, Message, Panel, SizeChange};
use crate::code_view::{Action, Command};
use crate::flow::{FlowMessage, Mode};
use crate::fonts;
use crate::style::{self, color, metrics};

const WIDTH: f32 = 560.0;
/// Rows shown before the list scrolls.
const VISIBLE_ROWS: usize = 10;
/// Space between two rows of the list.
const ROW_GAP: f32 = 1.0;

fn row_height() -> f32 {
    metrics().row_height + metrics().space(2)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Palette {
    pub query: String,
    /// Index into the filtered list.
    pub selected: usize,
}

/// One command in the list.
#[derive(Debug, Clone)]
pub struct Entry {
    pub label: &'static str,
    /// Key caps separated by spaces; empty when there is no shortcut.
    pub keys: &'static str,
    /// Other words that should find it.
    pub also: &'static str,
    pub message: Message,
}

pub fn input_id() -> Id {
    Id::new("kodevi-komutlar")
}

pub fn focus_input() -> Task<Message> {
    iced::widget::operation::focus(input_id())
}

/// Every command that makes sense now. Editing commands need an open file.
pub fn commands(app: &Kodevi) -> Vec<Entry> {
    let entry = |label, keys, also, message| Entry {
        label,
        keys,
        also,
        message,
    };
    let mut list = vec![
        entry(t!("komut.yeni-dosya"), "Ctrl N", "dosya", Message::NewFile),
        entry(
            t!("komut.dosya-ac"),
            "Ctrl O",
            "dosya program",
            Message::OpenFile,
        ),
    ];
    if let Some(doc) = app.active_document() {
        let id = doc.id;
        let edit = |c: Command| Message::Editor(id, Action::Command(c));
        list.extend([
            entry(t!("komut.calistir"), "F5", "başlat", Message::Run),
            entry(t!("komut.durdur"), "Shift F5", "bitir kes", Message::Stop),
            entry(
                t!("komut.gorunum"),
                "Ctrl Shift A",
                "akış diyagramı kod görünüm mod",
                Message::Flow(FlowMessage::ToggleMode),
            ),
            entry(
                if app.preview {
                    t!("komut.onizleme-gizle")
                } else {
                    t!("komut.onizleme-goster")
                },
                "",
                "akış diyagramı küçük önizleme yan panel",
                Message::PreviewToggle,
            ),
            entry(
                if app.suggesting.on {
                    t!("komut.oneriler-kapat")
                } else {
                    t!("komut.oneriler-ac")
                },
                "",
                "öneri tamamla otomatik tamamlama yazarken liste",
                Message::SetSuggestions(!app.suggesting.on),
            ),
            entry(
                t!("komut.adim-adim"),
                "F10",
                "satır satır hata ayıkla izle değişken",
                Message::Step,
            ),
            entry(t!("komut.kaydet"), "Ctrl S", "kayıt", Message::Save),
            entry(
                t!("komut.farkli-kaydet"),
                "Ctrl Shift S",
                "",
                Message::SaveAs,
            ),
            entry(
                t!("komut.python-kaydet"),
                "",
                "py python dosyası uzantı farklı kaydet",
                Message::SaveAsPython,
            ),
            entry(
                t!("komut.son-calisan"),
                "",
                "sürüm geri dön önceki eski hatasız",
                Message::LastWorkingPreview,
            ),
            entry(
                t!("komut.kod-resmi-kaydet"),
                "",
                "png fotoğraf ekran görüntüsü paylaş ödev",
                Message::CodeImageSave,
            ),
            entry(
                t!("komut.kod-resmi-kopyala"),
                "",
                "png fotoğraf görüntü pano yapıştır",
                Message::CodeImageCopy,
            ),
            entry(
                t!("komut.hizli-dene"),
                "",
                "deneme hesap hesapla python",
                Message::SelectBottomTab(BottomTab::HizliDene),
            ),
            entry(
                if app.bottom_open {
                    t!("komut.alt-kart-gizle")
                } else {
                    t!("komut.alt-kart-goster")
                },
                "",
                "çıktı sonuç alt panel terminal konsol",
                Message::ToggleBottomPanel,
            ),
            entry(t!("komut.geri-al"), "Ctrl Z", "", edit(Command::Undo)),
            entry(t!("komut.yinele"), "Ctrl Y", "", edit(Command::Redo)),
            entry(
                t!("komut.tumunu-sec"),
                "Ctrl A",
                "",
                edit(Command::SelectAll),
            ),
            entry(t!("komut.bul"), "Ctrl F", "ara", Message::FindOpen(false)),
            entry(
                t!("komut.degistir"),
                "Ctrl H",
                "bul ara",
                Message::FindOpen(true),
            ),
            entry(t!("komut.satira-git"), "Ctrl G", "", Message::GoToOpen),
            entry(
                t!("komut.yorum"),
                "Ctrl /",
                "#",
                edit(Command::ToggleComment),
            ),
            entry(
                t!("komut.yukari-tasi"),
                "Alt ↑",
                "",
                edit(Command::MoveLines(true)),
            ),
            entry(
                t!("komut.asagi-tasi"),
                "Alt ↓",
                "",
                edit(Command::MoveLines(false)),
            ),
            entry(
                t!("komut.cogalt"),
                "Shift Alt ↓",
                "kopyala",
                edit(Command::DuplicateLines(false)),
            ),
            entry(
                t!("komut.satiri-sil"),
                "Ctrl Shift K",
                "",
                edit(Command::DeleteLines),
            ),
            entry(
                t!("komut.sonrakini-sec"),
                "Ctrl D",
                "imleç",
                edit(Command::SelectNext),
            ),
            entry(
                t!("komut.girinti-azalt"),
                "Shift Tab",
                "tab sekme",
                edit(Command::Dedent),
            ),
        ]);
        if !app.trace.is_empty() {
            list.push(entry(
                t!("komut.iz-tablosu"),
                "",
                "adım adım değişken tablo",
                Message::SelectBottomTab(BottomTab::IzTablosu),
            ));
        }
        if app.mode == Mode::Akis {
            let (label, words) = match app.words {
                Words::Turkish => (t!("komut.akis-python"), Words::Python),
                Words::Python => (t!("komut.akis-turkce"), Words::Turkish),
            };
            list.extend([
                entry(
                    t!("komut.disa-aktar"),
                    "",
                    "png pdf svg resim kaydet ödev dışa aktar",
                    Message::Flow(FlowMessage::ExportOpen),
                ),
                entry(
                    label,
                    "",
                    "akış yazı dil türkçe python",
                    Message::Flow(FlowMessage::SetWords(words)),
                ),
            ]);
        }
    }
    list.extend([
        entry(
            t!("komut.buyut"),
            "Ctrl +",
            "yazı boyutu yakınlaştır zoom font",
            Message::CodeSize(SizeChange::Larger),
        ),
        entry(
            t!("komut.kucult"),
            "Ctrl -",
            "yazı boyutu uzaklaştır zoom font",
            Message::CodeSize(SizeChange::Smaller),
        ),
        entry(
            t!("komut.boyut-sifirla"),
            "Ctrl 0",
            "yazı boyutu",
            Message::CodeSize(SizeChange::Reset),
        ),
        entry(
            t!("komut.tema"),
            "",
            "tema gece gündüz karanlık koyu açık renk",
            Message::NextTheme,
        ),
        entry(
            t!("komut.hatalar"),
            "Ctrl Shift M",
            "panel hata hatalar defter",
            Message::TogglePanel(Panel::Hatalar),
        ),
        entry(
            t!("komut.hosgeldin"),
            "",
            "başlangıç örnek",
            Message::ShowWelcome,
        ),
        entry(
            t!("komut.rehber"),
            "Ctrl Shift R",
            "python yardım başvuru sözlük",
            Message::TogglePanel(Panel::Rehber),
        ),
        entry(
            t!("komut.alistirmalar"),
            "Ctrl Shift L",
            "ödev görev soru pratik kontrol",
            Message::TogglePanel(Panel::Alistirmalar),
        ),
        entry(
            t!("komut.hakkinda"),
            "",
            "sürüm lisans versiyon teşekkür",
            Message::AboutOpen,
        ),
        entry(
            t!("komut.tanitim"),
            "",
            "yardım başlangıç ilk nasıl öğren",
            Message::TourStart,
        ),
        entry(
            t!("komut.sunum"),
            "F11",
            "projeksiyon tahta büyüt sınıf",
            Message::TogglePresentation,
        ),
        entry(
            t!("komut.ayarlar"),
            "Ctrl ,",
            "girinti tema yazı boyutu font",
            Message::TogglePanel(Panel::Ayarlar),
        ),
    ]);
    // The two buttons a card offers only now and then: reachable from the
    // keyboard too (D-161).
    if app.crash_fix_ready() {
        let previewing = app.crash.as_ref().is_some_and(|c| c.fix_open);
        list.push(if previewing {
            entry(
                t!("komut.duzelt-uygula"),
                "",
                "hata düzelt onar uygula evet",
                Message::CrashFixApply,
            )
        } else {
            entry(
                t!("komut.duzelt"),
                "",
                "hata düzelt onar kart öneri",
                Message::CrashFixPreview,
            )
        });
    }
    if app.exercise.is_some() {
        list.push(entry(
            t!("komut.kontrol-et"),
            "",
            "alıştırma ödev denetle cevap test",
            Message::ExerciseCheck,
        ));
    }
    if app.can_update() {
        list.push(entry(
            t!("komut.guncelleme"),
            "",
            "yeni sürüm indir",
            Message::CheckUpdates,
        ));
    }
    // Same as the window's ×: saves, and asks only about what cannot be
    // saved (D-126).
    list.push(entry(
        t!("komut.kapat"),
        "Alt F4",
        "çık çıkış kapat bitir pencere",
        Message::CloseRequested(iced::window::Id::unique()),
    ));
    list
}

/// The commands that hold every typed word, best first: every word a whole
/// word of the name, then of the name or the extra words, then starting a
/// word of the name, then of the extra words, then (only when nothing
/// starts with them) anywhere. Within a level a name that starts with the
/// words comes first, then the list order (D-106).
/// Case and Turkish letters do not matter: `calistir` finds Çalıştır.
pub fn filtered(app: &Kodevi, query: &str) -> Vec<Entry> {
    let words: Vec<String> = query.split_whitespace().map(fold_loose).collect();
    let mut scored: Vec<((u8, u8), Entry)> = commands(app)
        .into_iter()
        .filter_map(|e| {
            let label = fold_loose(e.label);
            let all = format!("{label} {}", fold_loose(e.also));
            let in_label: Vec<&str> = label.split(|c: char| !c.is_alphanumeric()).collect();
            let in_all: Vec<&str> = all.split(|c: char| !c.is_alphanumeric()).collect();
            let every = |test: &dyn Fn(&str) -> bool| words.iter().all(|w| test(w));
            let level = if every(&|w| in_label.contains(&w)) {
                0
            } else if every(&|w| in_all.contains(&w)) {
                1
            } else if every(&|w| starts_a_word(&label, w)) {
                2
            } else if every(&|w| starts_a_word(&all, w)) {
                3
            } else if every(&|w| all.contains(w)) {
                4
            } else {
                return None;
            };
            // Within a level, a name that starts with the words first.
            let name_first = u8::from(!every(&|w| starts_a_word(&label, w)));
            Some(((level, name_first), e))
        })
        .collect();
    // `sort_by_key` is stable, so the list order stays within a score.
    scored.sort_by_key(|(score, _)| *score);
    if scored.first().is_some_and(|((level, _), _)| *level < 4) {
        scored.retain(|((level, _), _)| *level < 4);
    }
    scored.into_iter().map(|(_, e)| e).collect()
}

/// Whether `part` appears in `text` at the start of a word.
fn starts_a_word(text: &str, part: &str) -> bool {
    text.match_indices(part).any(|(at, _)| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric())
    })
}

/// The palette over a dimmed window, near the top.
pub fn view(app: &Kodevi) -> Option<Element<'_, Message>> {
    let palette = app.palette.as_ref()?;
    let m = metrics();
    let p = style::palette(app.theme);
    let entries = filtered(app, &palette.query);

    let input = text_input(t!("komut.ipucu"), &palette.query)
        .id(input_id())
        .on_input(Message::PaletteQuery)
        .on_submit(Message::PaletteRun(palette.selected))
        .size(m.ui_font_size + 2.0)
        .padding([m.space(2), m.space(3)])
        .style(style::search_field(app.theme));

    let rows: Vec<Element<'_, Message>> = if entries.is_empty() {
        vec![
            container(
                text(t!("komut.yok"))
                    .size(m.ui_font_size)
                    .style(style::text_color(color(p.muted_text))),
            )
            .padding([m.space(2), m.space(3)])
            .into(),
        ]
    } else {
        entries
            .iter()
            .enumerate()
            .map(|(index, entry)| row_view(app.theme, entry, index, index == palette.selected))
            .collect()
    };
    let shown = rows.len().clamp(1, VISIBLE_ROWS) as f32;
    let list_height = row_height() * shown + ROW_GAP * (shown - 1.0);
    // Room on the right, so the scrollbar never covers the key caps.
    let list = scrollable(
        column(rows)
            .spacing(ROW_GAP)
            .padding(iced::Padding::default().right(m.space(3))),
    )
    .id(list_id())
    .height(Length::Fixed(list_height));

    let card = container(
        column![
            input,
            list,
            text(t!("komut.alt-bilgi"))
                .size(m.ui_font_size - 1.0)
                .style(style::text_color(color(p.muted_text))),
        ]
        .spacing(m.space(2)),
    )
    .padding(m.space(3))
    .width(Length::Fixed(WIDTH))
    .style(style::floating(app.theme));

    let backdrop = container(card)
        .width(Fill)
        .height(Fill)
        .align_x(Alignment::Center)
        .padding([m.space(12), m.space(4)])
        .style(style::surface(
            Color {
                a: 0.35,
                ..Color::BLACK
            },
            None,
            0.0,
        ));
    Some(opaque(mouse_area(backdrop).on_press(Message::PaletteClose)))
}

pub fn list_id() -> Id {
    Id::new("kodevi-komut-listesi")
}

/// Scrolls the list so the selected row is on screen.
pub fn reveal(selected: usize) -> Task<Message> {
    let row_height = row_height() + ROW_GAP;
    let first_visible = (selected + 1).saturating_sub(VISIBLE_ROWS);
    iced::widget::operation::scroll_to(
        list_id(),
        iced::widget::operation::AbsoluteOffset {
            x: None,
            y: Some(first_visible as f32 * row_height),
        },
    )
}

fn row_view(
    theme: ThemeKind,
    entry: &Entry,
    index: usize,
    selected: bool,
) -> Element<'static, Message> {
    let m = metrics();
    let p = style::palette(theme);
    let keys: Element<'static, Message> = if entry.keys.is_empty() {
        iced::widget::Space::new().into()
    } else {
        row(entry.keys.split(' ').map(|k| {
            container(
                text(k)
                    .size(m.ui_font_size - 1.0)
                    .font(fonts::CODE)
                    .style(style::text_color(color(p.muted_text))),
            )
            .padding([1.0, m.space(1) + 2.0])
            .style(style::surface(
                color(p.raised),
                Some(color(p.strong_border)),
                m.radius_small,
            ))
            .into()
        }))
        .spacing(m.space(1))
        .into()
    };
    iced::widget::button(
        row![
            text(entry.label).size(m.ui_font_size + 1.0).width(Fill),
            keys,
        ]
        .height(Fill)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Length::Fixed(row_height()))
    .padding([0.0, m.space(3)])
    .style(style::row_button(theme, selected))
    .on_press(Message::PaletteRun(index))
    .into()
}
