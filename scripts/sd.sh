#!/usr/bin/env bash
# Builds the MP3-TF-16P microSD card image in sounds/sd: one folder per mood (01 to 13, in
# voice_core::Mood order), files 001.mp3 to NNN.mp3. Needs LAME (free software, LGPL; the MP3
# patents have expired): brew install lame. Without LAME it leaves WAV files, which the module
# also plays.
#   scripts/sd.sh
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cargo run -q --release -p voice-cli -- sd "$tmp"
rm -rf sounds/sd
mkdir -p sounds/sd
for dir in "$tmp"/*/; do
  folder=$(basename "$dir")
  mkdir -p "sounds/sd/$folder"
  for wav in "$dir"*.wav; do
    name=$(basename "$wav" .wav)
    if command -v lame >/dev/null; then
      lame --quiet -m m -b 64 "$wav" "sounds/sd/$folder/$name.mp3"
    else
      cp "$wav" "sounds/sd/$folder/$name.wav"
    fi
  done
done
find sounds/sd -type f | wc -l | awk '{printf "sd: %d files in sounds/sd\n", $1}'
du -sh sounds/sd
