#!/usr/bin/env bash
# Builds and runs the C++ oracle of paperust-text from papyrix-reader, in the oracle container:
# `just oracle [command]`.
#
#   oracle.sh text   reference results of the text helpers (NFC, Arabic and Thai shaping)
#                    for the cases of testdata/text -> testdata/golden/text
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CPP="${PAPYRIX_CPP:-$ROOT/../papyrix-reader}"
BUILD="$ROOT/target/oracle"
JOBS="$(getconf _NPROCESSORS_ONLN)"

[ -f "$CPP/platformio.ini" ] || { echo "papyrix-reader not found at $CPP (set PAPYRIX_CPP)" >&2; exit 1; }

case "${1:-}" in
  text)
    mkdir -p "$BUILD/text" "$ROOT/testdata/golden/text"
    A="$CPP/lib/ArabicShaper/src" T="$CPP/lib/ThaiShaper/src"
    g++ -std=c++20 -O1 -DTEST_BUILD -I"$CPP/lib/Utf8/src" -I"$A" -I"$T" -I"$CPP/test/mocks" -include Arduino.h \
      "$ROOT/tools/oracle/text/main.cpp" "$CPP/lib/Utf8/src/Utf8Nfc.cpp" "$CPP/lib/Utf8/src/Utf8.cpp" \
      "$A/ArabicShaper.cpp" "$A/ArabicCharacter.cpp" "$T/ThaiCharacter.cpp" "$T/ThaiClusterBuilder.cpp" \
      "$T/ThaiWordBreak.cpp" "$CPP/test/mocks/platform_stubs.cpp" -o "$BUILD/text/text_oracle"
    for kind in nfc:nfc_cases arabic:shaping_cases thai:shaping_cases; do
      "$BUILD/text/text_oracle" "${kind%%:*}" "$ROOT/testdata/text/${kind#*:}.bin" > "$ROOT/testdata/golden/text/${kind%%:*}.txt"
      echo "${kind%%:*}.txt: $(wc -l < "$ROOT/testdata/golden/text/${kind%%:*}.txt") lines"
    done
    ;;
  *)
    awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "${BASH_SOURCE[0]}"
    exit 2
    ;;
esac
