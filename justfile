# paperust-text: UTF-8 decoding, NFC composition, Arabic and Thai shaping.
# Host recipes run inside `nix develop`.

default:
    @just --list

# Format, lint and test.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

test:
    cargo test --workspace

# Rewrite the snapshots in testdata/golden/text from the current code.
bless:
    PAPERUST_BLESS=1 cargo test --workspace

