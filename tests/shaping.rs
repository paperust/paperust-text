//! Compares Arabic and Thai shaping with their snapshots.

mod common;

use paperust_text::{arabic, thai};

#[test]
fn arabic_shaping_matches_the_snapshot() {
    let cases = common::cases("shaping_cases.bin");
    let actual: Vec<String> = cases
        .iter()
        .map(|case| {
            let codepoints: Vec<String> = arabic::shape_text(case).iter().map(|cp| format!("{cp:x}")).collect();
            codepoints.join(" ")
        })
        .collect();
    common::assert_snapshot("arabic.txt", &cases, &actual);
}

#[test]
fn thai_clusters_match_the_snapshot() {
    let cases = common::cases("shaping_cases.bin");
    let actual: Vec<String> = cases.iter().map(|case| thai_line(case)).collect();
    common::assert_snapshot("thai.txt", &cases, &actual);
}

/// The clusters of a case with their glyph offsets, then `#` and the cluster boundaries.
fn thai_line(case: &[u8]) -> String {
    let clusters: Vec<String> = thai::build_clusters(case)
        .iter()
        .map(|cluster| {
            let glyphs: Vec<String> = cluster
                .iter()
                .map(|glyph| {
                    format!(
                        "{:x}:{}:{}:{}",
                        glyph.codepoint,
                        glyph.x_offset,
                        glyph.y_offset,
                        u8::from(glyph.zero_advance)
                    )
                })
                .collect();
            glyphs.join(" ")
        })
        .collect();
    let mut line = format!("{} #", clusters.join(" | "));
    let mut offset = 0;
    while offset < case.len() {
        let next = thai::next_cluster_boundary(case, offset);
        line.push_str(&format!(" {next}"));
        offset = if next > offset { next } else { offset + 1 };
    }
    line
}
