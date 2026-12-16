//! Ödev paketi: one `.kodevi-odev` file a teacher hands out, and the same
//! file with the student's answer handed back (docs/ODEV-PAKETI.md,
//! D-072).
//!
//! The file is a ZIP that any ZIP tool can open, but Kodevi writes and
//! reads only a small, strict part of the format: a few named text files,
//! stored without compression. Anything else is refused.

use serde::{Deserialize, Serialize};

use crate::exercise::Exercise;

/// The file extension, without the dot.
pub const EXTENSION: &str = "kodevi-odev";
/// The package format this Kodevi writes and reads.
pub const FORMAT: u32 = 1;
/// A package larger than this is not read.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
/// More entries than this are not read.
const MAX_ENTRIES: usize = 16;

/// The only names a package may hold.
const PACKAGE: &str = "paket.toml";
const TASK: &str = "odev.toml";
const START: &str = "baslangic.py";
const ANSWER: &str = "cevap.py";
const RESULT: &str = "sonuc.toml";
const STUDENT: &str = "ogrenci.toml";
const NAMES: [&str; 6] = [PACKAGE, TASK, START, ANSWER, RESULT, STUDENT];

/// Why a file could not be read as a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Larger than [`MAX_BYTES`].
    TooLarge,
    /// Not a ZIP, or a broken one.
    Broken,
    /// A ZIP made by another program (compressed, encrypted, folders or
    /// other files): Kodevi reads only the packages it writes.
    NotKodevi,
    /// Written by a newer Kodevi.
    Newer,
    /// The task inside is not a valid exercise; the reason.
    BadTask(String),
}

/// What `paket.toml` says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    bicim: u32,
    /// Shown to the student; not enforced.
    #[serde(default, rename = "son-tarih", skip_serializing_if = "Option::is_none")]
    son_tarih: Option<String>,
}

/// The last Kontrol et before the hand-in file was made, as the student's
/// Kodevi saw it. Only a reminder: the teacher checks again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    /// Cases that passed, and all cases.
    pub gecen: usize,
    pub toplam: usize,
    /// The Kodevi version that made the file.
    pub surum: String,
    /// The day it was made, YYYY-MM-DD.
    pub tarih: String,
}

/// What the student typed in the Teslim form, if anything. Never saved on
/// the computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Student {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ad: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sinif: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub no: String,
}

impl Student {
    pub fn is_empty(&self) -> bool {
        self.ad.trim().is_empty() && self.sinif.trim().is_empty() && self.no.trim().is_empty()
    }

    fn trimmed(&self) -> Student {
        Student {
            ad: clean_label(&self.ad, MAX_FIELD),
            sinif: clean_label(&self.sinif, MAX_FIELD),
            no: clean_label(&self.no, MAX_FIELD),
        }
    }
}

/// A field of the Teslim form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudentField {
    Ad,
    Sinif,
    No,
}

impl Student {
    pub fn get(&self, field: StudentField) -> &str {
        match field {
            StudentField::Ad => &self.ad,
            StudentField::Sinif => &self.sinif,
            StudentField::No => &self.no,
        }
    }

    pub fn set(&mut self, field: StudentField, value: String) {
        // Typing keeps its spaces; only characters that could hide or
        // reorder text are dropped.
        let value: String = value
            .chars()
            .filter(|&c| !is_hidden(c))
            .take(MAX_FIELD)
            .collect();
        match field {
            StudentField::Ad => self.ad = value,
            StudentField::Sinif => self.sinif = value,
            StudentField::No => self.no = value,
        }
    }
}

/// Longest name, class or number, in characters.
const MAX_FIELD: usize = 80;
/// Longest due date text, in characters.
const MAX_DUE: usize = 40;

/// A control character, or one that changes text direction or is
/// invisible (zero-width, byte-order mark): text from a package may come
/// from anyone, and these could hide or reorder what the teacher sees.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{2069}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
        )
}

/// Text from a package or a file name, made safe to show on one line:
/// hidden characters dropped, line breaks and runs of spaces turned into
/// one space, and cut to `max` characters with "…".
pub fn clean_label(text: &str, max: usize) -> String {
    let mut out = String::new();
    let mut count = 0;
    let mut space = false;
    for c in text.chars() {
        let c = if c.is_whitespace() || c.is_control() {
            ' '
        } else if is_hidden(c) {
            continue;
        } else {
            c
        };
        if c == ' ' {
            space = !out.is_empty();
            continue;
        }
        if count >= max {
            out.push('…');
            break;
        }
        if space {
            out.push(' ');
            count += 1;
            space = false;
            if count >= max {
                out.pop();
                out.push('…');
                break;
            }
        }
        out.push(c);
        count += 1;
    }
    out
}

/// The path ends in `.kodevi-odev`.
pub fn is_package(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

/// Reads a package file, with the reason in Turkish when it cannot.
/// Blocking.
pub fn load(path: &std::path::Path) -> Result<Package, String> {
    use std::io::Read;
    let name = crate::files::display_name(path);
    let opened = std::fs::File::open(path)
        .map_err(|e| kodevi_i18n::t!("odev.acilamadi", ad = name, hata = e))?;
    // One byte more than allowed tells a too large file apart.
    let mut bytes = Vec::new();
    opened
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| kodevi_i18n::t!("odev.acilamadi", ad = name, hata = e))?;
    if bytes.len() > MAX_BYTES {
        return Err(kodevi_i18n::t!("odev.cok-buyuk", ad = name));
    }
    Package::read(&bytes).map_err(|why| match why {
        ReadError::TooLarge => kodevi_i18n::t!("odev.cok-buyuk", ad = name),
        ReadError::Broken => kodevi_i18n::t!("odev.bozuk", ad = name),
        ReadError::NotKodevi => kodevi_i18n::t!("odev.baska", ad = name),
        ReadError::Newer => kodevi_i18n::t!("odev.yeni", ad = name),
        ReadError::BadTask(reason) => {
            kodevi_i18n::t!("odev.gorev-bozuk", ad = name, neden = reason)
        }
    })
}

/// The file name offered for the hand-in: the package's own name with
/// "-teslim", so it does not replace the handed-out file.
pub fn hand_in_name(package: &std::path::Path, id: &str) -> String {
    let stem = package
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.trim_end_matches("-teslim"))
        .filter(|s| !s.is_empty())
        .unwrap_or(id);
    format!("{stem}-teslim.{EXTENSION}")
}

/// The student's part of a handed-back package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandIn {
    pub code: String,
    pub summary: Option<Summary>,
    pub student: Student,
}

/// A package, handed out or handed back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub exercise: Exercise,
    pub due: Option<String>,
    pub hand_in: Option<HandIn>,
}

impl Package {
    /// A package for handing out.
    pub fn new(exercise: Exercise, due: Option<String>) -> Package {
        Package {
            exercise,
            due: due
                .map(|d| clean_label(&d, MAX_DUE))
                .filter(|d| !d.is_empty()),
            hand_in: None,
        }
    }

    /// The text a student's new file starts with: their answer when the
    /// package was handed back, else the exercise's start.
    pub fn starting_code(&self) -> String {
        match &self.hand_in {
            Some(hand_in) => hand_in.code.clone(),
            None => self.exercise.starting_code(),
        }
    }

    /// Reads a package from the bytes of a `.kodevi-odev` file.
    pub fn read(bytes: &[u8]) -> Result<Package, ReadError> {
        let entries = read_zip(bytes)?;
        let get = |name: &str| {
            entries
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, text)| text.replace("\r\n", "\n"))
        };
        let header: Header = toml::from_str(&get(PACKAGE).ok_or(ReadError::NotKodevi)?)
            .map_err(|_| ReadError::NotKodevi)?;
        if header.bicim > FORMAT {
            return Err(ReadError::Newer);
        }
        let mut exercise =
            Exercise::parse(&get(TASK).ok_or(ReadError::NotKodevi)?).map_err(ReadError::BadTask)?;
        if let Some(start) = get(START) {
            // The same limit as a start code inside the exercise file.
            if start.len() > crate::exercise::MAX_TEXT {
                return Err(ReadError::BadTask("baslangic.py çok uzun".into()));
            }
            exercise.baslangic = Some(start);
        }
        let hand_in = get(ANSWER).map(|code| HandIn {
            code,
            summary: get(RESULT)
                .and_then(|t| toml::from_str::<Summary>(&t).ok())
                .map(|s| Summary {
                    surum: clean_label(&s.surum, 20),
                    tarih: clean_label(&s.tarih, 10),
                    ..s
                }),
            student: get(STUDENT)
                .and_then(|t| toml::from_str::<Student>(&t).ok())
                .map(|s| s.trimmed())
                .unwrap_or_default(),
        });
        Ok(Package {
            exercise,
            due: header
                .son_tarih
                .map(|d| clean_label(&d, MAX_DUE))
                .filter(|d| !d.is_empty()),
            hand_in,
        })
    }

    /// The bytes of the file to hand out.
    pub fn write(&self) -> Vec<u8> {
        self.write_with(None)
    }

    /// The bytes of the file the student hands back: this package with
    /// their code, their last Kontrol et and what they typed in the form.
    pub fn write_hand_in(
        &self,
        code: &str,
        summary: Option<Summary>,
        student: &Student,
    ) -> Vec<u8> {
        self.write_with(Some(HandIn {
            code: code.to_string(),
            summary,
            student: student.trimmed(),
        }))
    }

    fn write_with(&self, hand_in: Option<HandIn>) -> Vec<u8> {
        let header = Header {
            bicim: FORMAT,
            son_tarih: self.due.clone(),
        };
        // The exercise without its start code: that goes into its own file,
        // so a teacher can open it in Kodevi.
        let mut task = self.exercise.clone();
        let start = task.baslangic.take();
        let mut files: Vec<(&str, String)> = vec![
            (PACKAGE, toml::to_string(&header).unwrap_or_default()),
            (TASK, exercise_toml(&task)),
        ];
        if let Some(start) = start {
            files.push((START, start));
        }
        if let Some(hand_in) = hand_in {
            files.push((ANSWER, hand_in.code));
            if let Some(summary) = &hand_in.summary {
                files.push((RESULT, toml::to_string(summary).unwrap_or_default()));
            }
            if !hand_in.student.is_empty() {
                files.push((
                    STUDENT,
                    toml::to_string(&hand_in.student).unwrap_or_default(),
                ));
            }
        }
        let entries: Vec<(&str, &[u8])> = files.iter().map(|(n, t)| (*n, t.as_bytes())).collect();
        write_zip(&entries)
    }
}

/// An exercise in its file format (docs/ALISTIRMA-YAZMA.md).
pub fn exercise_toml(exercise: &Exercise) -> String {
    #[derive(Serialize)]
    struct Out<'a> {
        id: &'a str,
        baslik: &'a str,
        seviye: u8,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        taslak: bool,
        gorev: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        baslangic: Option<&'a str>,
        ipuclari: &'a [String],
        ornek: Vec<OutCase<'a>>,
        kontrol: Vec<OutCase<'a>>,
    }
    #[derive(Serialize)]
    struct OutCase<'a> {
        girdi: &'a [String],
        cikti: &'a str,
    }
    fn cases(list: &[crate::exercise::Case]) -> Vec<OutCase<'_>> {
        list.iter()
            .map(|c| OutCase {
                girdi: &c.girdi,
                cikti: &c.cikti,
            })
            .collect()
    }
    toml::to_string(&Out {
        id: &exercise.id,
        baslik: &exercise.baslik,
        seviye: exercise.seviye,
        taslak: exercise.taslak,
        gorev: &exercise.gorev,
        baslangic: exercise.baslangic.as_deref(),
        ipuclari: &exercise.ipuclari,
        ornek: cases(&exercise.ornek),
        kontrol: cases(&exercise.kontrol),
    })
    .unwrap_or_default()
}

// --- The small ZIP subset ---------------------------------------------------

/// CRC-32 as ZIP uses it (IEEE, reflected).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
/// Names are UTF-8 (bit 11).
const FLAGS: u16 = 0x0800;
/// 1980-01-01 00:00 in DOS form: no date is kept in the file.
const DOS_DATE: u16 = (1 << 5) | 1;

/// A ZIP of `entries`, each stored without compression.
fn write_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        let name_len = name.len() as u16;
        // Local header.
        out.extend_from_slice(&LOCAL.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&FLAGS.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // stored
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        // Its central directory entry.
        central.extend_from_slice(&CENTRAL.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&FLAGS.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&DOS_DATE.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&[0; 8]); // extra, comment, disk, internal attributes
        central.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let central_offset = out.len() as u32;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);
    let count = entries.len() as u16;
    out.extend_from_slice(&END.to_le_bytes());
    out.extend_from_slice(&[0; 4]); // disk numbers
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn u16_at(bytes: &[u8], at: usize) -> Result<u16, ReadError> {
    let b = bytes.get(at..at + 2).ok_or(ReadError::Broken)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Result<u32, ReadError> {
    let b = bytes.get(at..at + 4).ok_or(ReadError::Broken)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// The text files of a ZIP that Kodevi wrote: names from [`NAMES`] only,
/// each once, stored, unencrypted, with a matching CRC and UTF-8 text.
fn read_zip(bytes: &[u8]) -> Result<Vec<(String, String)>, ReadError> {
    if bytes.len() > MAX_BYTES {
        return Err(ReadError::TooLarge);
    }
    // The end record has no comment in Kodevi's files, so it is the last
    // 22 bytes.
    let end = bytes.len().checked_sub(22).ok_or(ReadError::Broken)?;
    if u32_at(bytes, end)? != END {
        return Err(if bytes.starts_with(&LOCAL.to_le_bytes()) {
            ReadError::NotKodevi
        } else {
            ReadError::Broken
        });
    }
    let count = usize::from(u16_at(bytes, end + 10)?);
    let central_size = u32_at(bytes, end + 12)? as usize;
    let central_offset = u32_at(bytes, end + 16)? as usize;
    if u16_at(bytes, end + 4)? != 0 || u16_at(bytes, end + 6)? != 0 {
        return Err(ReadError::NotKodevi);
    }
    if count > MAX_ENTRIES {
        return Err(ReadError::NotKodevi);
    }
    if central_offset
        .checked_add(central_size)
        .is_none_or(|e| e != end)
    {
        return Err(ReadError::Broken);
    }
    let mut at = central_offset;
    let mut entries: Vec<(String, String)> = Vec::new();
    for _ in 0..count {
        if u32_at(bytes, at)? != CENTRAL {
            return Err(ReadError::Broken);
        }
        let flags = u16_at(bytes, at + 8)?;
        let method = u16_at(bytes, at + 10)?;
        let crc = u32_at(bytes, at + 16)?;
        let packed = u32_at(bytes, at + 20)? as usize;
        let size = u32_at(bytes, at + 24)? as usize;
        let name_len = usize::from(u16_at(bytes, at + 28)?);
        let extra_len = usize::from(u16_at(bytes, at + 30)?);
        let comment_len = usize::from(u16_at(bytes, at + 32)?);
        let local = u32_at(bytes, at + 42)? as usize;
        let name = bytes
            .get(at + 46..at + 46 + name_len)
            .ok_or(ReadError::Broken)?;
        let name = std::str::from_utf8(name).map_err(|_| ReadError::NotKodevi)?;
        // Encrypted (bit 0), compressed or with sizes after the data (bit 3).
        if flags & 0x0009 != 0 || method != 0 || packed != size {
            return Err(ReadError::NotKodevi);
        }
        if !NAMES.contains(&name) || entries.iter().any(|(n, _)| n == name) {
            return Err(ReadError::NotKodevi);
        }
        // The local header must agree on the name.
        if u32_at(bytes, local)? != LOCAL
            || usize::from(u16_at(bytes, local + 26)?) != name_len
            || bytes.get(local + 30..local + 30 + name_len) != Some(name.as_bytes())
        {
            return Err(ReadError::Broken);
        }
        let start = local + 30 + name_len + usize::from(u16_at(bytes, local + 28)?);
        let data = start
            .checked_add(size)
            .filter(|&e| e <= central_offset)
            .and_then(|e| bytes.get(start..e))
            .ok_or(ReadError::Broken)?;
        if crc32(data) != crc {
            return Err(ReadError::Broken);
        }
        let text = String::from_utf8(data.to_vec()).map_err(|_| ReadError::NotKodevi)?;
        entries.push((name.to_string(), text));
        at += 46 + name_len + extra_len + comment_len;
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Package {
        let exercise = crate::exercise::built_in()[1].clone();
        Package::new(exercise, Some("20 Aralık".into()))
    }

    #[test]
    fn crc32_matches_the_standard() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn a_package_reads_back_the_same() {
        let package = sample();
        let bytes = package.write();
        assert!(bytes.starts_with(b"PK\x03\x04"));
        let back = Package::read(&bytes).unwrap();
        assert_eq!(back, package);
        assert!(back.hand_in.is_none());
    }

    #[test]
    fn the_start_code_goes_into_its_own_file_and_back() {
        let mut package = sample();
        package.exercise.baslangic = Some("# Başla\nad = input()\n".into());
        let bytes = package.write();
        let entries = read_zip(&bytes).unwrap();
        assert!(
            entries
                .iter()
                .any(|(n, t)| n == START && t.contains("Başla"))
        );
        assert!(
            !entries
                .iter()
                .any(|(n, t)| n == TASK && t.contains("baslangic"))
        );
        assert_eq!(Package::read(&bytes).unwrap(), package);
    }

    #[test]
    fn a_hand_in_carries_the_code_the_result_and_only_what_was_typed() {
        let package = sample();
        let summary = Summary {
            gecen: 3,
            toplam: 4,
            surum: "0.1.4".into(),
            tarih: "2026-12-16".into(),
        };
        let typed = Student {
            ad: " Deniz Yıldız ".into(),
            ..Student::default()
        };
        let bytes = package.write_hand_in("print('selam')\n", Some(summary.clone()), &typed);
        let back = Package::read(&bytes).unwrap();
        let hand_in = back.hand_in.clone().unwrap();
        assert_eq!(hand_in.code, "print('selam')\n");
        assert_eq!(hand_in.summary, Some(summary));
        assert_eq!(hand_in.student.ad, "Deniz Yıldız");
        assert!(hand_in.student.no.is_empty());
        assert_eq!(back.starting_code(), "print('selam')\n");

        // Nothing typed: no student file at all.
        let bytes = package.write_hand_in("x = 1\n", None, &Student::default());
        let names: Vec<String> = read_zip(&bytes).unwrap().into_iter().map(|e| e.0).collect();
        assert!(!names.iter().any(|n| n == STUDENT || n == RESULT));
    }

    #[test]
    fn hostile_or_foreign_files_are_refused() {
        let good = sample().write();
        assert_eq!(Package::read(b"merhaba"), Err(ReadError::Broken));
        assert_eq!(Package::read(&[]), Err(ReadError::Broken));
        assert_eq!(
            Package::read(&vec![0; MAX_BYTES + 1]),
            Err(ReadError::TooLarge)
        );

        // Every cut-off version is refused, never a panic.
        for cut in 0..good.len() {
            assert!(Package::read(&good[..cut]).is_err());
        }
        // Every single flipped byte is refused or reads the same.
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] ^= 0x55;
            if let Ok(p) = Package::read(&bad) {
                assert_eq!(p.exercise.id, sample().exercise.id);
            }
        }

        let only = |name: &str, data: &[u8]| write_zip(&[(PACKAGE, b"bicim = 1\n"), (name, data)]);
        assert_eq!(
            read_zip(&only("../evil.py", b"x")),
            Err(ReadError::NotKodevi)
        );
        assert_eq!(read_zip(&only("C:/a.py", b"x")), Err(ReadError::NotKodevi));
        assert_eq!(
            read_zip(&only("odev/odev.toml", b"x")),
            Err(ReadError::NotKodevi)
        );
        assert_eq!(read_zip(&only(PACKAGE, b"x")), Err(ReadError::NotKodevi));
        assert_eq!(
            read_zip(&only(TASK, &[0xff, 0xfe])),
            Err(ReadError::NotKodevi)
        );
        assert!(matches!(
            Package::read(&only(TASK, b"id = 3")),
            Err(ReadError::BadTask(_))
        ));

        // Compressed (method 8) is another program's ZIP.
        let mut compressed = good.clone();
        let central = u32_at(&good, good.len() - 6).unwrap() as usize;
        compressed[central + 10] = 8;
        assert_eq!(read_zip(&compressed), Err(ReadError::NotKodevi));

        // A newer format.
        let newer = write_zip(&[(PACKAGE, b"bicim = 2\n")]);
        assert_eq!(Package::read(&newer), Err(ReadError::Newer));
    }

    #[test]
    fn every_built_in_exercise_survives_the_round_trip() {
        for exercise in crate::exercise::built_in() {
            let package = Package::new(exercise.clone(), None);
            assert_eq!(Package::read(&package.write()).unwrap(), package);
        }
    }

    #[test]
    fn labels_from_a_package_are_one_safe_line() {
        assert_eq!(clean_label("  Deniz   Yıldız ", 80), "Deniz Yıldız");
        assert_eq!(clean_label("a\nb\r\nc\td", 80), "a b c d");
        // Direction overrides and zero-width characters are dropped.
        assert_eq!(clean_label("ab\u{202E}cd\u{200B}e\u{FEFF}", 80), "abcde");
        assert_eq!(clean_label("\u{0}\u{7}x", 80), "x");
        assert_eq!(
            clean_label(&"ş".repeat(500), 10),
            format!("{}…", "ş".repeat(10))
        );
        assert_eq!(clean_label("", 10), "");

        let mut student = Student::default();
        student.set(StudentField::Ad, format!("Ada \u{202E}{}", "x".repeat(200)));
        assert!(!student.ad.contains('\u{202E}'));
        assert_eq!(student.ad.chars().count(), MAX_FIELD);
    }

    #[test]
    fn strange_text_inside_a_hand_in_is_cleaned_when_read() {
        let package = Package::new(
            crate::exercise::built_in()[0].clone(),
            Some(format!("19\nAralık\u{202E}{}", "9".repeat(500))),
        );
        let due = package.due.clone().unwrap();
        assert!(due.starts_with("19 Aralık9"));
        assert!(due.chars().count() <= MAX_DUE + 1);

        // A hand-in made by a tool other than Kodevi, with odd text.
        let student = "ad = \"Ada\\u202E\\nYılmaz\"\nsinif = \"9-B\"\n".to_string()
            + &format!("no = \"{}\"\n", "1".repeat(5000));
        let result = format!(
            "gecen = 1\ntoplam = 1\nsurum = \"{}\"\ntarih = \"2026-12-16\\n\\n\\nx\"\n",
            "9".repeat(5000)
        );
        let task = exercise_toml(&package.exercise);
        let bytes = write_zip(&[
            (PACKAGE, b"bicim = 1\n"),
            (TASK, task.as_bytes()),
            (ANSWER, b"print(1)\n"),
            (RESULT, result.as_bytes()),
            (STUDENT, student.as_bytes()),
        ]);
        let hand_in = Package::read(&bytes).unwrap().hand_in.unwrap();
        assert_eq!(hand_in.student.ad, "Ada Yılmaz");
        assert_eq!(hand_in.student.no.chars().count(), MAX_FIELD + 1);
        let summary = hand_in.summary.unwrap();
        assert!(summary.surum.chars().count() <= 21);
        assert_eq!(summary.tarih, "2026-12-16…");

        // A start code longer than an exercise file may hold.
        let long = "x = 1\n".repeat(2000);
        let bytes = write_zip(&[
            (PACKAGE, b"bicim = 1\n"),
            (TASK, task.as_bytes()),
            (START, long.as_bytes()),
        ]);
        assert!(matches!(Package::read(&bytes), Err(ReadError::BadTask(_))));
    }

    #[test]
    fn path_tricks_and_lying_headers_are_refused() {
        let task = exercise_toml(&crate::exercise::built_in()[0]);
        let header: &[u8] = b"bicim = 1\n";
        // Only the six exact names are read, so no path trick can pass;
        // the reader never writes a file anyway.
        let long = "a".repeat(300);
        for name in [
            "../odev.toml",
            "..\\odev.toml",
            "/odev.toml",
            "\\odev.toml",
            "C:odev.toml",
            "C:\\Windows\\odev.toml",
            "odev/odev.toml",
            "CON",
            "NUL.py",
            "cevap.py.",
            "cevap.py ",
            "CEVAP.PY",
            "ｃevap.py",
            "cevap\u{0}.py",
            "cevap.py\u{200B}",
            &long,
            "",
        ] {
            let bytes = write_zip(&[(PACKAGE, header), (TASK, task.as_bytes()), (name, b"x")]);
            assert_eq!(read_zip(&bytes), Err(ReadError::NotKodevi), "{name:?}");
        }
        // The same name twice.
        let twice = write_zip(&[(PACKAGE, header), (TASK, task.as_bytes()), (TASK, b"x")]);
        assert_eq!(read_zip(&twice), Err(ReadError::NotKodevi));
        // Too many entries.
        let names = NAMES.repeat(3);
        let many: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, &b"x"[..])).collect();
        assert_eq!(read_zip(&write_zip(&many)), Err(ReadError::NotKodevi));

        let good = write_zip(&[(PACKAGE, header), (TASK, task.as_bytes())]);
        let end = good.len() - 22;
        let central = u32_at(&good, end + 16).unwrap() as usize;
        let lie = |at: usize, value: u32, width: usize| {
            let mut bad = good.clone();
            bad[at..at + width].copy_from_slice(&value.to_le_bytes()[..width]);
            read_zip(&bad)
        };
        // A size bigger than the file (a "ZIP bomb" can only lie about
        // sizes, since nothing is unpacked).
        assert!(lie(central + 20, u32::MAX, 4).is_err());
        assert!(lie(central + 24, u32::MAX, 4).is_err());
        assert!(lie(central + 20, 1 << 30, 4).is_err());
        // Sizes that disagree.
        assert!(lie(central + 24, 3, 4).is_err());
        // A local header offset into the central directory or past the end.
        assert!(lie(central + 42, central as u32, 4).is_err());
        assert!(lie(central + 42, u32::MAX - 10, 4).is_err());
        // More entries than the directory holds, a directory that lies
        // about its size or place.
        assert!(lie(end + 10, 3, 2).is_err());
        assert!(lie(end + 12, 1, 4).is_err());
        assert!(lie(end + 16, 0, 4).is_err());
        assert!(lie(end + 16, u32::MAX, 4).is_err());
        // A name length that runs past the end.
        assert!(lie(central + 28, u16::MAX.into(), 2).is_err());
    }

    /// A tiny pseudo-random generator (xorshift64*), so the test needs no
    /// new crate and always tries the same files.
    struct Random(u64);

    impl Random {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n.max(1) as u64) as usize
        }
    }

    /// Thousands of random and broken packages: reading never panics,
    /// never takes long, and gives back only known names.
    #[test]
    fn thousands_of_broken_packages_never_panic_or_hang() {
        let started = std::time::Instant::now();
        let mut random = Random(0x6B6F_6465_7669);
        let exercise = crate::exercise::built_in()[2].clone();
        let package = Package::new(exercise, Some("19 Aralık".into()));
        let seeds = [
            package.write(),
            package.write_hand_in(
                "print('merhaba')\n",
                Some(Summary {
                    gecen: 1,
                    toplam: 2,
                    surum: "0.1.6".into(),
                    tarih: "2026-12-16".into(),
                }),
                &Student {
                    ad: "Ada Yılmaz".into(),
                    sinif: "9-B".into(),
                    no: "12".into(),
                },
            ),
        ];
        let mut tried = 0;
        let mut read_ok = 0;
        for round in 0..20_000 {
            let seed = &seeds[round % seeds.len()];
            let mut bytes = seed.clone();
            match random.below(7) {
                // Pure noise.
                0 => {
                    let len = random.below(600);
                    bytes = (0..len).map(|_| random.next() as u8).collect();
                    if random.below(2) == 0 {
                        bytes.splice(0..0, LOCAL.to_le_bytes());
                    }
                }
                // A few flipped bytes.
                1 => {
                    for _ in 0..1 + random.below(8) {
                        let at = random.below(bytes.len());
                        bytes[at] = random.next() as u8;
                    }
                }
                // A header field set to a random or extreme number.
                2 => {
                    let at = random.below(bytes.len().saturating_sub(4));
                    let value = match random.below(4) {
                        0 => 0,
                        1 => u32::MAX,
                        2 => bytes.len() as u32,
                        _ => random.next() as u32,
                    };
                    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
                }
                // Bytes cut out or put in.
                3 => {
                    let at = random.below(bytes.len());
                    let len = random.below(64).min(bytes.len() - at);
                    bytes.drain(at..at + len);
                }
                4 => {
                    let at = random.below(bytes.len());
                    let extra: Vec<u8> =
                        (0..random.below(64)).map(|_| random.next() as u8).collect();
                    bytes.splice(at..at, extra);
                }
                // Cut short, or two packages glued together.
                5 => bytes.truncate(random.below(bytes.len())),
                _ => {
                    let other = &seeds[random.below(seeds.len())];
                    let at = random.below(bytes.len());
                    bytes.truncate(at);
                    bytes.extend_from_slice(&other[random.below(other.len())..]);
                }
            }
            tried += 1;
            if let Ok(entries) = read_zip(&bytes) {
                assert!(entries.len() <= MAX_ENTRIES);
                assert!(entries.iter().all(|(n, _)| NAMES.contains(&n.as_str())));
            }
            if let Ok(read) = Package::read(&bytes) {
                read_ok += 1;
                assert!(read.exercise.id.len() <= 64);
                assert!(
                    read.due
                        .as_ref()
                        .is_none_or(|d| d.chars().count() <= MAX_DUE + 1)
                );
            }
        }
        assert_eq!(tried, 20_000);
        // Some mutations land in the text and still read; most are refused.
        assert!(read_ok < tried);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(60),
            "took {:?}",
            started.elapsed()
        );
    }

    /// Loading hostile files from a folder leaves the folder as it was.
    /// The Windows installer job opens this file in the real window
    /// (packaging/e2e-update-test.ps1). It must stay a package that this
    /// version writes; `KODEVI_FIXTURES=1 cargo test` writes it again.
    #[test]
    fn the_package_used_by_the_window_test_is_current() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packaging/e2e/selam.kodevi-odev");
        let exercise = crate::exercise::find("selam").unwrap().clone();
        let bytes = Package::new(exercise, Some("Cuma".into())).write();
        if std::env::var_os("KODEVI_FIXTURES").is_some() {
            std::fs::write(&path, &bytes).unwrap();
        }
        assert_eq!(
            std::fs::read(&path).unwrap(),
            bytes,
            "run KODEVI_FIXTURES=1 cargo test to update {}",
            path.display()
        );
    }

    #[test]
    fn loading_packages_writes_nothing() {
        let folder = std::env::temp_dir().join(format!("kodevi-odev-yaz-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let task = exercise_toml(&crate::exercise::built_in()[0]);
        let files = [
            ("iyi.kodevi-odev", sample().write()),
            (
                "kotu.kodevi-odev",
                write_zip(&[
                    (PACKAGE, b"bicim = 1\n"),
                    (TASK, task.as_bytes()),
                    ("../x.py", b"x"),
                ]),
            ),
            ("bos.kodevi-odev", Vec::new()),
        ];
        for (name, bytes) in &files {
            std::fs::write(folder.join(name), bytes).unwrap();
        }
        let list = || {
            let mut names: Vec<_> = std::fs::read_dir(&folder)
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            names.sort();
            names
        };
        let before = list();
        for (name, _) in &files {
            let _ = load(&folder.join(name));
        }
        assert_eq!(list(), before);
        assert!(!folder.parent().unwrap().join("x.py").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// Writes sample packages to `target/odev/` to try with other ZIP tools.
    #[test]
    #[ignore = "writes files for a look by hand"]
    fn write_samples() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/odev");
        std::fs::create_dir_all(&folder).unwrap();
        let package = sample();
        std::fs::write(folder.join("ornek.kodevi-odev"), package.write()).unwrap();
        let student = Student {
            ad: "Deniz Yıldız".into(),
            sinif: "9-B".into(),
            no: "17".into(),
        };
        std::fs::write(
            folder.join("ornek-teslim.kodevi-odev"),
            package.write_hand_in("print('selam')\n", None, &student),
        )
        .unwrap();
    }
}
