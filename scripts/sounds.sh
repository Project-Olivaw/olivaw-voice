#!/usr/bin/env bash
# Renders the sound bank (sounds/wav, sounds/buzzer, sounds/README.md), the spectrograms and the
# automatic listening check (sounds/spectrograms, sounds/CHECK.md), and the listening page.
#   scripts/sounds.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo run -q --release -p voice-cli -- bank sounds
uv run -q --with numpy --with matplotlib python scripts/spectrograms.py sounds
python3 scripts/listen_page.py sounds
