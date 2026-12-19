//! A minimal Unicode bidirectional algorithm (UAX #9) for lines that mix right-to-left text
//! (Hebrew, Arabic) with left-to-right text and numbers.
//!
//! What it does: the bidi class of every code point from a compact table ([`class`]); the
//! paragraph level from the first strong character (rules P2 and P3, [`paragraph_level`]); the
//! weak, neutral and implicit rules (W1 to W7, N1 and N2, I1 and I2) and the separators of L1
//! ([`resolve`]); the reordering of a line (L2, [`reorder`]); and mirrored brackets in
//! right-to-left runs (L4, [`mirror`]). A paragraph can be resolved in pieces, a word at a time,
//! with what each piece sees of the text around it ([`Context`], [`summarize`]): the result is
//! that of the whole paragraph, as no rule but N1 looks past a space, and N1 looks only for the
//! nearest strong direction.
//!
//! What it leaves out: the explicit embeddings, overrides and isolates (U+202A to U+202E, U+2066
//! to U+2069) are removed like the boundary neutrals (X9), so a paragraph is one isolating run
//! sequence at its own level; the bracket pairs of N0 are resolved as other neutrals; levels go
//! up to 2.

use crate::Codepoints;

/// The bidi class of a code point (UAX #9, table 4), less the explicit formatting classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BidiClass {
    /// Left to right.
    L,
    /// Right to left (Hebrew).
    R,
    /// Arabic letter.
    AL,
    /// European number.
    EN,
    /// European separator (`+`, `-`).
    ES,
    /// European terminator (`#`, `$`, `%`, currency signs).
    ET,
    /// Arabic number.
    AN,
    /// Common separator (`,`, `.`, `/`, `:`, no-break space).
    CS,
    /// Non-spacing mark.
    NSM,
    /// Boundary neutral (controls, joiners, and here the explicit formatting characters).
    BN,
    /// Paragraph separator.
    B,
    /// Segment separator (tab).
    S,
    /// White space.
    WS,
    /// Other neutral.
    ON,
}

const ALL: [BidiClass; 14] = [
    BidiClass::L,
    BidiClass::R,
    BidiClass::AL,
    BidiClass::EN,
    BidiClass::ES,
    BidiClass::ET,
    BidiClass::AN,
    BidiClass::CS,
    BidiClass::NSM,
    BidiClass::BN,
    BidiClass::B,
    BidiClass::S,
    BidiClass::WS,
    BidiClass::ON,
];

impl BidiClass {
    fn from_u8(value: u8) -> Self {
        ALL.get(usize::from(value)).copied().unwrap_or(BidiClass::ON)
    }

    fn is_neutral(self) -> bool {
        matches!(self, BidiClass::B | BidiClass::S | BidiClass::WS | BidiClass::ON | BidiClass::BN)
    }

    /// The direction of a resolved class for rule N1, numbers counting as right to left;
    /// `None` for a neutral.
    fn direction(self) -> Option<Dir> {
        match self {
            BidiClass::L => Some(Dir::Ltr),
            BidiClass::R | BidiClass::AL | BidiClass::EN | BidiClass::AN => Some(Dir::Rtl),
            _ => None,
        }
    }
}

/// A direction: of a paragraph, of a run, of the strong text around a neutral.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Dir {
    #[default]
    Ltr,
    Rtl,
}

impl Dir {
    /// The direction of a level: right to left when odd.
    pub const fn of_level(level: u8) -> Self {
        if level % 2 == 1 { Dir::Rtl } else { Dir::Ltr }
    }

    /// The level of a paragraph in this direction.
    pub const fn level(self) -> u8 {
        match self {
            Dir::Ltr => 0,
            Dir::Rtl => 1,
        }
    }

    const fn strong(self) -> BidiClass {
        match self {
            Dir::Ltr => BidiClass::L,
            Dir::Rtl => BidiClass::R,
        }
    }
}

/// The code points that are not left to right, as `(first, last, class)`, sorted and disjoint.
/// Every other code point is [`BidiClass::L`]. From the UCD (`DerivedBidiClass.txt`), with the
/// blocks a book may use; scripts beyond them take the class of their block's main letters.
#[rustfmt::skip]
const RANGES: &[(u32, u32, BidiClass)] = {
    use BidiClass::*;
    &[
        (0x0000, 0x0008, BN), (0x0009, 0x0009, S), (0x000A, 0x000A, B), (0x000B, 0x000B, S),
        (0x000C, 0x000C, WS), (0x000D, 0x000D, B), (0x000E, 0x001B, BN), (0x001C, 0x001E, B),
        (0x001F, 0x001F, S), (0x0020, 0x0020, WS), (0x0021, 0x0022, ON), (0x0023, 0x0025, ET),
        (0x0026, 0x002A, ON), (0x002B, 0x002B, ES), (0x002C, 0x002C, CS), (0x002D, 0x002D, ES),
        (0x002E, 0x002F, CS), (0x0030, 0x0039, EN), (0x003A, 0x003A, CS), (0x003B, 0x0040, ON),
        (0x005B, 0x0060, ON), (0x007B, 0x007E, ON), (0x007F, 0x0084, BN), (0x0085, 0x0085, B),
        (0x0086, 0x009F, BN), (0x00A0, 0x00A0, CS), (0x00A1, 0x00A1, ON), (0x00A2, 0x00A5, ET),
        (0x00A6, 0x00A9, ON), (0x00AB, 0x00AC, ON), (0x00AD, 0x00AD, BN), (0x00AE, 0x00AF, ON),
        (0x00B0, 0x00B1, ET), (0x00B2, 0x00B3, EN), (0x00B4, 0x00B4, ON), (0x00B6, 0x00B8, ON),
        (0x00B9, 0x00B9, EN), (0x00BB, 0x00BF, ON), (0x00D7, 0x00D7, ON), (0x00F7, 0x00F7, ON),
        (0x02B9, 0x02BA, ON), (0x02C2, 0x02CF, ON), (0x02D2, 0x02DF, ON), (0x02E5, 0x02ED, ON),
        (0x02EF, 0x02FF, ON), (0x0300, 0x036F, NSM), (0x0374, 0x0375, ON), (0x037E, 0x037E, ON),
        (0x0384, 0x0385, ON), (0x0387, 0x0387, ON), (0x03F6, 0x03F6, ON), (0x0483, 0x0489, NSM),
        (0x058A, 0x058A, ON), (0x058D, 0x058E, ON), (0x058F, 0x058F, ET), (0x0590, 0x0590, R),
        (0x0591, 0x05BD, NSM), (0x05BE, 0x05BE, R), (0x05BF, 0x05BF, NSM), (0x05C0, 0x05C0, R),
        (0x05C1, 0x05C2, NSM), (0x05C3, 0x05C3, R), (0x05C4, 0x05C5, NSM), (0x05C6, 0x05C6, R),
        (0x05C7, 0x05C7, NSM), (0x05C8, 0x05FF, R), (0x0600, 0x0605, AN), (0x0606, 0x0607, ON),
        (0x0608, 0x0608, AL), (0x0609, 0x060A, ET), (0x060B, 0x060B, AL), (0x060C, 0x060C, CS),
        (0x060D, 0x060D, AL), (0x060E, 0x060F, ON), (0x0610, 0x061A, NSM), (0x061B, 0x064A, AL),
        (0x064B, 0x065F, NSM), (0x0660, 0x0669, AN), (0x066A, 0x066A, ET), (0x066B, 0x066C, AN),
        (0x066D, 0x066F, AL), (0x0670, 0x0670, NSM), (0x0671, 0x06D5, AL), (0x06D6, 0x06DC, NSM),
        (0x06DD, 0x06DD, AN), (0x06DE, 0x06DE, ON), (0x06DF, 0x06E4, NSM), (0x06E5, 0x06E6, AL),
        (0x06E7, 0x06E8, NSM), (0x06E9, 0x06E9, ON), (0x06EA, 0x06ED, NSM), (0x06EE, 0x06EF, AL),
        (0x06F0, 0x06F9, EN), (0x06FA, 0x0710, AL), (0x0711, 0x0711, NSM), (0x0712, 0x072F, AL),
        (0x0730, 0x074A, NSM), (0x074B, 0x07A5, AL), (0x07A6, 0x07B0, NSM), (0x07B1, 0x07BF, AL),
        (0x07C0, 0x07EA, R), (0x07EB, 0x07F3, NSM), (0x07F4, 0x07F5, R), (0x07F6, 0x07F9, ON),
        (0x07FA, 0x07FC, R), (0x07FD, 0x07FD, NSM), (0x07FE, 0x085F, R), (0x0860, 0x0897, AL),
        (0x0898, 0x089F, NSM), (0x08A0, 0x08C9, AL), (0x08CA, 0x08E1, NSM), (0x08E2, 0x08E2, AN),
        (0x08E3, 0x08FF, NSM), (0x0E31, 0x0E31, NSM), (0x0E34, 0x0E3A, NSM), (0x0E3F, 0x0E3F, ET),
        (0x0E47, 0x0E4E, NSM), (0x1680, 0x1680, WS), (0x180E, 0x180E, BN), (0x1DC0, 0x1DFF, NSM),
        (0x2000, 0x200A, WS), (0x200B, 0x200D, BN), (0x200F, 0x200F, R), (0x2010, 0x2027, ON),
        (0x2028, 0x2028, WS), (0x2029, 0x2029, B), (0x202A, 0x202E, BN), (0x202F, 0x202F, CS),
        (0x2030, 0x2034, ET), (0x2035, 0x2043, ON), (0x2044, 0x2044, CS), (0x2045, 0x205E, ON),
        (0x205F, 0x205F, WS), (0x2060, 0x206F, BN), (0x2070, 0x2070, EN), (0x2074, 0x2079, EN),
        (0x207A, 0x207B, ES), (0x207C, 0x207E, ON), (0x2080, 0x2089, EN), (0x208A, 0x208B, ES),
        (0x208C, 0x208E, ON), (0x20A0, 0x20CF, ET), (0x20D0, 0x20FF, NSM), (0x2100, 0x2101, ON),
        (0x2103, 0x2106, ON), (0x2108, 0x2109, ON), (0x2114, 0x2114, ON), (0x2116, 0x2118, ON),
        (0x211E, 0x2123, ON), (0x2125, 0x2125, ON), (0x2127, 0x2127, ON), (0x2129, 0x2129, ON),
        (0x212E, 0x212E, ET), (0x213A, 0x213B, ON), (0x2140, 0x2144, ON), (0x214A, 0x214D, ON),
        (0x2150, 0x215F, ON), (0x2189, 0x218B, ON), (0x2190, 0x2211, ON), (0x2212, 0x2212, ES),
        (0x2213, 0x2213, ET), (0x2214, 0x2487, ON), (0x2488, 0x249B, EN), (0x24EA, 0x27FF, ON),
        (0x2900, 0x2BFF, ON), (0x2CE5, 0x2CEA, ON), (0x2CEF, 0x2CF1, NSM), (0x2CF9, 0x2CFF, ON),
        (0x2DE0, 0x2DFF, NSM), (0x2E00, 0x2E5D, ON), (0x2E80, 0x2FFF, ON), (0x3000, 0x3000, WS),
        (0x3001, 0x3004, ON), (0x3008, 0x3020, ON), (0x302A, 0x302D, NSM), (0x3030, 0x3030, ON),
        (0x3036, 0x3037, ON), (0x303D, 0x303F, ON), (0x3099, 0x309A, NSM), (0x309B, 0x309C, ON),
        (0x30A0, 0x30A0, ON), (0x30FB, 0x30FB, ON), (0x31C0, 0x31E3, ON), (0x321D, 0x321E, ON),
        (0x3250, 0x325F, ON), (0x327C, 0x327E, ON), (0x32B1, 0x32BF, ON), (0x32CC, 0x32CF, ON),
        (0x3377, 0x337A, ON), (0x33DE, 0x33DF, ON), (0x33FF, 0x33FF, ON), (0x4DC0, 0x4DFF, ON),
        (0xA490, 0xA4C6, ON), (0xFB1D, 0xFB1D, R), (0xFB1E, 0xFB1E, NSM), (0xFB1F, 0xFB28, R),
        (0xFB29, 0xFB29, ES), (0xFB2A, 0xFB4F, R), (0xFB50, 0xFD3D, AL), (0xFD3E, 0xFD3F, ON),
        (0xFD40, 0xFDCF, AL), (0xFDF0, 0xFDFC, AL), (0xFDFD, 0xFDFF, ON), (0xFE00, 0xFE0F, NSM),
        (0xFE10, 0xFE19, ON), (0xFE20, 0xFE2F, NSM), (0xFE30, 0xFE4F, ON), (0xFE50, 0xFE50, CS),
        (0xFE51, 0xFE51, ON), (0xFE52, 0xFE52, CS), (0xFE54, 0xFE54, ON), (0xFE55, 0xFE55, CS),
        (0xFE56, 0xFE5E, ON), (0xFE5F, 0xFE5F, ET), (0xFE60, 0xFE61, ON), (0xFE62, 0xFE63, ES),
        (0xFE64, 0xFE66, ON), (0xFE68, 0xFE68, ON), (0xFE69, 0xFE6A, ET), (0xFE6B, 0xFE6B, ON),
        (0xFE70, 0xFEFE, AL), (0xFEFF, 0xFEFF, BN), (0xFF01, 0xFF02, ON), (0xFF03, 0xFF05, ET),
        (0xFF06, 0xFF0A, ON), (0xFF0B, 0xFF0B, ES), (0xFF0C, 0xFF0C, CS), (0xFF0D, 0xFF0D, ES),
        (0xFF0E, 0xFF0F, CS), (0xFF10, 0xFF19, EN), (0xFF1A, 0xFF1A, CS), (0xFF1B, 0xFF20, ON),
        (0xFF3B, 0xFF40, ON), (0xFF5B, 0xFF65, ON), (0xFFE0, 0xFFE1, ET), (0xFFE2, 0xFFE4, ON),
        (0xFFE5, 0xFFE6, ET), (0xFFE8, 0xFFEE, ON), (0xFFF9, 0xFFFD, ON), (0x10800, 0x10FFF, R),
        (0x1E800, 0x1EFFF, R), (0xE0001, 0xE007F, BN), (0xE0100, 0xE01EF, NSM),
    ]
};

/// The bidi class of a code point.
pub fn class(cp: u32) -> BidiClass {
    if matches!(cp, 0x41..=0x5A | 0x61..=0x7A) {
        return BidiClass::L;
    }
    let index = RANGES.partition_point(|&(_, last, _)| last < cp);
    match RANGES.get(index) {
        Some(&(first, _, class)) if first <= cp => class,
        _ => BidiClass::L,
    }
}

/// Whether a code point is right to left (Hebrew, Arabic and the other scripts of class R or
/// AL) or an Arabic number: a text without such code points in a left-to-right paragraph needs
/// no reordering.
pub fn is_rtl(cp: u32) -> bool {
    matches!(class(cp), BidiClass::R | BidiClass::AL | BidiClass::AN)
}

/// The mirrored glyph of a bracket in a right-to-left run (rule L4, the pairs of
/// `BidiMirroring.txt` a book is likely to use); the code point itself for any other.
pub const fn mirror(cp: u32) -> u32 {
    match cp {
        0x28 => 0x29,
        0x29 => 0x28,
        0x3C => 0x3E,
        0x3E => 0x3C,
        0x5B => 0x5D,
        0x5D => 0x5B,
        0x7B => 0x7D,
        0x7D => 0x7B,
        0xAB => 0xBB,
        0xBB => 0xAB,
        0x2039 => 0x203A,
        0x203A => 0x2039,
        0x2045 => 0x2046,
        0x2046 => 0x2045,
        0x207D => 0x207E,
        0x207E => 0x207D,
        0x208D => 0x208E,
        0x208E => 0x208D,
        0x2264 => 0x2265,
        0x2265 => 0x2264,
        0x3008..=0x3011 | 0x3014..=0x301B => cp ^ 1,
        0xFF08 => 0xFF09,
        0xFF09 => 0xFF08,
        0xFF1C => 0xFF1E,
        0xFF1E => 0xFF1C,
        0xFF3B => 0xFF3D,
        0xFF3D => 0xFF3B,
        0xFF5B => 0xFF5D,
        0xFF5D => 0xFF5B,
        0xFF5F => 0xFF60,
        0xFF60 => 0xFF5F,
        0xFF62 => 0xFF63,
        0xFF63 => 0xFF62,
        _ => cp,
    }
}

/// The level of a paragraph by its first strong character (rules P2 and P3): 1 when it is
/// right to left, 0 when it is left to right, `None` without one.
pub fn paragraph_level(text: &[u8]) -> Option<u8> {
    Codepoints::new(text).find_map(|cp| match class(cp) {
        BidiClass::L => Some(0),
        BidiClass::R | BidiClass::AL => Some(1),
        _ => None,
    })
}

/// What a piece of a paragraph sees of the text around it: the paragraph's direction at its
/// start and end ([`Context::paragraph`]), or what the pieces before and after give
/// ([`Summary::after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Context {
    /// The piece starts the paragraph: a mark at its start takes the paragraph's direction
    /// (W1, sos); otherwise it follows a space and is neutral.
    pub start: bool,
    /// The last strong class before the piece, L, R or AL (rules W2 and W7).
    pub strong: BidiClass,
    /// The direction of the last character before the piece that is not neutral once the weak
    /// rules ran, numbers counting as right to left (rule N1).
    pub before: Dir,
    /// The direction of the first such character after the piece.
    pub after: Dir,
}

impl Context {
    /// A whole paragraph of a level: its direction at both ends.
    pub const fn paragraph(level: u8) -> Self {
        let dir = Dir::of_level(level);
        Self { start: true, strong: dir.strong(), before: dir, after: dir }
    }
}

/// What a piece of a paragraph gives the pieces around it ([`summarize`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Summary {
    /// The direction of its first character that is not neutral once the weak rules ran.
    pub first: Option<Dir>,
    /// The direction of its last such character.
    pub last: Option<Dir>,
    /// Its last strong class, L, R or AL.
    pub strong: Option<BidiClass>,
}

impl Summary {
    /// The context of the piece after this one, from the context of this one: the strong class
    /// and the direction before it.
    pub fn after(&self, context: &Context) -> (BidiClass, Dir) {
        (self.strong.unwrap_or(context.strong), self.last.unwrap_or(context.before))
    }
}

/// The classes of the code points of `text` after the weak rules W1 to W7, without the
/// boundary neutrals (X9): they are `classes[offset..count]`, `count` being the number of code
/// points and `offset` that of the boundary neutrals; `None` when `classes` is shorter than the
/// count. The last strong class before the text is `strong`; `start`: the text starts the
/// paragraph, whose direction `strong` then is (sos).
fn weak_classes(
    text: &[u8],
    strong: BidiClass,
    start: bool,
    classes: &mut [u8],
) -> Option<(usize, usize, Option<BidiClass>)> {
    let mut count = 0;
    for cp in Codepoints::new(text) {
        *classes.get_mut(count)? = class(cp) as u8;
        count += 1;
    }
    // X9: the boundary neutrals go; the others move to the end, in their order.
    let mut kept = count;
    for i in (0..count).rev() {
        if classes[i] != BidiClass::BN as u8 {
            kept -= 1;
            classes[kept] = classes[i];
        }
    }
    let offset = kept;
    let t = &mut classes[offset..count];
    let count_kept = t.len();
    let get = |t: &[u8], i: usize| BidiClass::from_u8(t[i]);
    // W1: a mark takes the class of the code point before it; at the start of the paragraph its
    // direction (sos), at the start of another piece, after a space, a neutral's.
    for i in 0..count_kept {
        if get(t, i) == BidiClass::NSM {
            t[i] = match i {
                0 if start => strong as u8,
                0 => BidiClass::ON as u8,
                _ => t[i - 1],
            };
        }
    }
    // W2: a European number after an Arabic letter is an Arabic number.
    let mut last = strong;
    let mut last_strong = None;
    for i in 0..count_kept {
        match get(t, i) {
            class @ (BidiClass::L | BidiClass::R | BidiClass::AL) => {
                last = class;
                last_strong = Some(class);
            }
            BidiClass::EN if last == BidiClass::AL => t[i] = BidiClass::AN as u8,
            _ => {}
        }
    }
    // W3: Arabic letters are right to left.
    for class in t.iter_mut() {
        if *class == BidiClass::AL as u8 {
            *class = BidiClass::R as u8;
        }
    }
    // W4: one separator between two numbers of a kind joins them.
    for i in 1..count_kept.saturating_sub(1) {
        let (before, here, after) = (get(t, i - 1), get(t, i), get(t, i + 1));
        let joined = match here {
            BidiClass::ES => before == BidiClass::EN && after == BidiClass::EN,
            BidiClass::CS => before == after && matches!(before, BidiClass::EN | BidiClass::AN),
            _ => false,
        };
        if joined {
            t[i] = before as u8;
        }
    }
    // W5: terminators next to a European number are part of it.
    let mut i = 0;
    while i < count_kept {
        if get(t, i) != BidiClass::ET {
            i += 1;
            continue;
        }
        let start = i;
        while i < count_kept && get(t, i) == BidiClass::ET {
            i += 1;
        }
        let touches =
            (start > 0 && get(t, start - 1) == BidiClass::EN) || (i < count_kept && get(t, i) == BidiClass::EN);
        if touches {
            t[start..i].fill(BidiClass::EN as u8);
        }
    }
    // W6: the other separators and terminators are neutral.
    for class in t.iter_mut() {
        if matches!(BidiClass::from_u8(*class), BidiClass::ES | BidiClass::ET | BidiClass::CS) {
            *class = BidiClass::ON as u8;
        }
    }
    // W7: a European number after left-to-right text is left to right.
    let mut last = if strong == BidiClass::L { BidiClass::L } else { BidiClass::R };
    for i in 0..count_kept {
        match get(t, i) {
            BidiClass::L => last = BidiClass::L,
            BidiClass::R => last = BidiClass::R,
            BidiClass::EN if last == BidiClass::L => t[i] = BidiClass::L as u8,
            _ => {}
        }
    }
    Some((count, offset, last_strong))
}

/// What a piece of a paragraph gives the pieces around it, the last strong class before it
/// being `strong`; `scratch` takes a byte per code point (`text.len()` bytes are always
/// enough). `None` when `scratch` is too short.
pub fn summarize(text: &[u8], strong: BidiClass, scratch: &mut [u8]) -> Option<Summary> {
    let (count, offset, last_strong) = weak_classes(text, strong, false, scratch)?;
    let t = &scratch[offset..count];
    let direction = |class: &u8| BidiClass::from_u8(*class).direction();
    Some(Summary { first: t.iter().find_map(direction), last: t.iter().rev().find_map(direction), strong: last_strong })
}

/// Resolves the levels of the code points of `text`, a piece of a paragraph of `level` (zero
/// or one) with `context` around it, into `levels`, a byte per code point (`text.len()` bytes are
/// always enough); returns the number of code points, `None` when `levels` is too short.
/// Segment and paragraph separators take the paragraph's level (L1); white space at the end of
/// a line is the caller's ([`resolve_line`] gives it the paragraph's level too).
pub fn resolve(text: &[u8], level: u8, context: &Context, levels: &mut [u8]) -> Option<usize> {
    let level = level.min(1);
    let (total, offset, _) = weak_classes(text, context.strong, context.start, levels)?;
    let t = &mut levels[offset..total];
    let count = t.len();
    let embedding = Dir::of_level(level);
    // N1 and N2: a run of neutrals between text of one direction takes it, otherwise the
    // paragraph's.
    let mut i = 0;
    while i < count {
        if !BidiClass::from_u8(t[i]).is_neutral() {
            i += 1;
            continue;
        }
        let start = i;
        while i < count && BidiClass::from_u8(t[i]).is_neutral() {
            i += 1;
        }
        let before = if start == 0 { Some(context.before) } else { BidiClass::from_u8(t[start - 1]).direction() };
        let after = if i == count { Some(context.after) } else { BidiClass::from_u8(t[i]).direction() };
        let dir = if before == after { before.unwrap_or(embedding) } else { embedding };
        for class in &mut t[start..i] {
            // The separators keep their class for L1.
            if !matches!(BidiClass::from_u8(*class), BidiClass::S | BidiClass::B) {
                *class = dir.strong() as u8;
            }
        }
    }
    // I1 and I2, and L1 for the separators.
    for class in t.iter_mut() {
        let raise = match (BidiClass::from_u8(*class), level % 2 == 1) {
            (BidiClass::S | BidiClass::B, _) => 0,
            (BidiClass::R, false) => 1,
            (BidiClass::AN | BidiClass::EN, false) => 2,
            (BidiClass::L | BidiClass::AN | BidiClass::EN, true) => 1,
            _ => 0,
        };
        *class = level + raise;
    }
    // The boundary neutrals back in their places, at the level of the code point before them
    // (the paragraph's at the start); the levels kept never move left of where they are read.
    let (mut kept, mut previous) = (offset, level);
    // L1: white space (and boundary neutrals) before a segment or paragraph separator takes the
    // paragraph's level, as the separator does.
    let mut spaces = None;
    for (i, cp) in Codepoints::new(text).enumerate() {
        let class = class(cp);
        if class == BidiClass::BN {
            levels[i] = previous;
        } else {
            levels[i] = levels[kept];
            kept += 1;
            previous = levels[i];
        }
        match class {
            BidiClass::WS | BidiClass::BN => {
                spaces.get_or_insert(i);
            }
            BidiClass::S | BidiClass::B => {
                if let Some(first) = spaces.take() {
                    levels[first..i].fill(level);
                }
            }
            _ => spaces = None,
        }
    }
    Some(total)
}

/// Resolves a whole line that is a paragraph of its own, of `level` or, with `None`, of the
/// level of its first strong character (left to right without one); white space at its end
/// takes the paragraph's level (L1). Returns the paragraph's level and the number of code
/// points, `None` when `levels` is too short.
pub fn resolve_line(text: &[u8], level: Option<u8>, levels: &mut [u8]) -> Option<(u8, usize)> {
    let level = level.unwrap_or_else(|| paragraph_level(text).unwrap_or(0)).min(1);
    let count = resolve(text, level, &Context::paragraph(level), levels)?;
    let trailing = Codepoints::new(text).collect::<TrailingSpaces>().0;
    for at in &mut levels[count - trailing.min(count)..count] {
        *at = level;
    }
    Some((level, count))
}

/// Counts the white space at the end of a sequence of code points.
struct TrailingSpaces(usize);

impl FromIterator<u32> for TrailingSpaces {
    fn from_iter<I: IntoIterator<Item = u32>>(iter: I) -> Self {
        let mut trailing = 0;
        for cp in iter {
            trailing = if matches!(class(cp), BidiClass::WS) { trailing + 1 } else { 0 };
        }
        Self(trailing)
    }
}

/// Reorders a line into visual order (rule L2): from the highest level down to the lowest odd
/// one, every run of items at that level or higher is reversed. `levels` and `items` (any
/// units: code points, words, the pieces of words) are reordered together; the first item is
/// then the leftmost.
pub fn reorder<T>(levels: &mut [u8], items: &mut [T]) {
    let len = levels.len().min(items.len());
    let (levels, items) = (&mut levels[..len], &mut items[..len]);
    let Some(&highest) = levels.iter().max() else { return };
    let lowest_odd = levels.iter().min().map_or(1, |lowest| lowest | 1);
    let mut level = highest;
    while level >= lowest_odd {
        let mut i = 0;
        while i < len {
            if levels[i] < level {
                i += 1;
                continue;
            }
            let start = i;
            while i < len && levels[i] >= level {
                i += 1;
            }
            levels[start..i].reverse();
            items[start..i].reverse();
        }
        level -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line in visual order, `L`, `R`, digits and punctuation as they are.
    fn visual(text: &str, level: Option<u8>) -> String {
        let mut levels = vec![0; text.len()];
        let (_, count) = resolve_line(text.as_bytes(), level, &mut levels).unwrap();
        let mut chars: Vec<char> = text.chars().collect();
        assert_eq!(chars.len(), count);
        let mut levels = levels[..count].to_vec();
        let odd: Vec<bool> = levels.iter().map(|level| level % 2 == 1).collect();
        // Mirror before reordering, by the level of each character.
        for (ch, odd) in chars.iter_mut().zip(&odd) {
            if *odd {
                *ch = char::from_u32(mirror(u32::from(*ch))).unwrap();
            }
        }
        reorder(&mut levels, &mut chars);
        chars.into_iter().collect()
    }

    #[test]
    fn classifies() {
        assert_eq!(class(u32::from('a')), BidiClass::L);
        assert_eq!(class(u32::from('я')), BidiClass::L);
        assert_eq!(class(u32::from('日')), BidiClass::L);
        assert_eq!(class(0x05D0), BidiClass::R);
        assert_eq!(class(0x0628), BidiClass::AL);
        assert_eq!(class(0xFEFB), BidiClass::AL);
        assert_eq!(class(u32::from('5')), BidiClass::EN);
        assert_eq!(class(0x0665), BidiClass::AN);
        assert_eq!(class(0x06F5), BidiClass::EN);
        assert_eq!(class(u32::from(',')), BidiClass::CS);
        assert_eq!(class(u32::from('-')), BidiClass::ES);
        assert_eq!(class(u32::from('%')), BidiClass::ET);
        assert_eq!(class(u32::from(' ')), BidiClass::WS);
        assert_eq!(class(u32::from('(')), BidiClass::ON);
        assert_eq!(class(0x0301), BidiClass::NSM);
        assert_eq!(class(0x05B8), BidiClass::NSM);
        assert_eq!(class(0x202B), BidiClass::BN, "embeddings are ignored");
        assert_eq!(class(0x10FFFF), BidiClass::L);
        for window in RANGES.windows(2) {
            assert!(window[0].0 <= window[0].1 && window[0].1 < window[1].0, "{:X?}", window);
        }
    }

    #[test]
    fn finds_the_paragraph_level() {
        assert_eq!(paragraph_level("123 שלום abc".as_bytes()), Some(1));
        assert_eq!(paragraph_level("(abc) שלום".as_bytes()), Some(0));
        assert_eq!(paragraph_level("مرحبا".as_bytes()), Some(1));
        assert_eq!(paragraph_level(b"12 ,."), None);
    }

    #[test]
    fn reorders_mixed_lines() {
        // Letters stand for themselves: Hebrew is reversed, Latin and numbers are not.
        assert_eq!(visual("abc", None), "abc");
        assert_eq!(visual("אבג", None), "גבא");
        assert_eq!(visual("אבג def", None), "def גבא");
        assert_eq!(visual("abc אבג def", None), "abc גבא def");
        assert_eq!(visual("אבג 123 דהו", None), "והד 123 גבא");
        assert_eq!(visual("אבג 1 2 דהו", None), "והד 2 1 גבא", "numbers apart are right to left");
        assert_eq!(visual("אבג 1.5 דהו", None), "והד 1.5 גבא");
        assert_eq!(visual("אבג hello, world דהו", None), "והד hello, world גבא");
        assert_eq!(visual("אבג world.", None), ".world גבא", "the period ends the right-to-left line");
        assert_eq!(visual("He said אבג, דהו and left", None), "He said והד ,גבא and left");
        // Brackets mirror in right-to-left runs.
        assert_eq!(visual("אבג (דהו)", None), "(והד) גבא");
        assert_eq!(visual("(see page 5), אבג", Some(1)), "גבא ,(see page 5)", "a number after Latin is Latin (W7)");
        // Arabic letters make European numbers after them Arabic ones (W2): still left to right.
        assert_eq!(visual("ب 12", None), "12 ب");
        assert_eq!(visual("abc", Some(1)), "abc");
        assert_eq!(visual("abc def", Some(1)), "abc def");
        // A terminator joins its number (W5), a separator between numbers too (W4).
        assert_eq!(visual("אבג 10% דהו", None), "והד 10% גבא");
        assert_eq!(visual("אבג 1-2", None), "1-2 גבא");
    }

    /// Resolving word by word with the contexts of the words around gives the levels of the
    /// whole paragraph.
    #[test]
    fn pieces_resolve_as_the_paragraph() {
        let cases = [
            ("אבג hello, world דהו 12 abc.", 1),
            ("He said אבג, דהו and left 3 4", 0),
            ("مرحبا 12 بالعالم (Lorem Ipsum) ١٢ x", 1),
            ("a 1 ב , . c", 0),
            ("( ) - + 5% $3 אב", 0),
        ];
        for (text, level) in cases {
            let mut whole = vec![0; text.len()];
            let count = resolve(text.as_bytes(), level, &Context::paragraph(level), &mut whole).unwrap();
            let words: Vec<&str> = text.split(' ').collect();
            let mut scratch = vec![0; text.len()];
            let summaries: Vec<Summary> = {
                let mut strong = Context::paragraph(level).strong;
                words
                    .iter()
                    .map(|word| {
                        let summary = summarize(word.as_bytes(), strong, &mut scratch).unwrap();
                        strong = summary.strong.unwrap_or(strong);
                        summary
                    })
                    .collect()
            };
            let paragraph = Context::paragraph(level);
            let mut contexts = vec![paragraph; words.len()];
            let (mut strong, mut before) = (paragraph.strong, paragraph.before);
            for (index, summary) in summaries.iter().enumerate() {
                contexts[index].strong = strong;
                contexts[index].before = before;
                (strong, before) = summary.after(&contexts[index]);
            }
            let mut after = paragraph.after;
            for (index, summary) in summaries.iter().enumerate().rev() {
                contexts[index].after = after;
                after = summary.first.unwrap_or(after);
            }
            let mut pieces = Vec::new();
            for (index, word) in words.iter().enumerate() {
                let mut levels = vec![0; word.len()];
                let n = resolve(word.as_bytes(), level, &contexts[index], &mut levels).unwrap();
                pieces.extend_from_slice(&levels[..n]);
                if index + 1 < words.len() {
                    // The space between: N1 between the words.
                    let (left, right) = (contexts[index + 1].before, contexts[index].after);
                    let dir = if left == right { left } else { Dir::of_level(level) };
                    let raise = match (dir, level) {
                        (Dir::Rtl, 0) => 1,
                        (Dir::Ltr, 1) => 1,
                        _ => 0,
                    };
                    pieces.push(level + raise);
                }
            }
            assert_eq!(pieces[..], whole[..count], "{text}");
        }
    }

    #[test]
    fn needs_room_for_every_code_point() {
        let mut levels = [0; 2];
        assert_eq!(resolve(b"abc", 0, &Context::paragraph(0), &mut levels), None);
        assert_eq!(resolve("אב".as_bytes(), 0, &Context::paragraph(0), &mut levels), Some(2));
        assert_eq!(levels, [1, 1]);
        assert_eq!(resolve(b"", 1, &Context::paragraph(1), &mut []), Some(0));
    }

    /// X9: a boundary neutral is not there for the weak rules, and takes the level of the code
    /// point before it.
    #[test]
    fn boundary_neutrals_are_removed() {
        let mut levels = [0; 16];
        // The comma joins the numbers across the zero-width space (W4): all left to right.
        assert_eq!(resolve("1,\u{200B}2".as_bytes(), 1, &Context::paragraph(1), &mut levels), Some(4));
        assert_eq!(levels[..4], [2, 2, 2, 2]);
        let mut levels = [0; 16];
        assert_eq!(resolve("\u{200D}א".as_bytes(), 0, &Context::paragraph(0), &mut levels), Some(2));
        assert_eq!(levels[..2], [0, 1], "a joiner at the start has the paragraph's level");
    }

    /// W1: a mark at the start of the paragraph takes its direction (sos); at the start of a
    /// word after a space, a neutral's.
    #[test]
    fn a_mark_at_the_start_takes_the_paragraph_direction() {
        let mut classes = [0; 8];
        let (count, offset, _) = weak_classes("\u{05B8}a".as_bytes(), BidiClass::R, true, &mut classes).unwrap();
        assert_eq!(classes[offset..count], [BidiClass::R as u8, BidiClass::L as u8]);
        let (count, offset, _) = weak_classes("\u{05B8}a".as_bytes(), BidiClass::R, false, &mut classes).unwrap();
        assert_eq!(classes[offset..count], [BidiClass::ON as u8, BidiClass::L as u8]);
    }

    /// L1: white space before a tab takes the paragraph's level.
    #[test]
    fn white_space_before_a_tab_takes_the_paragraph_level() {
        let text = "אב ab \tcd";
        let mut levels = [0; 32];
        let (level, count) = resolve_line(text.as_bytes(), None, &mut levels).unwrap();
        assert_eq!(level, 1);
        assert_eq!(levels[..count], [1, 1, 1, 2, 2, 1, 1, 2, 2]);
    }

    #[test]
    fn mirrors_brackets() {
        for (open, close) in [('(', ')'), ('[', ']'), ('{', '}'), ('«', '»'), ('「', '」'), ('（', '）')] {
            assert_eq!(mirror(u32::from(open)), u32::from(close));
            assert_eq!(mirror(u32::from(close)), u32::from(open));
        }
        assert_eq!(mirror(u32::from('a')), u32::from('a'));
    }

    #[test]
    fn reorders_items_with_their_levels() {
        let mut levels = [0, 1, 1, 0, 2, 2, 1];
        let mut items = ['a', 'b', 'c', 'd', 'e', 'f', 'g'];
        reorder(&mut levels, &mut items);
        assert_eq!(items, ['a', 'c', 'b', 'd', 'g', 'e', 'f']);
    }
}
