# CLAUDE.md: olivaw-voice

The droid voice kit for every Project Olivaw robot. **Built and checked on the Mac; never flashed,
never wired, never heard by a person.** Keep that true everywhere: do not write "sounds great",
"works" or "tested on the robot" until someone has done it.

## Rules of this repository

- One description, several back ends. A sound is changed in `voice-core` (phrases, moods,
  generator); the renderers only decide how to play it. The buzzer and the synth both read the
  pitch line from `voice_core::pitch`: never give one of them its own idea of the pitch.
- `no_std` and no allocation in `voice-core`, `voice-pcm`, `voice-buzzer`, `voice-dfplayer`.
  Integer arithmetic per sample in `voice-pcm` (the ESP32-S2 has no FPU); floats only per block.
- The voice is optional. Nothing in `firmware/voice-esp` may block, wait for an answer from the
  hardware, or fail loudly when nothing is wired. Robots post requests and never await them.
- Original sounds only: generic gestures, never a sample or a close imitation of a film sound.
- `sounds/` is generated (`scripts/sounds.sh`, `scripts/sd.sh`); `hardware/cad/step`, `stl` and
  `CAD_REPORT.md` are generated (`hardware/cad/cad.sh`). Do not edit them by hand.
- The card layout (folder per mood, variants, seeds) lives in `voice_dfplayer::bank`; the CLI and
  the firmware both use it. Changing `Mood` order breaks cards already written.
- Anything about a bought part that was not measured carries `[measure]`.
- Never edit the robot repositories from here. `docs/integration/*.md` are the hand-off.
- No emojis. English. Files around 300 lines. Commits as Youngermaster, no AI attribution,
  branch `master`.

## Commands

```sh
scripts/verify.sh                          # everything; --quick skips firmware and CAD
cargo test --workspace                     # host tests
scripts/sounds.sh                          # bank, spectrograms, CHECK.md, index.html
cd firmware && . ~/export-esp.sh && cargo build --release                       # ESP32, buzzer
cd firmware && cargo build --release --features voice-bench/pcm,voice-bench/clip # all back ends
cd firmware && cargo build-s2 --release                                         # ESP32-S2
hardware/cad/cad.sh                        # printed parts
```

## Things that will bite

- The esp-* crates are pinned as one set (esp-hal 1.2.2). ESTEL and POTRO (the Jansen-linkage walker) run the
  esp-hal 1.1 line: they copy `voice-esp` files and adapt the I2S constructor (docs/06-firmware.md).
- A LEDC timer's frequency is shared by every channel on it: the buzzer needs a timer of its own.
- The bench's `esp-println` prints on UART0; on the S2 Mini that is not the USB port.
- `scripts/spectrograms.py --check` fails if a mood loses its direction or a clip clips.
