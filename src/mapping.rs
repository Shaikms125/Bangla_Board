use crate::app::TypingMode;

#[derive(Debug, Clone, Copy)]
pub struct KeyStroke {
    pub vk: u32,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

pub fn translate(mode: TypingMode, key: KeyStroke) -> Option<&'static str> {
    if key.ctrl || key.alt {
        return None;
    }

    match mode {
        TypingMode::English => None,
        TypingMode::Unicode => bijoy_52_unicode(key),
        TypingMode::Classic => bijoy_classic_sutonny(key),
    }
}

pub fn is_bijoy_consonant(ch: &str) -> bool {
    matches!(
        ch,
        "K" | "L" | "M" | "N" | "O" | "P" | "Q" | "R" | "S" | "T" | "U" | "V" | "W" | "X" | "Y"
        | "Z" | "_" | "`" | "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j" | "k"
        | "l" | "m" | "n" | "o" | "p" | "q" | "r"
    )
}

pub fn bijoy_classic_jukto(first: &str, second: &str) -> Option<&'static str> {
    match (first, second) {
        // ক series
        ("K", "Z") => Some("³"),   // ক্ত
        ("K", "l") => Some("¶"),   // ক্ষ
        ("K", "i") => Some("µ"),   // ক্র
        ("K", "j") => Some("K¬"),  // ক্ল
        ("K", "U") => Some("±"),   // ক্ট
        ("K", "K") => Some("°"),   // ক্ক
        ("K", "g") => Some("´"),   // ক্ম
        ("K", "m") => Some("·"),   // ক্স
        ("K", "e") => Some("K¡"),  // ক্ব

        // খ series
        ("L", "h") => Some("L¨"),  // খ্য
        ("L", "i") => Some("Lª"),  // খ্র

        // গ series
        ("M", "i") => Some("Mª"),  // গ্র
        ("M", "a") => Some("»"),   // গ্ধ

        // ঘ series
        ("N", "h") => Some("N¨"),  // ঘ্য
        ("N", "i") => Some("Nª"),  // ঘ্র

        // ঙ series
        ("O", "K") => Some("¼"),   // ঙ্ক
        ("O", "M") => Some("½"),   // ঙ্গ

        // চ series
        ("P", "e") => Some("P¡"),  // চ্ব

        // জ series
        ("R", "T") => Some("Á"),   // জ্ঞ
        ("R", "e") => Some("R¡"),  // জ্ব

        // ঞ series
        ("T", "P") => Some("Â"),   // ঞ্চ
        ("T", "Q") => Some("Ã"),   // ঞ্ছ
        ("T", "R") => Some("Ä"),   // ঞ্জ

        // ট series
        ("U", "U") => Some("Æ"),   // ট্ট

        // ড series
        ("W", "e") => Some("W¡"),  // ড্ব

        // ণ series
        ("Y", "U") => Some("È"),   // ণ্ট
        ("Y", "V") => Some("É"),   // ণ্ঠ
        ("Y", "W") => Some("Ê"),   // ণ্ড

        // ত series
        ("Z", "Z") => Some("Ë"),   // ত্ত
        ("Z", "i") => Some("Î"),   // ত্র

        // দ series
        ("`", "e") => Some("Ø"),   // দ্ব
        ("`", "a") => Some("×"),   // দ্ধ
        ("`", "`") => Some("Ï"),   // দ্দ

        // ধ series
        ("a", "h") => Some("a¨"),  // ধ্য
        ("a", "i") => Some("aª"),  // ধ্র

        // ন series
        ("b", "W") => Some("Û"),   // ন্ড
        ("b", "a") => Some("Ü"),   // ন্ধ

        // প series
        ("c", "U") => Some("Þ"),   // প্ট
        ("c", "i") => Some("cª"),  // প্র

        // ফ series
        ("d", "i") => Some("dª"),  // ফ্র

        // ব series
        ("e", "`") => Some("ã"),   // ব্দ
        ("e", "a") => Some("ä"),   // ব্ধ
        ("e", "e") => Some("e¡"),  // ব্ব

        // ভ series
        ("f", "i") => Some("å"),   // ভ্র

        // ম series
        ("g", "b") => Some("æ"),   // ম্ন

        // য series
        ("h", "i") => Some("hª"),  // য্র

        // ল series
        ("j", "e") => Some("j¡"),  // ল্ব
        ("j", "h") => Some("j¨"),  // ল্য

        // ষ series
        ("l", "Y") => Some("ò"),   // ষ্ণ
        ("l", "U") => Some("ó"),   // ষ্ট
        ("l", "V") => Some("ô"),   // ষ্ঠ

        // স series
        ("m", "e") => Some("m¡"),  // স্ব

        _ => None,
    }
}

fn bijoy_52_unicode(key: KeyStroke) -> Option<&'static str> {
    let ch = ascii_key(key.vk, key.shift)?;

    // Boilerplate Bijoy-style table. Expand this with a verified Bijoy 52
    // layout chart before release, especially for conjunct and kar sequences.
    match ch {
        'a' => Some("ৃ"),
        'A' => Some("র্"),
        's' => Some("ু"),
        'S' => Some("ূ"),
        'd' => Some("ি"),
        'D' => Some("ী"),
        'f' => Some("া"),
        'F' => Some("অ"),
        'g' => Some("্"),
        'G' => Some("।"),
        'h' => Some("ব"),
        'H' => Some("ভ"),
        'j' => Some("ক"),
        'J' => Some("খ"),
        'k' => Some("ত"),
        'K' => Some("থ"),
        'l' => Some("দ"),
        'L' => Some("ধ"),
        ';' => Some("চ"),
        ':' => Some("ছ"),
        '\'' => Some("ট"),
        '"' => Some("ঠ"),
        'q' => Some("ঙ"),
        'Q' => Some("ং"),
        'w' => Some("য"),
        'W' => Some("য়"),
        'e' => Some("ড"),
        'E' => Some("ঢ"),
        'r' => Some("প"),
        'R' => Some("ফ"),
        't' => Some("ট"),
        'T' => Some("ঠ"),
        'y' => Some("চ"),
        'Y' => Some("ছ"),
        'u' => Some("জ"),
        'U' => Some("ঝ"),
        'i' => Some("হ"),
        'I' => Some("ঞ"),
        'o' => Some("গ"),
        'O' => Some("ঘ"),
        'p' => Some("ড়"),
        'P' => Some("ঢ়"),
        'z' => Some("্র"),
        'Z' => Some("্য"),
        'x' => Some("ও"),
        'X' => Some("ঔ"),
        'c' => Some("এ"),
        'C' => Some("ঐ"),
        'v' => Some("র"),
        'V' => Some("ল"),
        'b' => Some("ন"),
        'B' => Some("ণ"),
        'n' => Some("স"),
        'N' => Some("ষ"),
        'm' => Some("ম"),
        'M' => Some("শ"),
        ',' => Some(","),
        '<' => Some("ষ"),
        '.' => Some("."),
        '>' => Some("।"),
        '/' => Some("য়"),
        '?' => Some("?"),
        _ => None,
    }
}

fn bijoy_classic_sutonny(key: KeyStroke) -> Option<&'static str> {
    let ch = ascii_key(key.vk, key.shift)?;

    // SutonnyMJ is a legacy font encoding: these are Latin/ANSI codepoints
    // whose glyphs render as Bangla only when the target text uses SutonnyMJ.
    match ch {
        'a' => Some("„"),
        'A' => Some("©"),
        's' => Some("z"),
        'S' => Some("y"),
        'd' => Some("w"),
        'D' => Some("x"),
        'f' => Some("v"),
        'F' => Some("A"),
        'g' => Some("&"),
        'G' => Some("Ð"),
        'h' => Some("e"),
        'H' => Some("f"),
        'j' => Some("K"),
        'J' => Some("L"),
        'k' => Some("Z"),
        'K' => Some("_"),
        'l' => Some("`"),
        'L' => Some("a"),
        ';' => Some("P"),
        ':' => Some("Q"),
        '\'' => Some("U"),
        '"' => Some("V"),
        'q' => Some("O"),
        'Q' => Some("s"),
        'w' => Some("h"),
        'W' => Some("q"),
        'e' => Some("W"),
        'E' => Some("X"),
        'r' => Some("c"),
        'R' => Some("d"),
        't' => Some("U"),
        'T' => Some("V"),
        'y' => Some("P"),
        'Y' => Some("Q"),
        'u' => Some("R"),
        'U' => Some("S"),
        'i' => Some("n"),
        'I' => Some("T"),
        'o' => Some("M"),
        'O' => Some("N"),
        'p' => Some("o"),
        'P' => Some("p"),
        'z' => Some("ª"),
        'Z' => Some("¨"),
        'x' => Some("I"),
        'X' => Some("J"),
        'c' => Some("G"),
        'C' => Some("H"),
        'v' => Some("i"),
        'V' => Some("j"),
        'b' => Some("b"),
        'B' => Some("Y"),
        'n' => Some("m"),
        'N' => Some("l"),
        'm' => Some("g"),
        'M' => Some("k"),
        _ => None,
    }
}

fn ascii_key(vk: u32, shift: bool) -> Option<char> {
    let c = match vk {
        0x30..=0x39 => char::from_u32(vk)?,
        0x41..=0x5A => {
            let lower = char::from_u32(vk + 32)?;
            if shift {
                lower.to_ascii_uppercase()
            } else {
                lower
            }
        }
        0xBA => {
            if shift {
                ':'
            } else {
                ';'
            }
        }
        0xBB => {
            if shift {
                '+'
            } else {
                '='
            }
        }
        0xBC => {
            if shift {
                '<'
            } else {
                ','
            }
        }
        0xBD => {
            if shift {
                '_'
            } else {
                '-'
            }
        }
        0xBE => {
            if shift {
                '>'
            } else {
                '.'
            }
        }
        0xBF => {
            if shift {
                '?'
            } else {
                '/'
            }
        }
        0xC0 => {
            if shift {
                '~'
            } else {
                '`'
            }
        }
        0xDB => {
            if shift {
                '{'
            } else {
                '['
            }
        }
        0xDC => {
            if shift {
                '|'
            } else {
                '\\'
            }
        }
        0xDD => {
            if shift {
                '}'
            } else {
                ']'
            }
        }
        0xDE => {
            if shift {
                '"'
            } else {
                '\''
            }
        }
        _ => return None,
    };

    Some(c)
}
