#!/usr/bin/env bash
# Every check of this repository, cheapest first. Green before anything is called done. Nothing
# here needs hardware: nothing has been flashed, wired or heard yet.
#   scripts/verify.sh           everything
#   scripts/verify.sh --quick   host crates and the sound bank only
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
QUICK=${1:-}
step() { printf '\n== %s\n' "$1"; }

step "Host crates: format, lints, tests"
cargo fmt --all --check
cargo clippy --workspace --all-targets -q -- -D warnings
cargo test --workspace -q 2>&1 | grep -E "^test result|FAILED|panicked|error" | awk '{ok+=$4; bad+=$6} /FAILED|panicked|error/ {print; fail=1} END {printf "host tests: %d passed, %d failed\n", ok, bad; exit (bad>0||fail)}'

step "Sound bank is current (render again, compare with the committed WAV files)"
cargo run -q --release -p voice-cli -- bank sounds
git diff --exit-code --stat -- sounds/wav sounds/buzzer sounds/README.md

step "Automatic listening check (glide directions, clipping, clicks at the ends)"
uv run -q --with numpy --with matplotlib python scripts/spectrograms.py sounds --check

if [ "$QUICK" = "--quick" ]; then
  step "Skipped with --quick: firmware builds, CAD"
elif [ -f "$HOME/export-esp.sh" ]; then
  step "Firmware: format, lints, ESP32 and ESP32-S2 builds (compiled only, never flashed)"
  cd "$ROOT/firmware"
  # shellcheck disable=SC1091
  . "$HOME/export-esp.sh" >/dev/null 2>&1
  cargo fmt --all --check
  cargo clippy --release --workspace -q --features voice-bench/pcm,voice-bench/clip -- -D warnings
  cargo build --release -q
  cargo build --release -q --features voice-bench/pcm,voice-bench/clip
  ls -l target-xtensa/xtensa-esp32-none-elf/release/voice-bench | awk '{printf "ESP32 bench ELF (buzzer, amplifier, clip player): %d bytes\n", $5}'
  cargo build-s2 --release -q
  ls -l target-xtensa/xtensa-esp32s2-none-elf/release/voice-bench | awk '{printf "ESP32-S2 bench ELF (buzzer): %d bytes\n", $5}'
else
  step "Firmware SKIPPED: no ~/export-esp.sh (install with espup)"
fi

if [ "$QUICK" != "--quick" ]; then
  step "CAD: parts valid and on the bed, cavity volume and port tuning"
  "$ROOT/hardware/cad/cad.sh" --check 2>&1 | grep -v -i warn
fi

step "Repository rules: file length, no placeholders, no emojis"
cd "$ROOT"
long=$(git ls-files --cached --others --exclude-standard -- '*.rs' '*.py' '*.sh' | xargs wc -l | awk '$2 != "total" && $1 > 330 {print}')
[ -z "$long" ] || { echo "files over 330 lines:"; echo "$long"; exit 1; }
if git ls-files --cached --others --exclude-standard -- '*.md' '*.py' '*.rs' '*.toml' ':!:scripts/verify.sh' | xargs grep -n -E '\bTODO\b'; then echo "placeholders left"; exit 1; fi
if git ls-files --cached --others --exclude-standard -- '*.md' '*.py' '*.rs' '*.toml' '*.html' | xargs perl -CSD -ne 'if (/[\x{1F300}-\x{1FAFF}\x{2600}-\x{27BF}]/) { print "$ARGV:$.: $_"; $f=1 } END { exit($f ? 1 : 0) }'; then :; else echo "emojis found"; exit 1; fi
echo "rules hold"

printf '\nverify: all green (host-tested and compiled; never flashed, never wired, never heard)\n'
