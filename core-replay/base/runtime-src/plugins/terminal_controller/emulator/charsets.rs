//! `CHARSETS` and `CharsetService` of @xterm/headless 6.0.0 (src/common/data/Charsets.ts,
//! src/common/services/CharsetService.ts). `B` (US ASCII) is no charset at all, as in xterm.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    DecSpecial,
    British,
    Dutch,
    Finnish,
    French,
    FrenchCanadian,
    German,
    Italian,
    NorwegianDanish,
    Spanish,
    Swedish,
    Swiss,
}

/// Every final byte xterm registers a designation for, in its key order (`for (const flag in CHARSETS)`).
pub const FLAGS: &[u8] = b"0AB4C5RQKYE6ZH7=";

/// `CHARSETS[flag]`; `B` and unknown flags are `undefined`.
pub fn charset(flag: u8) -> Option<Charset> {
    Some(match flag {
        b'0' => Charset::DecSpecial,
        b'A' => Charset::British,
        b'4' => Charset::Dutch,
        b'C' | b'5' => Charset::Finnish,
        b'R' => Charset::French,
        b'Q' => Charset::FrenchCanadian,
        b'K' => Charset::German,
        b'Y' => Charset::Italian,
        b'E' | b'6' => Charset::NorwegianDanish,
        b'Z' => Charset::Spanish,
        b'H' | b'7' => Charset::Swedish,
        b'=' => Charset::Swiss,
        _ => return None,
    })
}

impl Charset {
    /// The replacement's first UTF-16 unit (`ch.charCodeAt(0)`), for an ASCII code below 127.
    pub fn map(self, code: u32) -> Option<u32> {
        let ch = char::from_u32(code)?;
        let replacement: &str = match self {
            Charset::DecSpecial => match ch {
                '`' => "\u{25c6}",
                'a' => "\u{2592}",
                'b' => "\u{2409}",
                'c' => "\u{240c}",
                'd' => "\u{240d}",
                'e' => "\u{240a}",
                'f' => "\u{00b0}",
                'g' => "\u{00b1}",
                'h' => "\u{2424}",
                'i' => "\u{240b}",
                'j' => "\u{2518}",
                'k' => "\u{2510}",
                'l' => "\u{250c}",
                'm' => "\u{2514}",
                'n' => "\u{253c}",
                'o' => "\u{23ba}",
                'p' => "\u{23bb}",
                'q' => "\u{2500}",
                'r' => "\u{23bc}",
                's' => "\u{23bd}",
                't' => "\u{251c}",
                'u' => "\u{2524}",
                'v' => "\u{2534}",
                'w' => "\u{252c}",
                'x' => "\u{2502}",
                'y' => "\u{2264}",
                'z' => "\u{2265}",
                '{' => "\u{03c0}",
                '|' => "\u{2260}",
                '}' => "\u{00a3}",
                '~' => "\u{00b7}",
                _ => return None,
            },
            Charset::British => match ch {
                '#' => "£",
                _ => return None,
            },
            Charset::Dutch => match ch {
                '#' => "£",
                '@' => "¾",
                '[' => "ij",
                '\\' => "½",
                ']' => "|",
                '{' => "¨",
                '|' => "f",
                '}' => "¼",
                '~' => "´",
                _ => return None,
            },
            Charset::Finnish => match ch {
                '[' => "Ä",
                '\\' => "Ö",
                ']' => "Å",
                '^' => "Ü",
                '`' => "é",
                '{' => "ä",
                '|' => "ö",
                '}' => "å",
                '~' => "ü",
                _ => return None,
            },
            Charset::French => match ch {
                '#' => "£",
                '@' => "à",
                '[' => "°",
                '\\' => "ç",
                ']' => "§",
                '{' => "é",
                '|' => "ù",
                '}' => "è",
                '~' => "¨",
                _ => return None,
            },
            Charset::FrenchCanadian => match ch {
                '@' => "à",
                '[' => "â",
                '\\' => "ç",
                ']' => "ê",
                '^' => "î",
                '`' => "ô",
                '{' => "é",
                '|' => "ù",
                '}' => "è",
                '~' => "û",
                _ => return None,
            },
            Charset::German => match ch {
                '@' => "§",
                '[' => "Ä",
                '\\' => "Ö",
                ']' => "Ü",
                '{' => "ä",
                '|' => "ö",
                '}' => "ü",
                '~' => "ß",
                _ => return None,
            },
            Charset::Italian => match ch {
                '#' => "£",
                '@' => "§",
                '[' => "°",
                '\\' => "ç",
                ']' => "é",
                '`' => "ù",
                '{' => "à",
                '|' => "ò",
                '}' => "è",
                '~' => "ì",
                _ => return None,
            },
            Charset::NorwegianDanish => match ch {
                '@' => "Ä",
                '[' => "Æ",
                '\\' => "Ø",
                ']' => "Å",
                '^' => "Ü",
                '`' => "ä",
                '{' => "æ",
                '|' => "ø",
                '}' => "å",
                '~' => "ü",
                _ => return None,
            },
            Charset::Spanish => match ch {
                '#' => "£",
                '@' => "§",
                '[' => "¡",
                '\\' => "Ñ",
                ']' => "¿",
                '{' => "°",
                '|' => "ñ",
                '}' => "ç",
                _ => return None,
            },
            Charset::Swedish => match ch {
                '@' => "É",
                '[' => "Ä",
                '\\' => "Ö",
                ']' => "Å",
                '^' => "Ü",
                '`' => "é",
                '{' => "ä",
                '|' => "ö",
                '}' => "å",
                '~' => "ü",
                _ => return None,
            },
            Charset::Swiss => match ch {
                '#' => "ù",
                '@' => "à",
                '[' => "é",
                '\\' => "ç",
                ']' => "ê",
                '^' => "î",
                '_' => "è",
                '`' => "ô",
                '{' => "ä",
                '|' => "ö",
                '}' => "ü",
                '~' => "û",
                _ => return None,
            },
        };
        replacement.encode_utf16().next().map(u32::from)
    }
}

/// `CharsetService`.
#[derive(Clone, Debug, Default)]
pub struct CharsetState {
    pub charset: Option<Charset>,
    pub glevel: usize,
    charsets: [Option<Charset>; 4],
}

impl CharsetState {
    pub fn reset(&mut self) {
        *self = CharsetState::default();
    }

    pub fn set_glevel(&mut self, g: usize) {
        self.glevel = g;
        self.charset = self.charsets.get(g).copied().flatten();
    }

    pub fn set_gcharset(&mut self, g: usize, charset: Option<Charset>) {
        if let Some(slot) = self.charsets.get_mut(g) {
            *slot = charset;
        }
        if self.glevel == g {
            self.charset = charset;
        }
    }
}
