//! Emoji-Darstellung nach Unicode: Welche Grapheme erscheinen als farbiges Emoji?
//!
//! cosmic-text kennt keine Emoji-Darstellung, sondern nimmt für ein Zeichen die erste Schrift der
//! Fallback-Kette, die es enthält. Unter Linux steht dort „DejaVu Sans“ vor „Noto Color Emoji“ –
//! deshalb kam `⚡` einfarbig heraus. Velt setzt Emoji-Grapheme darum ausdrücklich mit der
//! farbigen Emoji-Schrift (siehe `TextSystem::layout`).

use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// Emoji_Presentation=Yes (Unicode 16.0): diese Zeichen erscheinen auch ohne Variantenselektor
/// als Emoji. Alle anderen Emoji-fähigen Zeichen (`☺`, `©`, `♥` …) sind Text, solange kein
/// U+FE0F folgt.
#[rustfmt::skip]
const EMOJI_PRESENTATION: &[(u32, u32)] = &[
    (0x231A, 0x231B), (0x23E9, 0x23EC), (0x23F0, 0x23F0), (0x23F3, 0x23F3), (0x25FD, 0x25FE), (0x2614, 0x2615),
    (0x2648, 0x2653), (0x267F, 0x267F), (0x2693, 0x2693), (0x26A1, 0x26A1), (0x26AA, 0x26AB), (0x26BD, 0x26BE),
    (0x26C4, 0x26C5), (0x26CE, 0x26CE), (0x26D4, 0x26D4), (0x26EA, 0x26EA), (0x26F2, 0x26F3), (0x26F5, 0x26F5),
    (0x26FA, 0x26FA), (0x26FD, 0x26FD), (0x2705, 0x2705), (0x270A, 0x270B), (0x2728, 0x2728), (0x274C, 0x274C),
    (0x274E, 0x274E), (0x2753, 0x2755), (0x2757, 0x2757), (0x2795, 0x2797), (0x27B0, 0x27B0), (0x27BF, 0x27BF),
    (0x2B1B, 0x2B1C), (0x2B50, 0x2B50), (0x2B55, 0x2B55), (0x1F004, 0x1F004), (0x1F0CF, 0x1F0CF), (0x1F18E, 0x1F18E),
    (0x1F191, 0x1F19A), (0x1F1E6, 0x1F1FF), (0x1F201, 0x1F201), (0x1F21A, 0x1F21A), (0x1F22F, 0x1F22F),
    (0x1F232, 0x1F236), (0x1F238, 0x1F23A), (0x1F250, 0x1F251), (0x1F300, 0x1F320), (0x1F32D, 0x1F335),
    (0x1F337, 0x1F37C), (0x1F37E, 0x1F393), (0x1F3A0, 0x1F3CA), (0x1F3CF, 0x1F3D3), (0x1F3E0, 0x1F3F0),
    (0x1F3F4, 0x1F3F4), (0x1F3F8, 0x1F43E), (0x1F440, 0x1F440), (0x1F442, 0x1F4FC), (0x1F4FF, 0x1F53D),
    (0x1F54B, 0x1F54E), (0x1F550, 0x1F567), (0x1F57A, 0x1F57A), (0x1F595, 0x1F596), (0x1F5A4, 0x1F5A4),
    (0x1F5FB, 0x1F64F), (0x1F680, 0x1F6C5), (0x1F6CC, 0x1F6CC), (0x1F6D0, 0x1F6D2), (0x1F6D5, 0x1F6D7),
    (0x1F6DC, 0x1F6DF), (0x1F6EB, 0x1F6EC), (0x1F6F4, 0x1F6FC), (0x1F7E0, 0x1F7EB), (0x1F7F0, 0x1F7F0),
    (0x1F90C, 0x1F93A), (0x1F93C, 0x1F945), (0x1F947, 0x1F9FF), (0x1FA70, 0x1FA7C), (0x1FA80, 0x1FA89),
    (0x1FA8F, 0x1FAC6), (0x1FACE, 0x1FADC), (0x1FADF, 0x1FAE9), (0x1FAF0, 0x1FAF8),
];

/// Textdarstellung erzwingen (VS15).
const TEXT_SELECTOR: char = '\u{FE0E}';
/// Emoji-Darstellung erzwingen (VS16).
const EMOJI_SELECTOR: char = '\u{FE0F}';
/// Keycap-Kombinationszeichen (`1️⃣`, `#️⃣`).
const KEYCAP: char = '\u{20E3}';

fn emoji_presentation(c: char) -> bool {
    let c = c as u32;
    c >= EMOJI_PRESENTATION[0].0
        && EMOJI_PRESENTATION
            .binary_search_by(|&(lo, hi)| {
                if hi < c {
                    std::cmp::Ordering::Less
                } else if lo > c {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .is_ok()
}

/// Erscheint dieses Graphem als Emoji? Ja bei einem Emoji_Presentation-Zeichen (auch in ZWJ-
/// Sequenzen, Flaggen, Hauttönen), bei VS16 oder Keycap; VS15 erzwingt Text.
fn is_emoji(grapheme: &str) -> bool {
    let mut emoji = false;
    for c in grapheme.chars() {
        match c {
            TEXT_SELECTOR => return false,
            EMOJI_SELECTOR | KEYCAP => emoji = true,
            c => emoji |= emoji_presentation(c),
        }
    }
    emoji
}

/// Byte-Bereiche aufeinanderfolgender Emoji-Grapheme in `text`. Ohne Zeichen ab U+2000 (also
/// für fast jeden lateinischen Text) gibt es nichts zu tun – dann ohne Graphem-Zerlegung und
/// ohne Allokation.
pub(crate) fn emoji_runs(text: &str) -> Vec<Range<usize>> {
    // Alle Kandidaten (U+20E3, ab U+231A, U+FE0F) sind in UTF-8 mindestens 0xE2 im Startbyte.
    if !text.bytes().any(|b| b >= 0xE2) {
        return Vec::new();
    }
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (i, g) in text.grapheme_indices(true) {
        if !is_emoji(g) {
            continue;
        }
        let end = i + g.len();
        match runs.last_mut() {
            Some(run) if run.end == i => run.end = end,
            _ => runs.push(i..end),
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_disjoint() {
        for w in EMOJI_PRESENTATION.windows(2) {
            assert!(w[0].0 <= w[0].1 && w[0].1 < w[1].0, "{:X?} / {:X?}", w[0], w[1]);
        }
        assert!(emoji_presentation('⚡') && emoji_presentation('🚀') && emoji_presentation('✅'));
        assert!(!emoji_presentation('☺') && !emoji_presentation('©') && !emoji_presentation('a'));
    }

    fn runs(s: &str) -> Vec<&str> {
        emoji_runs(s).into_iter().map(|r| &s[r]).collect()
    }

    #[test]
    fn runs_follow_unicode_presentation() {
        // Der Linux-Fehler: ⚡ ist Emoji_Presentation und gehört in die Farbschrift.
        assert_eq!(runs("Strom ⚡ an"), ["⚡"]);
        assert_eq!(runs("🚀🚀 los"), ["🚀🚀"], "benachbarte Emoji bilden einen Lauf");
        // Text-Standard bleibt Text – außer mit VS16; VS15 erzwingt Text.
        assert!(runs("☺ © ♥ ✓ → ★").is_empty());
        assert_eq!(runs("☺\u{FE0F} ©\u{FE0F}"), ["☺\u{FE0F}", "©\u{FE0F}"]);
        assert!(runs("⚡\u{FE0E}").is_empty());
        // Keycaps, Flaggen, Hauttöne, ZWJ-Familien und Tag-Sequenzen bleiben ganze Grapheme.
        assert_eq!(runs("Taste 1\u{FE0F}\u{20E3}, # bleibt"), ["1\u{FE0F}\u{20E3}"]);
        assert_eq!(runs("🇩🇪 👍🏽 👨‍👩‍👧"), ["🇩🇪", "👍🏽", "👨‍👩‍👧"]);
        assert_eq!(runs("❤\u{FE0F}\u{200D}🔥!"), ["❤\u{FE0F}\u{200D}🔥"]);
        assert_eq!(
            runs("🏴\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}"),
            ["🏴\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}"]
        );
        // Kein Kandidat: keine Arbeit, keine Allokation.
        assert_eq!(emoji_runs("Grüße aus Köln, 120 FPS").capacity(), 0);
        assert!(runs("a – b … c").is_empty());
        assert!(runs("日本語のテキスト").is_empty());
    }
}
