//! Compares NFC normalisation with its snapshot.

mod common;

use paperust_text::normalize_nfc;

#[test]
fn normalisation_matches_the_snapshot() {
    let cases = common::cases("nfc_cases.bin");
    let actual: Vec<String> = cases
        .iter()
        .map(|case| {
            let mut text = case.clone();
            normalize_nfc(&mut text);
            text.iter().map(|byte| format!("{byte:02x}")).collect()
        })
        .collect();
    common::assert_snapshot("nfc.txt", &cases, &actual);
}
