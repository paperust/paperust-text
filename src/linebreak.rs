//! Minimal line breaking (UAX #14) inside words that have no spaces: Chinese, Japanese and
//! Korean text, where a line may end between most characters, with the rules of kinsoku.
//!
//! Spaces separate words before this module is asked, and a word of other scripts stays whole
//! (hyphenation splits it), so [`break_between`] only finds the opportunities next to an
//! ideographic character (class ID: ideographs, kana, Hangul syllables, fullwidth forms), less
//! those the rules forbid: no line starts with closing punctuation, a closing bracket, an
//! exclamation or question mark, an infix separator, a small kana, a prolonged sound mark or an
//! iteration mark (LB13, LB21: classes CL, CP, EX, IS, SY, NS, BA, HY, IN); no line ends with
//! opening punctuation (LB14: OP); nothing breaks around quotation marks (LB19: QU), glue
//! (LB11, LB12: GL, WJ), a zero-width joiner (LB8a: ZWJ) or before a combining mark or a
//! variation selector (LB9: CM); a number keeps its digits, prefix and postfix together, and a
//! prefix the ideograph after it, a postfix the one before it (LB23a, LB25: NU, PR, PO). The classes come from a compact
//! table of `LineBreak.txt`, with small kana as nonstarters (the strict line breaking of CSS).

/// The line-breaking class of a code point (UAX #14, table 1), as far as [`break_between`]
/// looks at it; every other code point is [`BreakClass::AL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BreakClass {
    /// Ordinary alphabetic and symbol characters.
    AL,
    /// Ideographic: a line may break before and after it.
    ID,
    /// Opening punctuation: never at the end of a line.
    OP,
    /// Closing punctuation: never at the start of a line.
    CL,
    /// Closing parenthesis.
    CP,
    /// Exclamation and interrogation.
    EX,
    /// Infix separator (`,`, `.`, `:`, `;`).
    IS,
    /// Symbol allowing a break after (`/`).
    SY,
    /// Nonstarter: small kana, prolonged sound and iteration marks.
    NS,
    /// Break after (hyphens of kinds, the soft hyphen).
    BA,
    /// Hyphen-minus.
    HY,
    /// Inseparable (leaders, the ellipsis).
    IN,
    /// Quotation mark.
    QU,
    /// Non-breaking glue (no-break spaces).
    GL,
    /// Word joiner.
    WJ,
    /// Zero-width space: a break after it.
    ZW,
    /// Combining mark.
    CM,
    /// Numeric.
    NU,
    /// Prefix numeric (currency signs before a number).
    PR,
    /// Postfix numeric (`%`, cents).
    PO,
    /// Zero-width joiner: nothing breaks around it.
    ZWJ,
}

/// The code points of classes other than AL, as `(first, last, class)`, sorted and disjoint.
#[rustfmt::skip]
const RANGES: &[(u32, u32, BreakClass)] = {
    use BreakClass::*;
    &[
        (0x0021, 0x0021, EX), (0x0022, 0x0022, QU), (0x0024, 0x0024, PR), (0x0025, 0x0025, PO), (0x0027, 0x0027, QU), (0x0028, 0x0028, OP),
        (0x0029, 0x0029, CP), (0x002C, 0x002C, IS), (0x002D, 0x002D, HY), (0x002E, 0x002E, IS),
        (0x002F, 0x002F, SY), (0x0030, 0x0039, NU), (0x003A, 0x003B, IS), (0x003F, 0x003F, EX),
        (0x005B, 0x005B, OP), (0x005D, 0x005D, CP), (0x007B, 0x007B, OP), (0x007D, 0x007D, CL),
        (0x00A0, 0x00A0, GL), (0x00A1, 0x00A1, OP), (0x00AB, 0x00AB, QU), (0x00AD, 0x00AD, BA),
        (0x00BB, 0x00BB, QU), (0x00BF, 0x00BF, OP), (0x0300, 0x036F, CM),
        (0x2007, 0x2007, GL), (0x200B, 0x200B, ZW), (0x200D, 0x200D, ZWJ), (0x2010, 0x2010, BA), (0x2011, 0x2011, GL),
        (0x2012, 0x2013, BA), (0x2018, 0x2019, QU), (0x201B, 0x201D, QU), (0x201F, 0x201F, QU),
        (0x2024, 0x2026, IN), (0x2027, 0x2027, BA), (0x202F, 0x202F, GL), (0x2039, 0x203A, QU),
        (0x203C, 0x203D, NS), (0x2047, 0x2049, NS), (0x2060, 0x2060, WJ), (0x20D0, 0x20FF, CM),
        (0x2E80, 0x2FFF, ID), (0x3001, 0x3002, CL), (0x3003, 0x3004, ID), (0x3005, 0x3005, NS),
        (0x3006, 0x3007, ID), (0x3008, 0x3008, OP), (0x3009, 0x3009, CL), (0x300A, 0x300A, OP),
        (0x300B, 0x300B, CL), (0x300C, 0x300C, OP), (0x300D, 0x300D, CL), (0x300E, 0x300E, OP),
        (0x300F, 0x300F, CL), (0x3010, 0x3010, OP), (0x3011, 0x3011, CL), (0x3012, 0x3013, ID),
        (0x3014, 0x3014, OP), (0x3015, 0x3015, CL), (0x3016, 0x3016, OP), (0x3017, 0x3017, CL),
        (0x3018, 0x3018, OP), (0x3019, 0x3019, CL), (0x301A, 0x301A, OP), (0x301B, 0x301B, CL),
        (0x301C, 0x301C, NS), (0x301D, 0x301D, OP), (0x301E, 0x301F, CL), (0x3020, 0x3029, ID),
        (0x302A, 0x302F, CM), (0x3030, 0x303A, ID), (0x303B, 0x303B, NS), (0x303C, 0x303F, ID),
        (0x3040, 0x3040, ID), (0x3041, 0x3041, NS), (0x3042, 0x3042, ID), (0x3043, 0x3043, NS),
        (0x3044, 0x3044, ID), (0x3045, 0x3045, NS), (0x3046, 0x3046, ID), (0x3047, 0x3047, NS),
        (0x3048, 0x3048, ID), (0x3049, 0x3049, NS), (0x304A, 0x3062, ID), (0x3063, 0x3063, NS),
        (0x3064, 0x3082, ID), (0x3083, 0x3083, NS), (0x3084, 0x3084, ID), (0x3085, 0x3085, NS),
        (0x3086, 0x3086, ID), (0x3087, 0x3087, NS), (0x3088, 0x308D, ID), (0x308E, 0x308E, NS),
        (0x308F, 0x3094, ID), (0x3095, 0x3096, NS), (0x3097, 0x3098, ID), (0x3099, 0x309A, CM),
        (0x309B, 0x309E, NS), (0x309F, 0x309F, ID), (0x30A0, 0x30A0, NS), (0x30A1, 0x30A1, NS),
        (0x30A2, 0x30A2, ID), (0x30A3, 0x30A3, NS), (0x30A4, 0x30A4, ID), (0x30A5, 0x30A5, NS),
        (0x30A6, 0x30A6, ID), (0x30A7, 0x30A7, NS), (0x30A8, 0x30A8, ID), (0x30A9, 0x30A9, NS),
        (0x30AA, 0x30C2, ID), (0x30C3, 0x30C3, NS), (0x30C4, 0x30E2, ID), (0x30E3, 0x30E3, NS),
        (0x30E4, 0x30E4, ID), (0x30E5, 0x30E5, NS), (0x30E6, 0x30E6, ID), (0x30E7, 0x30E7, NS),
        (0x30E8, 0x30ED, ID), (0x30EE, 0x30EE, NS), (0x30EF, 0x30F4, ID), (0x30F5, 0x30F6, NS),
        (0x30F7, 0x30FA, ID), (0x30FB, 0x30FE, NS), (0x30FF, 0x31EF, ID), (0x31F0, 0x31FF, NS),
        (0x3200, 0x4DBF, ID), (0x4DC0, 0x4DFF, AL), (0x4E00, 0x9FFF, ID), (0xA000, 0xA4CF, ID),
        (0xAC00, 0xD7AF, ID), (0xF900, 0xFAFF, ID), (0xFE00, 0xFE0F, CM), (0xFE30, 0xFE4F, ID), (0xFE50, 0xFE50, CL),
        (0xFE52, 0xFE52, CL), (0xFE54, 0xFE55, NS), (0xFE56, 0xFE57, EX), (0xFEFF, 0xFEFF, WJ),
        (0xFF01, 0xFF01, EX), (0xFF02, 0xFF03, ID), (0xFF04, 0xFF04, PR), (0xFF05, 0xFF05, PO),
        (0xFF06, 0xFF07, ID), (0xFF08, 0xFF08, OP), (0xFF09, 0xFF09, CP),
        (0xFF0A, 0xFF0B, ID), (0xFF0C, 0xFF0C, CL), (0xFF0D, 0xFF0D, ID), (0xFF0E, 0xFF0E, CL),
        (0xFF0F, 0xFF0F, ID), (0xFF10, 0xFF19, NU), (0xFF1A, 0xFF1B, NS), (0xFF1C, 0xFF1E, ID), (0xFF1F, 0xFF1F, EX),
        (0xFF20, 0xFF3A, ID), (0xFF3B, 0xFF3B, OP), (0xFF3C, 0xFF3C, ID), (0xFF3D, 0xFF3D, CP),
        (0xFF3E, 0xFF5A, ID), (0xFF5B, 0xFF5B, OP), (0xFF5C, 0xFF5C, ID), (0xFF5D, 0xFF5D, CL),
        (0xFF5E, 0xFF5E, ID), (0xFF5F, 0xFF5F, OP), (0xFF60, 0xFF61, CL), (0xFF62, 0xFF62, OP),
        (0xFF63, 0xFF64, CL), (0xFF65, 0xFF65, NS), (0xFF66, 0xFF66, ID), (0xFF67, 0xFF70, NS),
        (0xFF71, 0xFF9D, ID), (0xFF9E, 0xFF9F, NS), (0xFFE0, 0xFFE0, PO), (0xFFE1, 0xFFE1, PR),
        (0xFFE2, 0xFFE4, ID), (0xFFE5, 0xFFE6, PR), (0xFFE7, 0xFFEF, ID), (0x1F000, 0x1FAFF, ID), (0x20000, 0x3FFFD, ID),
        (0xE0100, 0xE01EF, CM),
    ]
};

/// The line-breaking class of a code point.
pub fn class(cp: u32) -> BreakClass {
    if matches!(cp, 0x41..=0x5A | 0x61..=0x7A) {
        return BreakClass::AL;
    }
    let index = RANGES.partition_point(|&(_, last, _)| last < cp);
    match RANGES.get(index) {
        Some(&(first, _, class)) if first <= cp => class,
        _ if crate::is_combining_mark(cp) => BreakClass::CM,
        _ => BreakClass::AL,
    }
}

/// Whether a line may break between two adjacent code points of a word: next to an
/// ideographic character, unless kinsoku forbids it (the module's rules).
pub fn break_between(before: u32, after: u32) -> bool {
    use BreakClass::*;
    let (b, a) = (class(before), class(after));
    // LB8a, LB9: nothing breaks before a mark or a joiner, nor after a joiner.
    if matches!(a, CM | ZWJ) || b == ZWJ {
        return false;
    }
    // LB23a, LB25: a number stays with its digits, its prefix and its postfix, and a prefix
    // with the ideograph after it, a postfix with the one before it.
    let numeric = |class| matches!(class, NU | PR | PO);
    if (numeric(b) && numeric(a)) || (b == PR && a == ID) || (b == ID && a == PO) {
        return false;
    }
    if b == ZW {
        return true;
    }
    if matches!(b, GL | WJ | OP | QU) || matches!(a, GL | WJ | QU | CL | CP | EX | IS | SY | NS | BA | HY | IN) {
        return false;
    }
    b == ID || a == ID
}

/// Whether a code point is ideographic (class ID), so that a word with it may break inside.
pub fn is_ideographic(cp: u32) -> bool {
    class(cp) == BreakClass::ID
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces a word breaks into.
    fn pieces(word: &str) -> Vec<String> {
        let mut pieces = vec![String::new()];
        let mut previous = None;
        for ch in word.chars() {
            if let Some(before) = previous
                && break_between(before, u32::from(ch))
            {
                pieces.push(String::new());
            }
            pieces.last_mut().unwrap().push(ch);
            previous = Some(u32::from(ch));
        }
        pieces
    }

    #[test]
    fn breaks_between_ideographs() {
        assert_eq!(pieces("日本語"), ["日", "本", "語"]);
        assert_eq!(pieces("한국어"), ["한", "국", "어"]);
        assert_eq!(pieces("word"), ["word"]);
        assert_eq!(pieces("日本word語"), ["日", "本", "word", "語"]);
    }

    #[test]
    fn keeps_closing_punctuation_off_the_line_start() {
        assert_eq!(pieces("文章です。これ"), ["文", "章", "で", "す。", "こ", "れ"]);
        assert_eq!(pieces("語、語"), ["語、", "語"]);
        assert_eq!(pieces("語」語"), ["語」", "語"]);
        assert_eq!(pieces("語）語"), ["語）", "語"]);
        assert_eq!(pieces("何？何！"), ["何？", "何！"]);
        // Small kana, the prolonged sound mark and the iteration mark start no line.
        assert_eq!(pieces("ちょっと"), ["ちょっ", "と"]);
        assert_eq!(pieces("コーヒー"), ["コー", "ヒー"]);
        assert_eq!(pieces("人々"), ["人々"]);
        assert_eq!(pieces("語…語"), ["語…", "語"]);
    }

    #[test]
    fn keeps_opening_punctuation_off_the_line_end() {
        assert_eq!(pieces("語「語」語"), ["語", "「語」", "語"]);
        assert_eq!(pieces("語（語"), ["語", "（語"]);
        assert_eq!(pieces("語『語』"), ["語", "『語』"]);
        assert_eq!(pieces("語“語”"), ["語“語”"], "quotation marks are glued both ways");
    }

    #[test]
    fn glue_and_marks_hold() {
        assert_eq!(pieces("語\u{a0}語"), ["語\u{a0}語"]);
        assert_eq!(pieces("語\u{2060}語"), ["語\u{2060}語"]);
        assert_eq!(pieces("語\u{301}語"), ["語\u{301}", "語"]);
        assert_eq!(pieces("a\u{200b}b"), ["a\u{200b}", "b"]);
    }

    #[test]
    fn numbers_hold_together() {
        assert_eq!(pieces("日１２月"), ["日", "１２", "月"]);
        assert_eq!(pieces("率５０％増"), ["率", "５０％", "増"]);
        assert_eq!(pieces("価＄５円"), ["価", "＄５", "円"]);
        assert_eq!(pieces("￥語"), ["￥語"], "a prefix stays with the ideograph after it");
        assert_eq!(pieces("語％"), ["語％"], "a postfix stays with the ideograph before it");
    }

    #[test]
    fn joiners_selectors_and_halfwidth_kana() {
        assert_eq!(pieces("語\u{200d}語"), ["語\u{200d}語"]);
        assert_eq!(pieces("葛\u{e0100}語"), ["葛\u{e0100}", "語"], "an ideographic variation selector is a mark");
        assert_eq!(pieces("葛\u{fe00}語"), ["葛\u{fe00}", "語"]);
        assert_eq!(pieces("ｱｲｳ"), ["ｱ", "ｲ", "ｳ"]);
        assert_eq!(pieces("ｶｯﾀ"), ["ｶｯ", "ﾀ"], "a halfwidth small kana starts no line");
        assert_eq!(pieces("ﾀﾞﾀ"), ["ﾀﾞ", "ﾀ"]);
    }

    #[test]
    fn classifies() {
        assert_eq!(class(u32::from('。')), BreakClass::CL);
        assert_eq!(class(u32::from('「')), BreakClass::OP);
        assert_eq!(class(u32::from('ゃ')), BreakClass::NS);
        assert_eq!(class(u32::from('ー')), BreakClass::NS);
        assert_eq!(class(u32::from('漢')), BreakClass::ID);
        assert_eq!(class(u32::from('a')), BreakClass::AL);
        assert!(is_ideographic(u32::from('あ')) && !is_ideographic(u32::from('。')));
        for window in RANGES.windows(2) {
            assert!(window[0].0 <= window[0].1 && window[0].1 < window[1].0, "{:X?}", window);
        }
    }
}
