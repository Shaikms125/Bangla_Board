use crate::app::TypingMode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassicKarReplacement {
    Static(&'static str),
    Owned(String),
}

impl ClassicKarReplacement {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Static(value) => value,
            Self::Owned(value) => value,
        }
    }
}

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

/// In Unicode mode, when preceded by hasanta (`্`), a kar key produces
/// the corresponding independent vowel (shoroborno) instead.
/// Returns `None` for non-vowel keys (ro-fola, jo-fola, reph, etc.)
pub fn bijoy_unicode_hasanta_vowel(key: KeyStroke) -> Option<&'static str> {
    let ch = ascii_key(key.vk, key.shift)?;
    match ch {
        'c' => Some("এ"),   // e-kar (ে) → independent E
        'C' => Some("ঐ"),   // oi-kar (ৈ) → independent OI
        'f' => Some("আ"),   // a-kar (া) → independent AA
        's' => Some("উ"),   // u-kar (ু) → independent U
        'S' => Some("ঊ"),   // uu-kar (ূ) → independent UU
        'd' => Some("ই"),   // i-kar (ি) → independent I
        'D' => Some("ঈ"),   // ii-kar (ী) → independent II
        'a' => Some("ঋ"),   // ri-kar (ৃ) → independent RI
        'X' => Some("ঔ"),   // au-kar (ৗ) → independent OUH
        _ => None,
    }
}

pub fn is_bijoy_consonant(ch: &str) -> bool {
    let base = matches!(
        ch,
        "K" | "L"
            | "M"
            | "N"
            | "O"
            | "P"
            | "Q"
            | "R"
            | "S"
            | "T"
            | "U"
            | "V"
            | "W"
            | "X"
            | "Y"
            | "Z"
            | "_"
            | "`"
            | "a"
            | "b"
            | "c"
            | "d"
            | "e"
            | "f"
            | "g"
            | "h"
            | "i"
            | "j"
            | "k"
            | "l"
            | "m"
            | "n"
            | "o"
            | "p"
            | "q"
            | "r"
    );
    if base {
        return true;
    }

    matches!(
        ch,
        "°" | "±"
            | "³"
            | "K¡"
            | "µ"
            | "K¬"
            | "¶"
            | "·"
            | "K¥"
            | "Kœ"
            | "¶œ"
            | "¶¡"
            | "¶¥"
            | "L¨"
            | "Lª"
            | "Mœ"
            | "M¥"
            | "Mø"
            | "Mª"
            | "»"
            | "N¨"
            | "Nª"
            | "¼"
            | "½"
            | "•L"
            | "•N"
            | "•¶"
            | "”P"
            | "”Q"
            | "”Q¡"
            | "”T"
            | "P¡"
            | "¾"
            | "¾¡"
            | "À"
            | "Á"
            | "R¡"
            | "Â"
            | "Ã"
            | "Ä"
            | "Å"
            | "Æ"
            | "U¡"
            | "U¥"
            | "Ç"
            | "W¡"
            | "È"
            | "É"
            | "Ê"
            | "Y¦"
            | "Y¥"
            | "Ë"
            | "Ë¡"
            | "Ì"
            | "Zœ"
            | "Z¥"
            | "Z¡"
            | "Î"
            | "_¡"
            | "˜M"
            | "˜N"
            | "Ï"
            | "×"
            | "Ø"
            | "™¢"
            | "Ù"
            | "`ª“"
            | "`ª"
            | "aŸ"
            | "a¥"
            | "›U"
            | "Ú"
            | "Û"
            | "š—"
            | "š—¡"
            | "š¿"
            | "š’"
            | "›`"
            | "›Ø"
            | "Ü"
            | "bœ"
            | "š^"
            | "b¥"
            | "Ý"
            | "Þ"
            | "ß"
            | "cœ"
            | "à"
            | "cø"
            | "á"
            | "d¬"
            | "â"
            | "ã"
            | "ä"
            | "eŸ"
            | "eø"
            | "å"
            | "gœ"
            | "¤ú"
            | "ç"
            | "¤^"
            | "¤¢"
            | "¤£"
            | "¤§"
            | "¤ø"
            | "é"
            | "ê"
            | "ë"
            | "ì"
            | "í"
            | "î"
            | "j¦"
            | "j¥"
            | "jø"
            | "ð"
            | "kœ"
            | "k¦"
            | "k¥"
            | "kø"
            | "®‹"
            | "®Œ"
            | "ó"
            | "ô"
            | "ò"
            | "®ú"
            | "õ"
            | "®§"
            | "¯‹"
            | "¯Œ"
            | "ö"
            | "÷"
            | "¯—"
            | "¯¿"
            | "¯’"
            | "mœ"
            | "¯ú"
            | "ù"
            | "¯^"
            | "¯§"
            | "¯ø"
            | "Q\u{201E}"
            | "Q\u{00AB}"
            | "nè"
            | "ý"
            | "þ"
            | "n¬"
            | "d«"
            | "Nœ"
            | "×¦"
            | "Ü«"
    )
}

pub fn get_suffix_consonant(buffer: &str) -> Option<&str> {
    for (i, _) in buffer.char_indices().rev().take(5) {
        let slice = &buffer[i..];
        if is_bijoy_consonant(slice) {
            return Some(slice);
        }
    }
    None
}

pub fn bijoy_classic_jukto(first: &str, second: &str) -> Option<&'static str> {
    match (first, second) {
        // ক series
        ("K", "K") => Some("°"),  // ক্ক
        ("K", "U") => Some("±"),  // ক্ট
        ("K", "Z") => Some("³"),  // ক্ত
        ("K", "e") => Some("K¡"), // ক্ব
        ("K", "i") => Some("µ"),  // ক্র
        ("K", "j") => Some("K¬"), // ক্ল
        ("K", "l") => Some("¶"),  // ক্ষ
        ("K", "m") => Some("·"),  // ক্স
        ("K", "g") => Some("K¥"), // ক্ম
        ("¶", "Y") => Some("ÿè"), // ক্ষ্ণ
        ("¶", "b") => Some("ÿè"), // ক্ষ্ণ (ক + ষ + ন)
        ("¶", "e") => Some("¶¡"), // ক্ষ্ব
        ("¶", "g") => Some("¶¥"), // ক্ষ্ম
        ("K", "b") => Some("Kè"), // ক্ন

        // খ series
        ("L", "h") => Some("L¨"), // খ্য
        ("L", "i") => Some("Lª"), // খ্র

        // গ series
        ("M", "b") => Some("Mœ"), // গ্ন
        ("M", "g") => Some("M¥"), // গ্ম
        ("M", "j") => Some("Mø"), // গ্ল
        ("M", "i") => Some("Mª"), // গ্র
        ("M", "a") => Some("»"),  // গ্ধ

        // ঘ series
        ("N", "b") => Some("Nœ"), // ঘ্ন
        ("N", "h") => Some("N¨"), // ঘ্য
        ("N", "i") => Some("Nª"), // ঘ্র

        // ঙ series
        ("O", "K") => Some("¼"),  // ঙ্ক
        ("O", "M") => Some("½"),  // ঙ্গ
        ("O", "L") => Some("•L"), // ঙ্খ
        ("O", "N") => Some("•N"), // ঙ্ঘ
        ("¼", "l") => Some("•¶"), // ঙ্ক্ষ

        // চ series
        ("P", "P") => Some("”P"),   // চ্চ
        ("P", "Q") => Some("”Q"),   // চ্ছ
        ("”Q", "e") => Some("”Q¡"), // চ্ছ্ব
        ("P", "T") => Some("”T"),   // চ্ঞ
        ("P", "e") => Some("P¡"),   // চ্ব

        // ছ series
        ("Q", "i") => Some("Q«"), // ছ + ro-fola

        // জ series
        ("R", "R") => Some("¾"),  // জ্জ
        ("¾", "e") => Some("¾¡"), // জ্জ্ব
        ("R", "S") => Some("À"),  // জ্ঝ
        ("R", "T") => Some("Á"),  // জ্ঞ
        ("R", "e") => Some("R¡"), // জ্ব

        // ঞ series
        ("T", "P") => Some("Â"), // ঞ্চ
        ("T", "Q") => Some("Ã"), // ঞ্ছ
        ("T", "R") => Some("Ä"), // ঞ্জ
        ("T", "S") => Some("Å"), // ঞ্ঝ

        // ট series
        ("U", "U") => Some("Æ"),  // ট্ট
        ("U", "e") => Some("U¡"), // ট্ব
        ("U", "g") => Some("U¥"), // ট্ম

        // ড series
        ("W", "W") => Some("Ç"),  // ড্ড
        ("W", "e") => Some("W¡"), // ড্ব

        // ণ series
        ("Y", "U") => Some("È"),  // ণ্ট
        ("Y", "V") => Some("É"),  // ণ্ঠ
        ("Y", "W") => Some("Ê"),  // ণ্ড
        ("Y", "e") => Some("Y¦"), // ণ্ব
        ("Y", "g") => Some("Y¥"), // ণ্ম

        // ত series
        ("Z", "Z") => Some("Ë"),  // ত্ত
        ("Ë", "e") => Some("Ë¡"), // ত্ত্ব
        ("Z", "_") => Some("Ì"),  // ত্থ
        ("Z", "b") => Some("Zœ"), // ত্ন
        ("Z", "g") => Some("Z¥"), // ত্ম
        ("Z", "e") => Some("Z¡"), // ত্ব
        ("Z", "i") => Some("Î"),  // ত্র

        // থ series
        ("_", "e") => Some("_¡"), // থ্ব

        // দ series
        ("`", "M") => Some("˜M"), // দ্গ
        ("`", "N") => Some("˜N"), // দ্ঘ
        ("`", "`") => Some("Ï"),  // দ্দ
        ("`", "a") => Some("×"),  // দ্ধ
        ("×", "e") => Some("×¦"), // দ্ধ্ব
        ("`", "e") => Some("Ø"),  // দ্ব
        ("`", "f") => Some("™¢"), // দ্ভ
        ("`", "g") => Some("Ù"),  // দ্ম
        ("`", "i") => Some("`ª"), // দ্র

        // ধ series
        ("a", "e") => Some("aŸ"), // ধ্ব
        ("a", "g") => Some("a¥"), // ধ্ম

        // ন series
        ("b", "U") => Some("›U"),   // ন্ট
        ("b", "V") => Some("Ú"),    // ন্ঠ
        ("b", "W") => Some("Û"),    // ন্ড
        ("b", "Z") => Some("š—"),   // ন্ত
        ("š—", "e") => Some("š—¡"), // ন্ত্ব
        ("š—", "i") => Some("š¿"),  // ন্ত্র
        ("b", "_") => Some("š’"),   // ন্থ
        ("b", "`") => Some("›`"),   // ন্দ
        ("›`", "e") => Some("›Ø"),  // ন্দ্ব
        ("b", "a") => Some("Ü"),    // ন্ধ
        ("Ü", "i") => Some("Ü«"),   // ন্ধ্র
        ("b", "b") => Some("bœ"),   // ন্ন
        ("b", "e") => Some("š^"),   // ন্ব
        ("b", "g") => Some("b¥"),   // ন্ম
        ("b", "m") => Some("Ý"),    // ন্স

        // প series
        ("c", "U") => Some("Þ"),  // প্ট
        ("c", "Z") => Some("ß"),  // প্ত
        ("c", "b") => Some("cœ"), // প্ন
        ("c", "c") => Some("à"),  // প্প
        ("c", "j") => Some("cø"), // প্ল
        ("c", "m") => Some("á"),  // প্স

        // ফ series
        ("d", "j") => Some("d¬"), // ফ্ল
        ("d", "i") => Some("d«"), // ফ্র

        // ব series
        ("e", "R") => Some("â"),  // ব্জ
        ("e", "`") => Some("ã"),  // ব্দ
        ("e", "a") => Some("ä"),  // ব্ধ
        ("e", "e") => Some("eŸ"), // ব্ব
        ("e", "j") => Some("eø"), // ব্ল

        // ভ series
        ("f", "i") => Some("å"), // ভ্র

        // ম series
        ("g", "b") => Some("gœ"),  // ম্ন
        ("g", "c") => Some("¤ú"),  // ম্প
        ("g", "d") => Some("ç"),   // ম্ফ
        ("g", "e") => Some("¤^"),  // ম্ব
        ("g", "f") => Some("¤¢"),  // ম্ভ
        ("¤¢", "i") => Some("¤£"), // ম্ভ্র
        ("g", "g") => Some("¤§"),  // ম্ম
        ("g", "j") => Some("¤ø"),  // ম্ল

        // ল series
        ("j", "K") => Some("é"),  // ল্ক
        ("j", "M") => Some("ê"),  // ল্গ
        ("j", "U") => Some("ë"),  // ল্ট
        ("j", "W") => Some("ì"),  // ল্ড
        ("j", "c") => Some("í"),  // ল্প
        ("j", "d") => Some("î"),  // ল্ফ
        ("j", "e") => Some("j¦"), // ল্ব
        ("j", "g") => Some("j¥"), // ল্ম
        ("j", "j") => Some("jø"), // ল্ল

        // শ series
        ("k", "P") => Some("ð"),  // শ্চ
        ("k", "b") => Some("kœ"), // শ্ন
        ("k", "e") => Some("k¦"), // শ্ব
        ("k", "g") => Some("k¥"), // শ্ম
        ("k", "j") => Some("kø"), // শ্ল

        // ষ series
        ("l", "K") => Some("®‹"),  // ষ্ক
        ("®‹", "i") => Some("®Œ"), // ষ্ক্র
        ("l", "U") => Some("ó"),   // ষ্ট
        ("l", "V") => Some("ô"),   // ষ্ঠ
        ("l", "Y") => Some("ò"),   // ষ্ণ
        ("l", "c") => Some("®ú"),  // ষ্প
        ("l", "d") => Some("õ"),   // ষ্ফ
        ("l", "g") => Some("®§"),  // ষ্ম

        // স series
        ("m", "K") => Some("¯‹"),  // স্ক
        ("¯‹", "i") => Some("¯Œ"), // স্ক্র
        ("m", "L") => Some("ö"),   // স্খ
        ("m", "U") => Some("÷"),   // স্ট
        ("m", "Z") => Some("¯—"),  // স্ত
        ("¯—", "i") => Some("¯¿"), // স্ত্র
        ("m", "_") => Some("¯’"),  // স্থ
        ("m", "b") => Some("mœ"),  // স্ন
        ("m", "c") => Some("¯ú"),  // স্প
        ("m", "d") => Some("ù"),   // স্ফ
        ("m", "e") => Some("¯^"),  // স্ব
        ("m", "g") => Some("¯§"),  // স্ম
        ("m", "j") => Some("¯ø"),   // স্ল

        // হ series
        ("n", "Y") => Some("nè"), // হ্ণ
        ("n", "b") => Some("ý"),  // হ্ন
        ("n", "g") => Some("þ"),  // হ্ম
        ("n", "j") => Some("n¬"), // হ্ল

        _ => None,
    }
}

pub fn bijoy_classic_fola(first: &str, second: &str) -> Option<String> {
    if !is_bijoy_consonant(first) {
        return None;
    }

    match second {
        "h" => Some(format!("{first}\u{00A8}")), // y-fola
        "i" => Some(format!("{first}\u{00AA}")), // r-fola
        "e" => Some(format!("{first}\u{00A1}")), // b-fola
        "j" => Some(format!("{first}\u{00AC}")), // l-fola
        _ => None,
    }
}

const ALTERNATIVE_KAR_CONSONANTS: &[&str] = &[
    "K", "O", "P", "Q", "S", "T", "U", "V", "W", "X", "Z", "d", "f",
];

pub fn bijoy_classic_contextual_kar(consonant: &str, kar: &str) -> Option<ClassicKarReplacement> {
    if is_classic_short_u_kar(kar) {
        handle_short_u_kar(consonant)
    } else if is_classic_long_u_kar(kar) {
        handle_long_u_kar(consonant)
    } else if is_classic_ri_kar(kar) {
        handle_ri_kar(consonant)
    } else {
        None
    }
}

fn handle_short_u_kar(consonant: &str) -> Option<ClassicKarReplacement> {
    match consonant {
        // Special case glyphs for short u kar
        "M" => Some(ClassicKarReplacement::Static("\u{00B8}")), // gu
        "M\u{00AA}" => Some(ClassicKarReplacement::Static("M\u{00AA}y")), // gru
        "i" => Some(ClassicKarReplacement::Static("i\u{00E6}")), // ru
        "k" => Some(ClassicKarReplacement::Static("\u{00EF}")), // shu
        "n" => Some(ClassicKarReplacement::Static("\u{00FB}")), // hu
        "o" => Some(ClassicKarReplacement::Static("o\u{2013}")), // rru
        "\u{0161}\u{2014}" => Some(ClassicKarReplacement::Static("\u{0161}\u{2018}")), // ntu
        "\u{00AF}\u{2014}" => Some(ClassicKarReplacement::Static("\u{00AF}\u{2018}")), // stu
        "`\u{00AA}" => Some(ClassicKarReplacement::Static("`\u{00AA}\u{201C}")), // dru
        // Alternate case for visual purposes
        _ if ALTERNATIVE_KAR_CONSONANTS.contains(&consonant) => {
            Some(ClassicKarReplacement::Owned(format!("{consonant}z")))
        }
        // Default case
        _ => None,
    }
}

fn handle_long_u_kar(consonant: &str) -> Option<ClassicKarReplacement> {
    match consonant {
        // Special case glyphs for long u kar
        "i" => Some(ClassicKarReplacement::Static("i\u{0192}")), // ruu
        "o" => Some(ClassicKarReplacement::Static("o\u{201A}")), // rruu
        // Alternate case for visual purposes
        _ if ALTERNATIVE_KAR_CONSONANTS.contains(&consonant) => {
            Some(ClassicKarReplacement::Owned(format!("{consonant}\u{201A}")))
        }
        // Default case
        _ => None,
    }
}

fn handle_ri_kar(consonant: &str) -> Option<ClassicKarReplacement> {
    match consonant {
        // Special case glyphs for ri kar
        "n" => Some(ClassicKarReplacement::Static("\u{00FC}")), // hri
        "Q" => Some(ClassicKarReplacement::Static("Q„")), // ছ + ri-kar → Q«
        // Alternate case for visual purposes
        _ if ALTERNATIVE_KAR_CONSONANTS.contains(&consonant) => {
            Some(ClassicKarReplacement::Owned(format!("{consonant}\u{2026}")))
        }
        // Default case
        _ => None,
    }
}

fn is_classic_short_u_kar(kar: &str) -> bool {
    matches!(kar, "z" | "y" | "\u{00E6}" | "\u{201C}" | "\u{2013}")
}

fn is_classic_long_u_kar(kar: &str) -> bool {
    kar == "~"
}

fn is_classic_ri_kar(kar: &str) -> bool {
    matches!(kar, "\u{201E}" | "\u{2026}")
}

pub fn bijoy_classic_hasanta_vowel(key: KeyStroke) -> Option<&'static str> {
    match ascii_key(key.vk, key.shift)? {
        'f' => Some("Av"),
        'd' => Some("B"),
        'D' => Some("C"),
        's' => Some("D"),
        'S' => Some("E"),
        'a' => Some("F"),
        'c' => Some("G"),
        'C' => Some("H"),
        'x' => Some("I"),
        'X' => Some("J"),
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
        'X' => Some("ৗ"),
        'c' => Some("ে"),
        'C' => Some("ৈ"),
        'v' => Some("র"),
        'V' => Some("ল"),
        'b' => Some("ন"),
        'B' => Some("ণ"),
        'n' => Some("স"),
        'N' => Some("ষ"),
        'm' => Some("ম"),
        'M' => Some("শ"),
        '\\' => Some("ৎ"),
        '|' => Some("ঃ"),
        '\'' => Some("’"),
        '"' => Some("”"),
        '`' => Some("‘"),
        '~' => Some("“"),
        '0' if !key.shift => Some("০"),
        '1' if !key.shift => Some("১"),
        '2' if !key.shift => Some("২"),
        '3' if !key.shift => Some("৩"),
        '4' if !key.shift => Some("৪"),
        '4' if key.shift => Some("৳"),
        '5' if !key.shift => Some("৫"),
        '6' if !key.shift => Some("৬"),
        '7' if !key.shift => Some("৭"),
        '7' if key.shift => Some("ঁ"),
        '8' if !key.shift => Some("৮"),
        '9' if !key.shift => Some("৯"),
        _ => None,
    }
}

fn bijoy_classic_sutonny(key: KeyStroke) -> Option<&'static str> {
    let ch = ascii_key(key.vk, key.shift)?;

    // SutonnyMJ is a legacy font encoding: these are Latin/ANSI codepoints
    // whose glyphs render as Bangla only when the target text uses SutonnyMJ.
    match ch {
        '7' if key.shift => Some("u"),
        'a' => Some("„"),
        'A' => Some("©"),
        's' => Some("y"),
        'S' => Some("~"),
        'd' => Some("w"),
        'D' => Some("x"),
        'f' => Some("v"),
        'F' => Some("A"),
        'g' => Some("&"),
        'G' => Some("|"),
        'h' => Some("e"),
        'H' => Some("f"),
        'j' => Some("K"),
        'J' => Some("L"),
        'k' => Some("Z"),
        'K' => Some("_"),
        'l' => Some("`"),
        'L' => Some("a"),
        '\\' => Some("r"),
        '|' => Some("t"),
        '"' => Some("Ó"),
        '\'' => Some("Õ"),
        '`' => Some("Ô"),
        '~' => Some("Ò"),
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
        'z' => Some("&i"),
        'Z' => Some("&h"),
        'x' => Some("I"),
        'X' => Some("Š"),
        'c' => Some("†"),
        'C' => Some("ˆ"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_fola_falls_back_for_any_consonant() {
        assert_eq!(bijoy_classic_fola("K", "h").as_deref(), Some("K\u{00A8}"));
        assert_eq!(bijoy_classic_fola("M", "i").as_deref(), Some("M\u{00AA}"));
        assert_eq!(bijoy_classic_fola("P", "e").as_deref(), Some("P\u{00A1}"));
    }

    #[test]
    fn classic_ksha_has_explicit_jukto_mapping() {
        assert_eq!(bijoy_classic_jukto("K", "l"), Some("\u{00B6}"));
    }

    #[test]
    fn classic_vowel_keys_default_to_kars() {
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x43,
                    shift: false,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("\u{2020}")
        );
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x43,
                    shift: true,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("\u{02C6}")
        );
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x58,
                    shift: true,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("\u{0160}")
        );
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x53,
                    shift: false,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("y")
        );
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x53,
                    shift: true,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("~")
        );
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x41,
                    shift: false,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("\u{201E}")
        );
    }

    #[test]
    fn classic_danda_key_emits_pipe() {
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x47,
                    shift: true,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("|")
        );
    }

    #[test]
    fn classic_direct_fola_keys_emit_hasanta_sequences() {
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x5A,
                    shift: false,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("&i")
        );
        assert_eq!(
            translate(
                TypingMode::Classic,
                KeyStroke {
                    vk: 0x5A,
                    shift: true,
                    ctrl: false,
                    alt: false,
                },
            ),
            Some("&h")
        );
    }

    #[test]
    fn classic_contextual_kars_use_legacy_glyph_variants() {
        let cases = [
            ("M", "y", "\u{00B8}"),
            ("M\u{00AA}", "y", "M\u{00AA}y"),
            ("i", "y", "i\u{00E6}"),
            ("k", "y", "\u{00EF}"),
            ("n", "y", "\u{00FB}"),
            ("\u{0161}\u{2014}", "y", "\u{0161}\u{2018}"),
            ("\u{00AF}\u{2014}", "y", "\u{00AF}\u{2018}"),
            ("`\u{00AA}", "y", "`\u{00AA}\u{201C}"),
            ("i", "~", "i\u{0192}"),
            ("n", "\u{201E}", "\u{00FC}"),
        ];

        for (consonant, kar, expected) in cases {
            assert_eq!(
                bijoy_classic_contextual_kar(consonant, kar).map(|value| value.as_str().to_owned()),
                Some(expected.to_owned())
            );
        }

        assert_eq!(
            bijoy_classic_contextual_kar("g", "y").map(|value| value.as_str().to_owned()),
            None
        );
    }

    #[test]
    fn classic_contextual_short_u_accepts_z_alternate() {
        let cases = [
            ("M", "\u{00B8}"),
            ("M\u{00AA}", "M\u{00AA}y"),
            ("i", "i\u{00E6}"),
            ("k", "\u{00EF}"),
            ("n", "\u{00FB}"),
            ("\u{0161}\u{2014}", "\u{0161}\u{2018}"),
            ("\u{00AF}\u{2014}", "\u{00AF}\u{2018}"),
            ("`\u{00AA}", "`\u{00AA}\u{201C}"),
        ];

        for (consonant, expected) in cases {
            assert_eq!(
                bijoy_classic_contextual_kar(consonant, "z").map(|value| value.as_str().to_owned()),
                Some(expected.to_owned())
            );
        }
    }

    #[test]
    fn classic_short_u_uses_z_for_bijoy_classic_consonants() {
        let cases = [
            ("K", "Kz"),
            ("O", "Oz"),
            ("P", "Pz"),
            ("Q", "Qz"),
            ("S", "Sz"),
            ("T", "Tz"),
            ("U", "Uz"),
            ("V", "Vz"),
            ("W", "Wz"),
            ("X", "Xz"),
            ("Z", "Zz"),
            ("d", "dz"),
            ("f", "fz"),
        ];

        for (consonant, expected) in cases {
            assert_eq!(
                bijoy_classic_contextual_kar(consonant, "y").map(|value| value.as_str().to_owned()),
                Some(expected.to_owned())
            );
        }
    }

    #[test]
    fn classic_short_u_keeps_y_for_rounder_consonants() {
        for consonant in [
            "L", "N", "R", "Y", "_", "`", "a", "b", "c", "e", "g", "h", "j", "l", "m", "p", "q",
        ] {
            assert_eq!(bijoy_classic_contextual_kar(consonant, "y"), None);
        }
    }

    #[test]
    fn classic_long_u_follows_short_u_variant_groups() {
        let alternative_cases = [("K", "K\u{201A}"), ("O", "O\u{201A}"), ("d", "d\u{201A}")];

        for (consonant, expected) in alternative_cases {
            assert_eq!(
                bijoy_classic_contextual_kar(consonant, "~").map(|value| value.as_str().to_owned()),
                Some(expected.to_owned())
            );
        }

        assert_eq!(
            bijoy_classic_contextual_kar("i", "~").map(|value| value.as_str().to_owned()),
            Some("i\u{0192}".to_owned())
        );
        assert_eq!(
            bijoy_classic_contextual_kar("o", "~").map(|value| value.as_str().to_owned()),
            Some("o\u{201A}".to_owned())
        );

        for consonant in ["L", "e", "g", "j", "m", "q"] {
            assert_eq!(bijoy_classic_contextual_kar(consonant, "~"), None);
        }
    }

    #[test]
    fn classic_ri_kar_follows_short_u_variant_groups() {
        let alternative_cases = [("K", "K\u{2026}"), ("O", "O\u{2026}"), ("d", "d\u{2026}")];

        for (consonant, expected) in alternative_cases {
            assert_eq!(
                bijoy_classic_contextual_kar(consonant, "\u{201E}")
                    .map(|value| value.as_str().to_owned()),
                Some(expected.to_owned())
            );
        }

        assert_eq!(
            bijoy_classic_contextual_kar("n", "\u{201E}").map(|value| value.as_str().to_owned()),
            Some("\u{00FC}".to_owned())
        );

        for consonant in ["L", "e", "g", "j", "m", "q"] {
            assert_eq!(bijoy_classic_contextual_kar(consonant, "\u{201E}"), None);
        }
    }

    #[test]
    fn classic_hasanta_vowel_keys_return_independent_vowels() {
        let cases = [
            (0x46, false, "Av"),
            (0x44, false, "B"),
            (0x44, true, "C"),
            (0x53, false, "D"),
            (0x53, true, "E"),
            (0x41, false, "F"),
            (0x43, false, "G"),
            (0x43, true, "H"),
            (0x58, false, "I"),
            (0x58, true, "J"),
        ];

        for (vk, shift, expected) in cases {
            assert_eq!(
                bijoy_classic_hasanta_vowel(KeyStroke {
                    vk,
                    shift,
                    ctrl: false,
                    alt: false,
                }),
                Some(expected)
            );
        }
    }

    #[test]
    fn unicode_hasanta_vowel_returns_vowels_for_kar_keys() {
        let cases = [
            (0x43, false, "এ"),   // c → e-kar
            (0x43, true, "ঐ"),    // C → oi-kar
            (0x46, false, "আ"),   // f → a-kar
            (0x53, false, "উ"),   // s → u-kar
            (0x53, true, "ঊ"),    // S → uu-kar
            (0x44, false, "ই"),   // d → i-kar
            (0x44, true, "ঈ"),    // D → ii-kar
            (0x41, false, "ঋ"),   // a → ri-kar
            (0x58, true, "ঔ"),    // X → au-kar
        ];

        for (vk, shift, expected) in cases {
            assert_eq!(
                bijoy_unicode_hasanta_vowel(KeyStroke { vk, shift, ctrl: false, alt: false }),
                Some(expected)
            );
        }
    }

    #[test]
    fn unicode_hasanta_vowel_returns_none_for_non_vowel_keys() {
        // These should NOT produce independent vowels
        let non_vowels = [
            (0x5A, false),  // z → ro-fola
            (0x5A, true),   // Z → jo-fola
            (0x41, true),   // A → reph
            (0x48, false),  // h → ব (consonant)
            (0x4A, false),  // j → ক (consonant)
            (0x47, false),  // g → hasanta itself
            (0x47, true),   // G → দাড়ি
        ];

        for (vk, shift) in non_vowels {
            assert_eq!(
                bijoy_unicode_hasanta_vowel(KeyStroke { vk, shift, ctrl: false, alt: false }),
                None
            );
        }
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