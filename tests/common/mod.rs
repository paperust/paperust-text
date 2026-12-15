//! Helpers shared by the snapshot tests.

#![allow(dead_code)]

use std::path::PathBuf;

/// A file of `testdata`.
pub fn testdata(path: &str) -> Vec<u8> {
    let full = format!("{}/testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&full).unwrap_or_else(|error| panic!("cannot read {full}: {error}"))
}

/// The cases of `testdata/text/<name>`, one per line.
pub fn cases(name: &str) -> Vec<Vec<u8>> {
    let cases = testdata(&format!("text/{name}"));
    cases.strip_suffix(b"\n").unwrap().split(|byte| *byte == b'\n').map(<[u8]>::to_vec).collect()
}

/// Compares the output of every case, one line each, with the snapshot
/// `testdata/golden/text/<name>`. With the environment variable `PAPERUST_BLESS` set to `1`
/// (`just bless`), writes the output over the snapshot instead.
pub fn assert_snapshot(name: &str, cases: &[Vec<u8>], actual: &[String]) {
    let path = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/golden/text")).join(name);
    let mut text = actual.join("\n");
    text.push('\n');
    if std::env::var_os("PAPERUST_BLESS").is_some_and(|bless| bless == "1") {
        std::fs::write(&path, text).unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
        return;
    }
    let expected =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    for ((case, ours), snapshot) in cases.iter().zip(actual).zip(expected.lines()) {
        assert_eq!(
            ours,
            snapshot,
            "{name}: input {:?} (`just bless` rewrites the snapshot)",
            String::from_utf8_lossy(case)
        );
    }
    assert_eq!(actual.len(), expected.lines().count(), "{name}: number of lines");
    assert!(text == expected, "{name}: line endings differ (`just bless` rewrites the snapshot)");
}
