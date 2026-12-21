//! Searching text as a reader means it: without regard to case or diacritics, across line breaks
//! and runs of white space, a stream at a time.
//!
//! [`fold`] says what a code point is to a search: ignored (a soft hyphen, a zero-width
//! character, a combining mark, a control), white space, or one to three code points compared,
//! in lower case and without diacritics, a ligature spelled out. Latin (Basic Latin, Latin-1,
//! Latin Extended-A, the Romanian comma letters), Greek and Cyrillic fold; `ё` is `е`. Other
//! scripts are compared as they are.
//!
//! A [`Query`] is folded once: its runs of white space are one space, and white space at either
//! end goes. A [`Matcher`] then takes the code points of a text one at a time, each with a
//! position of the caller's (any `Copy + Ord + Default` type: a byte offset, a place in a book),
//! folds them the same way and reports each match with the positions of its first and last code
//! point. It keeps a bit per unit of the query (shift-and), so each code point costs the same
//! whatever the text, and it allocates only when it is made. Matches do not overlap: after one, the next starts afresh.
//! Words cut at a line end are given back to the matcher whole by the caller; where the caller
//! cannot tell whether a hyphen at a line end belongs to the word, [`Matcher::push_optional`]
//! takes it as either.

use std::ops::Range;

use crate::{Codepoints, is_combining_mark};

/// The most units a [`Query`] keeps after folding: the matcher keeps a bit for each.
pub const MAX_QUERY_UNITS: usize = 64;

/// The unit a run of white space folds to.
pub const SPACE: u32 = 0x20;

/// What a code point is to a search ([`fold`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folded {
    /// Not compared, as if it were not there.
    Ignored,
    /// White space: a run of it is one [`SPACE`].
    Space,
    /// The code points compared: the first `.1` of them.
    Units([u32; 3], u8),
}

impl Folded {
    const fn one(cp: u32) -> Self {
        Self::Units([cp, 0, 0], 1)
    }

    const fn two(a: u8, b: u8) -> Self {
        Self::Units([a as u32, b as u32, 0], 2)
    }

    const fn three(a: u8, b: u8, c: u8) -> Self {
        Self::Units([a as u32, b as u32, c as u32], 3)
    }

    /// The units compared: none for an ignored code point, [`SPACE`] for white space.
    pub fn units(&self) -> &[u32] {
        match self {
            Self::Ignored => &[],
            Self::Space => &[SPACE],
            Self::Units(units, len) => &units[..usize::from(*len).min(3)],
        }
    }
}

/// The base letters of Latin-1 from U+00C0, upper case then lower case. `*` is `ae`, `%` is
/// `ss`, `$` is `þ`, `#` the code point itself.
const LATIN_1: &[u8; 64] = b"aaaaaa*ceeeeiiiidnooooo#ouuuuy$%aaaaaa*ceeeeiiiidnooooo#ouuuuy#y";

/// The base letters of Latin Extended-A, from U+0100. `*` is `ij`, `%` is `oe`, `$` is `ŋ`,
/// `#` the code point itself.
const LATIN_EXTENDED_A: &[u8; 128] = b"aaaaaaccccccccddddeeeeeeeeeegggggggghhhhiiiiiiiiii**jjkk#lllllll\
lllnnnnnnn$#oooooo%%rrrrrrssssssssttttttuuuuuuuuuuuuwwyyyzzzzzzs";

/// What `cp` is to a search: see the [module](self).
pub fn fold(cp: u32) -> Folded {
    match cp {
        0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 => {
            Folded::Space
        }
        0x41..=0x5A => Folded::one(cp + 0x20),
        0x21..=0x7E => Folded::one(cp),
        // Controls, the soft hyphen, zero-width characters, the combining grapheme joiner,
        // variation selectors, the byte order mark.
        0x00..=0x1F | 0x7F..=0x9F | 0xAD | 0x200B..=0x200F | 0x2060..=0x2064 | 0xFE00..=0xFE0F | 0xFEFF => {
            Folded::Ignored
        }
        // Combining marks, Cyrillic ones among them.
        _ if is_combining_mark(cp) || (0x483..=0x489).contains(&cp) => Folded::Ignored,
        0xC0..=0xFF => latin(LATIN_1[(cp - 0xC0) as usize], cp, (b'a', b'e'), (b's', b's'), 0xFE),
        0x100..=0x17F => latin(LATIN_EXTENDED_A[(cp - 0x100) as usize], cp, (b'i', b'j'), (b'o', b'e'), 0x14B),
        0x218 | 0x219 => Folded::one(u32::from(b's')),
        0x21A | 0x21B => Folded::one(u32::from(b't')),
        0x2BC | 0x2018 | 0x2019 => Folded::one(u32::from(b'\'')),
        0x2010 | 0x2011 => Folded::one(u32::from(b'-')),
        0x370..=0x3FF => Folded::one(greek(cp)),
        0x400..=0x4FF => Folded::one(cyrillic(cp)),
        0xFB00 => Folded::two(b'f', b'f'),
        0xFB01 => Folded::two(b'f', b'i'),
        0xFB02 => Folded::two(b'f', b'l'),
        0xFB03 => Folded::three(b'f', b'f', b'i'),
        0xFB04 => Folded::three(b'f', b'f', b'l'),
        0xFB05 | 0xFB06 => Folded::two(b's', b't'),
        _ => Folded::one(cp),
    }
}

/// A Latin letter by its entry in a table: a base letter, or one of the three specials.
fn latin(entry: u8, cp: u32, star: (u8, u8), percent: (u8, u8), dollar: u32) -> Folded {
    match entry {
        b'*' => Folded::two(star.0, star.1),
        b'%' => Folded::two(percent.0, percent.1),
        b'$' => Folded::one(dollar),
        b'#' => Folded::one(cp),
        letter => Folded::one(u32::from(letter)),
    }
}

fn greek(cp: u32) -> u32 {
    const ALPHA: u32 = 0x3B1;
    const EPSILON: u32 = 0x3B5;
    const ETA: u32 = 0x3B7;
    const IOTA: u32 = 0x3B9;
    const OMICRON: u32 = 0x3BF;
    const UPSILON: u32 = 0x3C5;
    const OMEGA: u32 = 0x3C9;
    match cp {
        0x386 | 0x3AC => ALPHA,
        0x388 | 0x3AD => EPSILON,
        0x389 | 0x3AE => ETA,
        0x38A | 0x390 | 0x3AA | 0x3AF | 0x3CA => IOTA,
        0x38C | 0x3CC => OMICRON,
        0x38E | 0x3AB | 0x3B0 | 0x3CB | 0x3CD => UPSILON,
        0x38F | 0x3CE => OMEGA,
        0x391..=0x3A1 | 0x3A3..=0x3A9 => cp + 0x20,
        // Final sigma.
        0x3C2 => 0x3C3,
        _ => cp,
    }
}

fn cyrillic(cp: u32) -> u32 {
    const IE: u32 = 0x435;
    match cp {
        // Ѐ, Ё, ѐ, ё are е.
        0x400 | 0x401 | 0x450 | 0x451 => IE,
        0x402..=0x40F => cp + 0x50,
        0x410..=0x42F => cp + 0x20,
        0x4C0 => 0x4CF,
        0x460..=0x481 | 0x48A..=0x4BF | 0x4D0..=0x4FF if cp.is_multiple_of(2) => cp + 1,
        0x4C1..=0x4CE if !cp.is_multiple_of(2) => cp + 1,
        _ => cp,
    }
}

/// A text to search for, folded ([`fold`]): at least one unit, at most [`MAX_QUERY_UNITS`],
/// with no white space at either end and none twice in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    units: Vec<u32>,
}

impl Query {
    /// The query of `text` (UTF-8, decoded leniently), cut after [`MAX_QUERY_UNITS`] units
    /// between two code points; `None` if nothing of it is compared.
    pub fn new(text: &[u8]) -> Option<Self> {
        let mut units = Vec::new();
        for cp in Codepoints::new(text) {
            let folded = fold(cp);
            let unit = folded.units();
            if folded == Folded::Space && units.last().is_none_or(|last| *last == SPACE) {
                continue;
            }
            if units.len() + unit.len() > MAX_QUERY_UNITS {
                break;
            }
            units.extend_from_slice(unit);
        }
        while units.last() == Some(&SPACE) {
            units.pop();
        }
        (!units.is_empty()).then_some(Self { units })
    }

    /// The units compared, in order.
    pub fn units(&self) -> &[u32] {
        &self.units
    }
}

/// A match: the positions the caller gave with its first and its last code point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found<P> {
    pub first: P,
    pub last: P,
}

/// Finds a [`Query`] in a text given a code point at a time ([`Matcher::push`]), each with a
/// position `P` of the caller's. See the [module](self).
#[derive(Debug, Clone)]
pub struct Matcher<P> {
    /// For each ASCII unit, a bit for every place of the query it stands at.
    ascii: [u64; 128],
    /// The same for the other units of the query, sorted by unit.
    others: Vec<(u32, u64)>,
    /// The bit of the last unit of the query.
    last_bit: u64,
    /// Bit `i`: the units `0..=i` of the query match the text up to here.
    state: u64,
    /// The position of the first code point of each partial match of `state`: only those of
    /// its bits mean anything.
    starts: [P; MAX_QUERY_UNITS],
    /// The last unit was a space: the next space is the same run.
    in_space: bool,
}

impl<P: Copy + Ord + Default> Matcher<P> {
    pub fn new(query: &Query) -> Self {
        let mut ascii = [0u64; 128];
        let mut others: Vec<(u32, u64)> = Vec::new();
        for (index, &unit) in query.units.iter().enumerate() {
            let bit = 1u64 << index;
            match usize::try_from(unit).ok().and_then(|unit| ascii.get_mut(unit)) {
                Some(mask) => *mask |= bit,
                None => match others.binary_search_by_key(&unit, |(other, _)| *other) {
                    Ok(at) => others[at].1 |= bit,
                    Err(at) => others.insert(at, (unit, bit)),
                },
            }
        }
        // A query holds 1 to MAX_QUERY_UNITS units.
        let last_bit = 1u64 << (query.units.len().clamp(1, MAX_QUERY_UNITS) - 1);
        Self { ascii, others, last_bit, state: 0, starts: [P::default(); MAX_QUERY_UNITS], in_space: false }
    }

    fn mask(&self, unit: u32) -> u64 {
        match usize::try_from(unit).ok().and_then(|unit| self.ascii.get(unit)) {
            Some(mask) => *mask,
            None => self.others.binary_search_by_key(&unit, |(other, _)| *other).map_or(0, |at| self.others[at].1),
        }
    }

    /// Takes one unit at `at`; with `optional`, the unit may as well not be in the text.
    fn step(&mut self, unit: u32, at: P, optional: bool) -> Option<Found<P>> {
        let next = ((self.state << 1) | 1) & self.mask(unit);
        // From the last place down, so that the start of the place before is still the old one.
        let mut bits = next;
        while bits != 0 {
            let index = 63 - bits.leading_zeros() as usize;
            bits &= !(1u64 << index);
            // Bit `index` of `next` needs bit `index - 1` of `state`, whose start is still the old.
            let start = if index == 0 { at } else { self.starts[index - 1] };
            // Both with and without the optional unit: the longer match.
            let kept = optional && self.state & (1u64 << index) != 0;
            self.starts[index] = if kept { start.min(self.starts[index]) } else { start };
        }
        self.state = if optional { self.state | next } else { next };
        if self.state & self.last_bit == 0 {
            return None;
        }
        let first = self.starts[self.last_bit.trailing_zeros() as usize];
        self.state = 0;
        Some(Found { first, last: at })
    }

    /// Takes the code point `cp` of the text at `at`: the match that it ends, if any (of two
    /// that a ligature ends, the first).
    pub fn push(&mut self, cp: u32, at: P) -> Option<Found<P>> {
        match fold(cp) {
            Folded::Ignored => None,
            Folded::Space => self.space(at),
            folded => {
                self.in_space = false;
                let mut found = None;
                for &unit in folded.units() {
                    let ended = self.step(unit, at, false);
                    found = found.or(ended);
                }
                found
            }
        }
    }

    /// White space at `at`, such as the end of a line or the gap between two words that the
    /// caller does not have as a code point: a run of it is one space.
    pub fn space(&mut self, at: P) -> Option<Found<P>> {
        if std::mem::replace(&mut self.in_space, true) {
            return None;
        }
        self.step(SPACE, at, false)
    }

    /// Takes the code point `cp` at `at` as one that may or may not be in the text, such as a
    /// hyphen at the end of a line that may be the layout's: the matches go on both with and
    /// without it. A code point that folds to more than one unit, or to white space, is taken
    /// as ignored.
    pub fn push_optional(&mut self, cp: u32, at: P) -> Option<Found<P>> {
        match fold(cp) {
            Folded::Units([unit, ..], 1) => self.step(unit, at, true),
            _ => None,
        }
    }

    /// Forgets the partial matches, as at the start of a text.
    pub fn reset(&mut self) {
        self.state = 0;
        self.in_space = false;
    }

    /// Where the longest partial match starts, if a match is under way: the text so far ends
    /// with a part of the query.
    pub fn pending(&self) -> Option<P> {
        if self.state == 0 {
            return None;
        }
        Some(self.starts[63 - self.state.leading_zeros() as usize])
    }
}

/// The matches of `query` in `text`, from the left and not overlapping, as the byte ranges of
/// their code points.
pub fn find_all(query: &Query, text: &[u8]) -> Vec<Range<usize>> {
    let mut matcher = Matcher::new(query);
    let mut found = Vec::new();
    let mut codepoints = Codepoints::new(text);
    let mut at = 0;
    while let Some(cp) = codepoints.next() {
        let end = text.len() - codepoints.rest().len();
        if let Some(Found { first, last }) = matcher.push(cp, (at, end)) {
            found.push(first.0..last.1);
        }
        at = end;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(text: &str) -> Query {
        Query::new(text.as_bytes()).expect("a query")
    }

    fn found<'a>(needle: &str, text: &'a str) -> Vec<&'a str> {
        find_all(&query(needle), text.as_bytes()).into_iter().map(|range| &text[range]).collect()
    }

    fn folded(text: &str) -> String {
        text.chars()
            .flat_map(|c| fold(u32::from(c)).units().to_vec())
            .map(|unit| char::from_u32(unit).expect("a character"))
            .collect()
    }

    #[test]
    fn folds_case_and_latin_diacritics() {
        assert_eq!(folded("ÀÉÎÕÜçñøÿ"), "aeioucnoy");
        assert_eq!(folded("Æsir Œuvre Straße ĲSSEL"), "aesir oeuvre strasse ijssel");
        assert_eq!(folded("ĄČĎĚĞĦĮĽŁŃŐŘŠŤŮŰŸŹŻŽ"), "acdeghillnorstuuyzzz");
        assert_eq!(folded("Şțș"), "sts");
        assert_eq!(folded("ÞŊĸ×÷"), "þŋĸ×÷");
    }

    #[test]
    fn folds_cyrillic_and_greek() {
        assert_eq!(folded("ЁЛКА ёлка Ѐ"), "елка елка е");
        assert_eq!(folded("ПРИВЕТ Йод ЇЄҐЎ"), "привет йод їєґў");
        assert_eq!(folded("ѢѣӀӁҊ"), "ѣѣӏӂҋ");
        assert_eq!(folded("ΆΈΉΊΌΎΏ ΣΟΦΊΑ σοφός"), "αεηιουω σοφια σοφοσ");
    }

    #[test]
    fn ignores_soft_hyphens_marks_and_zero_widths() {
        assert_eq!(fold(0xAD), Folded::Ignored);
        assert_eq!(fold(0x301), Folded::Ignored);
        assert_eq!(fold(0x200B), Folded::Ignored);
        assert_eq!(fold(0xFEFF), Folded::Ignored);
        assert_eq!(fold(0xA0), Folded::Space);
        assert_eq!(fold(0x3000), Folded::Space);
        assert_eq!(folded("ﬁnd ﬄy ’"), "find ffly '");
    }

    #[test]
    fn a_query_folds_trims_and_collapses_white_space() {
        assert_eq!(query("  Big \t\u{A0} Cat ").units(), &[98, 105, 103, 32, 99, 97, 116]);
        assert!(Query::new(b"  \xC2\xAD ").is_none());
        assert!(Query::new(b"").is_none());
        let long = query(&"ab".repeat(100));
        assert_eq!(long.units().len(), MAX_QUERY_UNITS);
        // A ligature is not cut in half at the limit.
        let cut = query(&format!("{}\u{FB03}", "a".repeat(62)));
        assert_eq!(cut.units().len(), 62);
    }

    #[test]
    fn finds_regardless_of_case_and_diacritics() {
        assert_eq!(
            found("cafe", "Café, CAFÉ and cafe\u{301}!"),
            ["Café", "CAFÉ", "cafe"],
            "a mark after the last letter is not of the match"
        );
        assert_eq!(found("Ёлка", "елка, ЁЛКА, ёлочка"), ["елка", "ЁЛКА"]);
        assert_eq!(found("strasse", "Die Straße"), ["Straße"]);
        assert_eq!(found("find", "the ﬁnd"), ["ﬁnd"]);
    }

    #[test]
    fn white_space_runs_match_one_space_and_soft_hyphens_vanish() {
        assert_eq!(found("big cat", "a big\n\t  cat, a big\u{A0}cat, a bigcat"), ["big\n\t  cat", "big\u{A0}cat"]);
        assert_eq!(found("hyphenation", "hy\u{AD}phen\u{AD}ation"), ["hy\u{AD}phen\u{AD}ation"]);
        assert!(found("big cat", "bigcat").is_empty());
    }

    #[test]
    fn matches_do_not_overlap_and_repeat() {
        assert_eq!(found("aa", "aaaaa"), ["aa", "aa"]);
        assert_eq!(found("abab", "abababab"), ["abab", "abab"]);
        assert_eq!(found("aab", "aaab"), ["aab"]);
        assert_eq!(found("x", "xxx").len(), 3);
    }

    #[test]
    fn broken_bytes_match_nothing_but_replacements() {
        let text = b"ab\xFFcd ab\xC3cd";
        let ranges = find_all(&query("cd"), text);
        assert_eq!(ranges, [3..5, 9..11]);
        assert!(find_all(&query("ab"), &text[..2]).len() == 1);
    }

    #[test]
    fn spaces_given_between_words_join_them() {
        let mut matcher = Matcher::new(&query("good day"));
        let words = ["Good", "day", "good", "dayz"];
        let mut found = Vec::new();
        for (index, word) in words.iter().enumerate() {
            if index > 0 {
                matcher.space((index, 0));
                // A second space is the same run.
                matcher.space((index, 0));
            }
            for (offset, c) in word.char_indices() {
                if let Some(hit) = matcher.push(u32::from(c), (index, offset)) {
                    found.push(hit);
                }
            }
        }
        assert_eq!(found, [Found { first: (0, 0), last: (1, 2) }, Found { first: (2, 0), last: (3, 2) }]);
    }

    #[test]
    fn an_optional_hyphen_matches_with_and_without_it() {
        // "hyphen-" at a line end, "ation" on the next: the hyphen may be the layout's.
        let run = |needle: &str| {
            let mut matcher = Matcher::new(&query(needle));
            let mut found = None;
            for (at, c) in "hyphen".chars().enumerate() {
                found = found.or(matcher.push(u32::from(c), at));
            }
            found = found.or(matcher.push_optional(u32::from('-'), 6));
            for (at, c) in "ation".chars().enumerate() {
                found = found.or(matcher.push(u32::from(c), 7 + at));
            }
            found
        };
        assert_eq!(run("hyphenation"), Some(Found { first: 0, last: 11 }));
        assert_eq!(run("hyphen-ation"), Some(Found { first: 0, last: 11 }));
        assert_eq!(run("n-a"), Some(Found { first: 5, last: 7 }));
        assert_eq!(run("hyphen ation"), None);
    }

    #[test]
    fn a_pending_match_tells_where_it_starts() {
        let mut matcher = Matcher::new(&query("end of"));
        for (at, c) in "the end".chars().enumerate() {
            assert!(matcher.push(u32::from(c), at).is_none());
        }
        assert_eq!(matcher.pending(), Some(4));
        matcher.space(7);
        assert_eq!(matcher.pending(), Some(4));
        matcher.reset();
        assert_eq!(matcher.pending(), None);
    }

    #[test]
    fn a_query_of_the_most_units_matches() {
        let text = "x".repeat(MAX_QUERY_UNITS);
        let needle = format!("y{text}");
        assert_eq!(found(&text, &needle), [text.as_str()]);
        let other: String = (0..MAX_QUERY_UNITS).map(|i| char::from_u32(0x430 + (i % 32) as u32).unwrap()).collect();
        assert_eq!(found(&other, &format!("Я{}", other.to_uppercase())).len(), 1);
    }

    /// The matches of a plain search over the folded units of the text, white space collapsed
    /// as the matcher does: the oracle of the matcher.
    fn naive(query: &Query, text: &str) -> Vec<Range<usize>> {
        let mut units: Vec<(u32, Range<usize>)> = Vec::new();
        for (at, c) in text.char_indices() {
            let folded = fold(u32::from(c));
            if folded == Folded::Space && units.last().is_some_and(|(unit, _)| *unit == SPACE) {
                continue;
            }
            units.extend(folded.units().iter().map(|unit| (*unit, at..at + c.len_utf8())));
        }
        let needle = query.units();
        let (mut found, mut index) = (Vec::new(), 0);
        while index + needle.len() <= units.len() {
            if units[index..index + needle.len()].iter().map(|(unit, _)| *unit).eq(needle.iter().copied()) {
                let range = units[index].1.start..units[index + needle.len() - 1].1.end;
                // Of two matches that end in one code point, the matcher gives the first.
                if found.last().is_none_or(|last: &Range<usize>| last.end != range.end) {
                    found.push(range);
                }
                index += needle.len();
            } else {
                index += 1;
            }
        }
        found
    }

    #[test]
    fn matches_as_a_plain_search_of_the_folded_text() {
        let alphabet: Vec<char> = "aAbBéÉeE ё Ёе\u{AD}-\u{A0}\tßs\u{301}x\u{FB01}f".chars().collect();
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move |below: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % below as u64) as usize
        };
        for _ in 0..4000 {
            let text: String = (0..next(40)).map(|_| alphabet[next(alphabet.len())]).collect();
            let needle: String = (0..1 + next(4)).map(|_| alphabet[next(alphabet.len())]).collect();
            let Some(query) = Query::new(needle.as_bytes()) else { continue };
            assert_eq!(find_all(&query, text.as_bytes()), naive(&query, &text), "{needle:?} in {text:?}");
        }
    }
}
