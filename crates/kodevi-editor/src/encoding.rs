//! Reading and writing file bytes: encodings and line endings.
//!
//! New files are UTF-8 without BOM. Older files from school computers are
//! often Windows-1254 (Turkish ANSI), and Notepad may have saved UTF-16;
//! all of them open correctly and are saved back the way they came unless
//! the student chooses "UTF-8 olarak kaydet".

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Windows1254,
}

impl Encoding {
    /// The name shown in the status bar.
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 BOM",
            Encoding::Utf16Le => "UTF-16 LE",
            Encoding::Utf16Be => "UTF-16 BE",
            Encoding::Windows1254 => "Windows-1254",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
}

impl LineEnding {
    /// For new files: what Notepad and other Windows programs expect.
    pub fn native() -> Self {
        if cfg!(windows) {
            LineEnding::CrLf
        } else {
            LineEnding::Lf
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LineEnding::Lf => "LF",
            LineEnding::CrLf => "CRLF",
        }
    }
}

/// A file's text, ready for the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    /// The text with every line ending turned into `\n`.
    pub text: String,
    pub encoding: Encoding,
    /// The most common line ending, or `None` when the file has no line breaks.
    pub line_ending: Option<LineEnding>,
    /// True when the file used more than one kind of line ending. Saving
    /// writes `line_ending` everywhere.
    pub mixed_line_endings: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    /// The bytes do not look like text (they contain NUL bytes).
    #[error("not a text file")]
    Binary,
}

/// A character that the chosen encoding cannot store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeError {
    pub character: char,
    /// Line of the character, counted from 0.
    pub line: usize,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} cannot be stored (line {})",
            self.character,
            self.line + 1
        )
    }
}

impl std::error::Error for EncodeError {}

/// Windows-1254 bytes 0x80 to 0xFF. Bytes the code page leaves unassigned
/// map to the C1 control characters, as browsers do, so nothing is lost.
const CP1254_HIGH: [char; 128] = {
    let mut table = ['\0'; 128];
    let mut i = 0;
    while i < 128 {
        // Latin-1 by default; char::from_u32 is not const, so go through u8.
        table[i] = (0x80 + i as u8) as char;
        i += 1;
    }
    let specials: &[(u8, char)] = &[
        (0x80, '€'),
        (0x82, '‚'),
        (0x83, 'ƒ'),
        (0x84, '„'),
        (0x85, '…'),
        (0x86, '†'),
        (0x87, '‡'),
        (0x88, 'ˆ'),
        (0x89, '‰'),
        (0x8A, 'Š'),
        (0x8B, '‹'),
        (0x8C, 'Œ'),
        (0x91, '‘'),
        (0x92, '’'),
        (0x93, '“'),
        (0x94, '”'),
        (0x95, '•'),
        (0x96, '–'),
        (0x97, '—'),
        (0x98, '˜'),
        (0x99, '™'),
        (0x9A, 'š'),
        (0x9B, '›'),
        (0x9C, 'œ'),
        (0x9F, 'Ÿ'),
        (0xD0, 'Ğ'),
        (0xDD, 'İ'),
        (0xDE, 'Ş'),
        (0xF0, 'ğ'),
        (0xFD, 'ı'),
        (0xFE, 'ş'),
    ];
    let mut j = 0;
    while j < specials.len() {
        table[(specials[j].0 - 0x80) as usize] = specials[j].1;
        j += 1;
    }
    table
};

fn decode_1254(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| {
            if b < 0x80 {
                b as char
            } else {
                CP1254_HIGH[(b - 0x80) as usize]
            }
        })
        .collect()
}

fn encode_1254(c: char) -> Option<u8> {
    if (c as u32) < 0x80 {
        return Some(c as u8);
    }
    CP1254_HIGH
        .iter()
        .position(|&t| t == c)
        .map(|i| 0x80 + i as u8)
}

fn decode_utf16(bytes: &[u8], little: bool) -> String {
    let (pairs, _) = bytes.as_chunks::<2>();
    let units = pairs.iter().map(|&pair| {
        if little {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        }
    });
    char::decode_utf16(units)
        .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

/// Turns file bytes into editor text.
pub fn decode(bytes: &[u8]) -> Result<Decoded, DecodeError> {
    let (raw, encoding) = if let Some(rest) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        (
            String::from_utf8_lossy(rest).into_owned(),
            Encoding::Utf8Bom,
        )
    } else if let Some(rest) = bytes.strip_prefix(b"\xFF\xFE") {
        (decode_utf16(rest, true), Encoding::Utf16Le)
    } else if let Some(rest) = bytes.strip_prefix(b"\xFE\xFF") {
        (decode_utf16(rest, false), Encoding::Utf16Be)
    } else if bytes.contains(&0) {
        return Err(DecodeError::Binary);
    } else {
        match std::str::from_utf8(bytes) {
            Ok(text) => (text.to_string(), Encoding::Utf8),
            Err(_) => (decode_1254(bytes), Encoding::Windows1254),
        }
    };
    let (mut crlf, mut lf, mut cr) = (0usize, 0usize, 0usize);
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' if chars.peek() == Some(&'\n') => {
                chars.next();
                crlf += 1;
            }
            '\r' => cr += 1,
            '\n' => lf += 1,
            _ => {}
        }
    }
    let kinds = [crlf, lf, cr].iter().filter(|&&n| n > 0).count();
    let line_ending = if crlf == 0 && lf == 0 && cr == 0 {
        None
    } else if crlf >= lf + cr {
        Some(LineEnding::CrLf)
    } else {
        Some(LineEnding::Lf)
    };
    Ok(Decoded {
        text: crate::text::normalize_newlines(&raw).into_owned(),
        encoding,
        line_ending,
        mixed_line_endings: kinds > 1,
    })
}

/// Turns editor text (with `\n` line breaks) into file bytes.
pub fn encode(
    text: &str,
    encoding: Encoding,
    line_ending: LineEnding,
) -> Result<Vec<u8>, EncodeError> {
    let text = match line_ending {
        LineEnding::Lf => std::borrow::Cow::Borrowed(text),
        LineEnding::CrLf => std::borrow::Cow::Owned(text.replace('\n', "\r\n")),
    };
    Ok(match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [b"\xEF\xBB\xBF".as_slice(), text.as_bytes()].concat(),
        Encoding::Utf16Le | Encoding::Utf16Be => {
            let little = encoding == Encoding::Utf16Le;
            let mut out = if little {
                vec![0xFF, 0xFE]
            } else {
                vec![0xFE, 0xFF]
            };
            for unit in text.encode_utf16() {
                out.extend(if little {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                });
            }
            out
        }
        Encoding::Windows1254 => {
            let mut out = Vec::with_capacity(text.len());
            let mut line = 0;
            for c in text.chars() {
                if c == '\n' {
                    line += 1;
                }
                out.push(encode_1254(c).ok_or(EncodeError { character: c, line })?);
            }
            out
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_with_and_without_bom() {
        let d = decode("ğüş\r\nx\r\n".as_bytes()).unwrap();
        assert_eq!(d.text, "ğüş\nx\n");
        assert_eq!(d.encoding, Encoding::Utf8);
        assert_eq!(d.line_ending, Some(LineEnding::CrLf));
        assert!(!d.mixed_line_endings);
        let bytes = encode(&d.text, d.encoding, LineEnding::CrLf).unwrap();
        assert_eq!(bytes, "ğüş\r\nx\r\n".as_bytes());

        let d = decode(b"\xEF\xBB\xBFa\n").unwrap();
        assert_eq!((d.text.as_str(), d.encoding), ("a\n", Encoding::Utf8Bom));
        assert_eq!(
            encode("a\n", Encoding::Utf8Bom, LineEnding::Lf).unwrap(),
            b"\xEF\xBB\xBFa\n"
        );
    }

    #[test]
    fn windows_1254_turkish_letters() {
        // "Işık ğüşİ" as saved by an old Turkish Windows.
        let bytes = b"I\xFE\xFDk \xF0\xFC\xFE\xDD\r\n";
        let d = decode(bytes).unwrap();
        assert_eq!(d.text, "Işık ğüşİ\n");
        assert_eq!(d.encoding, Encoding::Windows1254);
        assert_eq!(
            encode(&d.text, d.encoding, LineEnding::CrLf).unwrap(),
            bytes
        );
        let err = encode("a\n😀", Encoding::Windows1254, LineEnding::Lf).unwrap_err();
        assert_eq!(
            err,
            EncodeError {
                character: '😀',
                line: 1
            }
        );
    }

    #[test]
    fn windows_1254_round_trips_every_byte() {
        let bytes: Vec<u8> = (1..=255u8).collect();
        let text = decode_1254(&bytes);
        let back: Vec<u8> = text.chars().map(|c| encode_1254(c).unwrap()).collect();
        assert_eq!(back, bytes);
    }

    #[test]
    fn utf16_both_ways() {
        for encoding in [Encoding::Utf16Le, Encoding::Utf16Be] {
            let bytes = encode("şeker\n", encoding, LineEnding::CrLf).unwrap();
            let d = decode(&bytes).unwrap();
            assert_eq!(d.text, "şeker\n");
            assert_eq!(d.encoding, encoding);
            assert_eq!(d.line_ending, Some(LineEnding::CrLf));
        }
    }

    #[test]
    fn line_endings() {
        let d = decode(b"a\nb\r\nc\n").unwrap();
        assert_eq!(d.line_ending, Some(LineEnding::Lf));
        assert!(d.mixed_line_endings);
        assert_eq!(d.text, "a\nb\nc\n");
        let d = decode(b"a\rb").unwrap();
        assert_eq!(d.text, "a\nb");
        assert_eq!(decode(b"tek satir").unwrap().line_ending, None);
        assert_eq!(decode(b"").unwrap().text, "");
    }

    #[test]
    fn binary_files_are_refused() {
        assert_eq!(decode(b"PK\x03\x04\0\0"), Err(DecodeError::Binary));
    }
}
