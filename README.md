# paperust-text

UTF-8 decoding of untrusted text, NFC composition, Thai and Arabic shaping, bidi and line breaking, search without case or diacritics, and language detection for hyphenation.

The lowest text layer of [Paperust](https://github.com/paperust/paperust), an independent firmware
for Xteink e-paper readers. Book text is not guaranteed to be valid UTF-8, so every Paperust crate
that reads it decodes it here: [paperust-fonts](https://github.com/paperust/paperust-fonts)
measures text with it, [paperust-hyphen](https://github.com/paperust/paperust-hyphen) splits words
into code points, [paperust-layout](https://github.com/paperust/paperust-layout) and
[paperust-formats](https://github.com/paperust/paperust-formats) decode and compose the words of
books and guess the language of plain text, [paperust-gfx](https://github.com/paperust/paperust/tree/main/crates/paperust-gfx)
shapes the Arabic and Thai text it draws, and [paperust-net](https://github.com/paperust/paperust-net)
composes the names of received files.

## Features

- `Codepoints`: a lenient UTF-8 iterator over bytes. A broken sequence (bad continuation byte,
  overlong form, surrogate, value above U+10FFFF) yields `REPLACEMENT` (U+FFFD) and consumes one
  byte. A NUL byte is decoded as U+0000 and decoding goes on, here and in every function of the
  crate: no text ends at a NUL as a C string would. `rest()` gives the bytes not consumed yet.
- `normalize_nfc`: composes base letters with the combining marks that follow them, in place, for
  Latin, Greek and Cyrillic, from a table of 782 pairs (`src/nfc_table.rs`, generated once
  from PapyriX). Malformed bytes become `?`; ASCII text is returned untouched.
- `arabic`: joining types, contextual forms (isolated, final, initial, medial), Lam-Alef
  ligatures, `join_in_place`, which gives a logical-order text its forms and ligatures in place
  for a caller that reorders it itself (`join_in_place_with` with the glyphs of a font: a letter
  whose forms the font lacks stays itself and joins nothing; it also joins the letters of
  Persian and Urdu, and the Quranic marks are transparent), and `shape_text`, which returns the code points of a
  logical-order text in visual order: left-to-right runs kept in order inside a right-to-left
  line, brackets mirrored in right-to-left runs (the shaping of layout version 3).
- `thai`: character classes (`CharType`), grapheme clusters with mark offsets
  (`build_clusters`, `build_next_cluster`, `PositionedGlyph` with `x_offset`, `y_offset` and
  `zero_advance`; `next_glyphs` gives a cluster without an allocation, at most
  `MAX_CLUSTER_GLYPHS`), cluster boundaries for line breaking (`next_cluster_boundary`) and
  `segment_words`, which splits a text into clusters and single whitespace characters.
- `bidi`: a minimal Unicode bidirectional algorithm (UAX #9): the bidi class of every code point
  from a compact table (`class`, `is_rtl`), the paragraph level from the first strong character
  (`paragraph_level`), the weak, neutral and implicit rules and the separators of L1 (`resolve`,
  `resolve_line`), the reordering of a line (`reorder`, rule L2, over any units: code points,
  words, pieces of words) and mirrored brackets (`mirror`). A paragraph can be resolved a word at
  a time: `summarize` gives what a word shows the words around it and `Context` what it sees of
  them, which gives the levels of the whole paragraph. Boundary neutrals are removed for the
  rules (X9) and take the level before them; white space before a tab takes the paragraph's
  level. Left out: explicit embeddings, overrides and isolates (removed like boundary
  neutrals) and the bracket pairs of N0.
- `linebreak`: minimal line breaking (UAX #14) inside words without spaces: `break_between`
  finds the opportunities next to an ideographic character (Chinese, Japanese, Korean) less those
  of kinsoku: no line starts with closing punctuation, a closing bracket, `!` or `?`, an infix
  separator, a small kana, a prolonged sound or iteration mark, an ellipsis or a hyphen; no line
  ends with opening punctuation; nothing breaks around quotation marks, glue, a zero-width
  joiner or before a combining mark or variation selector; a number keeps its digits, prefix
  and postfix together (fullwidth `１２`, `５０％`, `＄５`) (`class`, `is_ideographic`).
- `search`: finding a text as a reader means it. `fold` gives what a code point is to a search:
  ignored (soft hyphen, zero-width characters, combining marks, controls), white space (NBSP and
  the other spaces among it), or one to three code points in lower case without diacritics
  (Latin-1, Latin Extended-A and the Romanian comma letters to their base letters, `æ`, `œ`,
  `ß`, `ĳ` and the `ﬁ` ligatures spelled out, Greek without its accents, Cyrillic with `ё` as
  `е`; curly apostrophes and Unicode hyphens as ASCII); other scripts compare as they are.
  `Query::new` folds a text to search for once (white space runs as one space, at most
  `MAX_QUERY_UNITS` units); `Matcher` takes the code points of a text one at a time with a
  position of the caller's and reports each match by the positions of its first and last code
  point, so a caller can feed it a stream (the words of a book across runs, lines and pages)
  and give word gaps it has no code point for as `space`. `push_optional` takes a code point
  that may or may not be in the text (a hyphen at a line end). `find_all` gives the matches in
  a byte string. Matches are leftmost and do not overlap.
- `Scripts::detect`: whether a text has Arabic or Thai letters, to choose the shaping path.
- `detect_language`: a rough language guess for text without markup from its first
  `LANGUAGE_SAMPLE_BYTES` (4096) bytes: `ru` when Cyrillic letters outnumber Latin ones (`uk` when
  a Ukrainian-only letter occurs), `en` for Latin, `None` otherwise. It only selects hyphenation
  patterns.
- `is_combining_mark`: the combining ranges that are drawn over the previous glyph.

## Limits and security

- All input is `&[u8]`; no function assumes valid UTF-8. Broken bytes become U+FFFD (`Codepoints`,
  `arabic`, `thai`) or `?` (`normalize_nfc`), never a panic. There is no `unwrap` on input.
- `normalize_nfc` never makes the text longer than the input.
- `detect_language` reads at most `LANGUAGE_SAMPLE_BYTES` (4096) bytes.
- `bidi` and `linebreak` allocate nothing: `resolve` and `summarize` write a byte per code point
  into a buffer of the caller (`text.len()` bytes are always enough) and return `None` when it is
  too short; levels go up to 3; `reorder` works in place.
- `search::Matcher` is shift-and over a bit per unit of the query: a constant cost per code
  point whatever the text, a table for the query made once, and no allocation while it runs.
- `thai::segment_words` looks at most at `MAX_SEGMENT_TEXT_BYTES` (511) bytes and returns at most
  `MAX_SEGMENTS` (128) segments, the sizes of the static buffers of the PapyriX code it is
  compared with.
- `unsafe_code = "forbid"` for the whole workspace (`[workspace.lints]` in `Cargo.toml`). The crate
  builds on `std` and has no dependencies.

## Usage

```rust
use paperust_text::{Codepoints, REPLACEMENT, Scripts, arabic, detect_language, normalize_nfc, thai};

// Broken bytes cost one byte each and decode as U+FFFD.
let codepoints: Vec<u32> = Codepoints::new(b"a\xC3b").collect();
assert_eq!(codepoints, [0x61, REPLACEMENT, 0x62]);

// A base letter and a combining acute accent become one code point.
let mut word = "cafe\u{301}".as_bytes().to_vec();
normalize_nfc(&mut word);
assert_eq!(word, "café".as_bytes());

// The language of a plain text file selects its hyphenation patterns.
assert_eq!(detect_language(b"Lorem ipsum dolor sit amet"), Some("en"));

// Shaping: Arabic in visual order, Thai in clusters of positioned glyphs.
let text = "\u{0644}\u{0627} \u{0E01}\u{0E48}".as_bytes();
let scripts = Scripts::detect(text);
assert!(scripts.arabic && scripts.thai);
let visual: Vec<u32> = arabic::shape_text(text);
let clusters: Vec<thai::Cluster> = thai::build_clusters(text);

// Bidi: a Hebrew word and a number in a right-to-left line, in visual order.
use paperust_text::bidi;
let line = "\u{05E9}\u{05DC}\u{05D5}\u{05DD} 42";
let mut levels = vec![0; line.len()];
let (level, count) = bidi::resolve_line(line.as_bytes(), None, &mut levels).unwrap();
assert_eq!((level, &levels[..count]), (1, &[1, 1, 1, 1, 1, 2, 2][..]));
let mut chars: Vec<char> = line.chars().collect();
bidi::reorder(&mut levels[..count], &mut chars);
assert_eq!(chars.iter().collect::<String>(), "42 \u{05DD}\u{05D5}\u{05DC}\u{05E9}");

// Search without case or diacritics, across a run of white space.
use paperust_text::search::{Query, find_all};
let query = Query::new("Ёлка зимой".as_bytes()).unwrap();
let text = "Елка\u{A0} ЗИМОЙ".as_bytes();
assert_eq!(find_all(&query, text), [0..text.len()]);

// Kinsoku: no line starts with the full stop.
use paperust_text::linebreak::break_between;
assert!(break_between(u32::from('本'), u32::from('語')));
assert!(!break_between(u32::from('語'), u32::from('。')));
```

## Building and testing

All tools come from the Nix dev shell (`flake.nix`).

```sh
nix develop -c just check       # cargo fmt --check, clippy -D warnings, tests
nix develop -c just test        # tests only
nix develop -c just bless       # rewrite the snapshots in testdata/golden/text
```

The crate depends on no other Paperust repository, so it builds on its own without the sibling
checkouts. If the shared Cargo configuration is installed as `.cargo/config.toml` in the parent
directory, Cargo loads its patches, and every library repository must then be checked out next to
this one. See [Development setup](https://github.com/paperust/paperust#development-setup) and
[Library repositories](https://paperust-site.paperust.workers.dev/developers/building/#library-repositories).
The tests read only the data of this repository.

CI (`.github/workflows/check.yaml`) runs `nix develop -c just check` on every push to `main` and
every pull request, on this checkout alone, without the sibling repositories.

## Test data

| Input | Golden | Produced by | Compared in |
|---|---|---|---|
| `testdata/text/nfc_cases.bin` (335 lines) | `testdata/golden/text/nfc.txt` | `utf8NormalizeNfc` | `tests/nfc.rs` |
| `testdata/text/shaping_cases.bin` (65 lines) | `testdata/golden/text/arabic.txt` | `ArabicShaper` | `tests/shaping.rs` |
| `testdata/text/shaping_cases.bin` | `testdata/golden/text/thai.txt` | `ThaiClusterBuilder`, `ThaiWordBreak` | `tests/shaping.rs` |

The cases are short lines, one per case: letters, lorem ipsum words and edge cases in several
scripts, some with broken byte sequences. The goldens were first made by a C++ oracle on the code
of [PapyriX](https://github.com/bigbag/papyrix-reader) (its program is in the history of this
repository) and are now the project's own snapshots, with no generator in the tree (architecture
review, D2). A change that alters the output updates them on purpose: `just bless` writes the
current output over them.

`src/nfc_table.rs` was generated once from `lib/Utf8/src/Utf8NfcTable.h` of PapyriX (the generator
is in the history too) and is kept as code.

## Paperust dependencies

None: the crate depends on no other Paperust repository.

Used by [paperust-fonts](https://github.com/paperust/paperust-fonts),
[paperust-hyphen](https://github.com/paperust/paperust-hyphen),
[paperust-layout](https://github.com/paperust/paperust-layout),
[paperust-formats](https://github.com/paperust/paperust-formats),
[paperust-gfx](https://github.com/paperust/paperust/tree/main/crates/paperust-gfx) and
[paperust-net](https://github.com/paperust/paperust-net).

## Documentation

- [Architecture: repositories](https://paperust-site.paperust.workers.dev/developers/architecture/#repositories)
- [Features: reading](https://paperust-site.paperust.workers.dev/features/#reading)
- [Compared with other firmwares: book formats and layout](https://paperust-site.paperust.workers.dev/differences/#book-formats-and-layout)
- [Verification: snapshots](https://paperust-site.paperust.workers.dev/developers/verification/#snapshots)
- [Building: library repositories](https://paperust-site.paperust.workers.dev/developers/building/#library-repositories)

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option. It contains code derived from PapyriX
(https://github.com/bigbag/papyrix-reader, MIT, Copyright (c) 2026 Pavel Liashkov); see
[NOTICE](NOTICE).
