<a href="https://github.com/Project-Olivaw"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/olivaw-lockup-project-dark.png">
  <img src="docs/brand/olivaw-lockup-project-light.png" alt="Project Olivaw" width="300">
</picture></a>

# Olivaw Voice

> A sci-fi droid voice for every Olivaw robot: chirps, warbles, glissandos and ring-modulated
> chatter, generated on the robot from one description and played on whatever is wired: a passive
> buzzer today, a PAM8403 amplifier and a speaker later, or clips from an MP3-TF-16P card. The
> voice reacts to the robot (pitch follows the wheels, a shriek when it falls, a gurgle when
> something is close) and it is optional: with nothing wired, or the feature off, the robot
> behaves exactly as before.

Part of [Project Olivaw](https://github.com/Project-Olivaw).

**Status: built and checked on the Mac. Never flashed, never wired, never heard by a person.**
The host crates pass their tests (glides, ring-modulation sidebands, click-free envelopes and the
1-bit encoder are checked by program), the sound bank was rendered and its spectrograms were
looked at, and the bench firmware compiles for the ESP32 and the ESP32-S2. The parts arrived for
testing (one of each; three more sets if it works): every number about them that the seller does
not state is marked `[measure]`.

## Hear it first

Open [`sounds/index.html`](sounds/index.html) in a browser, or the table in
[`sounds/README.md`](sounds/README.md): 13 moods and 3 telemetry demos, each as the amplifier plays
it (`sounds/wav/`) and as the buzzer plays it (`sounds/buzzer/`), with spectrograms. Make new ones:

```sh
cargo run --release -p voice-cli -- say happy 7            # happy-7-amp.wav
cargo run --release -p voice-cli -- say fall 3 --buzzer    # the buzzer version
cargo run --release -p voice-cli -- say obstacle --distance 150
cargo run --release -p voice-cli -- say chatter 12 --speed 800 --battery 100
```

![Spectrogram of the fall: shriek, shaking top, metallic scream](sounds/spectrograms/11-fall.png)

## How it is built

One phrase description, several back ends ([overview](docs/00-overview.md)):

| Crate | What it does | Runs on |
| --- | --- | --- |
| [`voice-core`](crates/voice-core) | Phrases as data, the seeded generator for 13 moods, telemetry bends, the event director | everywhere, `no_std`, no alloc |
| [`voice-pcm`](crates/voice-pcm) | The synth: oscillators with PolyBLEP, a second layer, ring modulation, a resonant filter sweep; the 1-bit encoder for an I2S pin | everywhere, `no_std`, integer per sample |
| [`voice-buzzer`](crates/voice-buzzer) | The same phrase as (frequency, duration, duty) steps for one square wave | everywhere, `no_std` |
| [`voice-dfplayer`](crates/voice-dfplayer) | DFPlayer / MP3-TF-16P frames, reply parser, command spacing, the card layout | everywhere, `no_std` |
| [`voice-cli`](crates/voice-cli) | Renders the bank to WAV, lays out the microSD card | the Mac |
| [`firmware/voice-esp`](firmware/voice-esp) | esp-hal back ends: LEDC buzzer, I2S one-bit amplifier feed with DMA, DFPlayer UART | ESP32, ESP32-S2 |
| [`firmware/voice-bench`](firmware/voice-bench) | Bench firmware: plays the bank, BOOT button makes it fall, reports its own timing | ESP32 DevKit V1 |

## Guide

1. [Overview](docs/00-overview.md): the pieces and how a request travels.
2. [Sound design](docs/01-sound-design.md): what makes a sound read as a droid, the moods, the telemetry.
3. [Buzzer](docs/02-buzzer.md): piezo or magnetic, the transistor stage, wiring, the printed pod.
4. [Amplifier](docs/03-amplifier.md): the 1-bit I2S feed, the RC filter, the PAM8403, the speaker box.
5. [Clip player](docs/04-clip-player.md): the MP3-TF-16P, its card, its wiring.
6. [Timing](docs/05-timing.md): why the voice cannot slow a control loop down.
7. [Firmware integration](docs/06-firmware.md): the cargo feature, the runtime switch, events.
8. [Bench bring-up](docs/07-bench.md): what to do with the parts on the table, step by step.
9. Per robot: [ESTEL](docs/integration/estel.md), [Olivaw Rover](docs/integration/olivaw-rover.md),
   [POTRO](docs/integration/potro.md), [Zancudo](docs/integration/zancudo.md),
   [Lazaro](docs/integration/lazaro.md).
10. [Parts and order](docs/bom.md), [references](docs/papers.md).

Printed parts (buzzer pod, KY-006 cradle, ported speaker box with a plug): `hardware/cad/`, built
from `hardware/params.toml` by `hardware/cad/cad.sh`; sizes and the port tuning in
[`CAD_REPORT.md`](hardware/cad/CAD_REPORT.md).

## Print it

[hardware/print/PRINT.md](hardware/print/PRINT.md) lists ready OrcaSlicer files, in printing order: open one, slice, upload, print.
The settings are inside. Sliced, not printed yet: measure the bought parts first, their sizes
are still guesses.

## Checks

```sh
scripts/verify.sh            # host tests, the bank is current, listening check, ESP32 + S2 builds, CAD, rules
scripts/sounds.sh            # render the bank, spectrograms and the listening page again
scripts/sd.sh                # rebuild the microSD folders (needs LAME for MP3)
cd firmware && . ~/export-esp.sh && cargo run --release   # flash the buzzer bench (not done yet)
```

The sounds are original: built from generic gestures (glides, trills, ring modulation, filter
sweeps), not sampled or copied from any film. MIT licence.
