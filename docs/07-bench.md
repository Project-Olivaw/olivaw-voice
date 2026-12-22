# 07. Bench bring-up

What to do when the parts are on the table. One ESP32 DevKit V1, a breadboard, the parts from
[bom](bom.md). Each step says what to measure and where to write it. Nothing below has been done
yet.

## 0. Listen on the Mac first

Open `sounds/index.html`. Play every clip, amplifier and buzzer. Note what you like and what you
do not (too shrill, too long, too quiet in the low register) next to the mood's name in an issue
or in `docs/01-sound-design.md`. The recipes are easy to change; changing them after wiring is the
same work.

## 1. Measure the parts

| What | How | Write it in |
| --- | --- | --- |
| bare buzzer: coil resistance | multimeter across the two leads | `docs/02-buzzer.md`, `docs/bom.md` |
| KY-006: piezo or magnetic, pinout | multimeter S to minus; follow the traces | same |
| bare buzzer: diameter, height, pin pitch | calipers | `hardware/params.toml` `[buzzer]` |
| KY-006 board size, hole, buzzer position | calipers | `[ky006]` |
| speaker: length, width, depth, rim | calipers | `[speaker]` |
| PAM8403 board: input capacitors present? | look for two small capacitors next to L/R in | `docs/03-amplifier.md` |
| MP3-TF-16P pin names | silkscreen | `docs/04-clip-player.md` |

Then `hardware/cad/cad.sh` and print the pod and the box.

## 2. Buzzer

1. Build the transistor stage of [02-buzzer](02-buzzer.md) on GPIO4 (diode and 33 ohm for the
   magnetic part, 1 kohm across for a piezo).
2. `cd firmware && . ~/export-esp.sh && cargo run --release` (the default bench is the buzzer).
3. The console prints `say happy ...`, `say curious ...`: each mood in turn, then chatter every 2
   to 5 s. Press BOOT: the fall.
4. Check: the transistor and the 33 ohm resistor stay cool after a minute of chatter; the board does
   not reset when the buzzer sounds (if it does, add 100 uF on 5 V).
5. Note the loudest pitch (the resonance): `olivaw-voice say` a few clips and compare by ear, or
   look for the loudest part of a sweep. Write it in `docs/02-buzzer.md`.
6. Write down the line `# longest voice wake-up so far: N us`.

## 3. Amplifier

1. Wire [03-amplifier](03-amplifier.md): GPIO13, two RC stages, 100 kohm, 1 uF, PAM8403 on 5 V with
   100 uF + 100 nF, speaker on L+ and L-.
2. `cargo run --release --features voice-bench/pcm`.
3. Listen for: a pop at start (the soft start should prevent it), hiss between phrases (try the
   second RC stage, shorter wires), distortion at the loudest moods (lower the volume in
   `voice-bench/src/demo.rs` or raise the 100 kohm).
4. Too quiet? Try 47 kohm and keep the volume at 60 percent or less (the speaker is 1 W).
5. Box: listen with the port open and with the plug. Write which is better in
   `docs/03-amplifier.md`; correct the port length in `params.toml` if the low notes are weak.
6. Write down `# longest voice wake-up so far: N us` again: this is the number for ESTEL.

## 4. Clip player

1. `scripts/sd.sh`, copy `sounds/sd/` to a FAT32 card as in [04-clip-player](04-clip-player.md).
2. Wire TX GPIO14 through 1 kohm to the module RX, BUSY to GPIO35, 5 V and both grounds, the
   speaker on SPK_1 and SPK_2.
3. `cargo run --release --features voice-bench/clip`.
4. The first clip should start about 1.5 s after reset. If the module ignores commands, raise
   `BOOT_MS` and `GAP_MS` in `crates/voice-dfplayer/src/driver.rs`.

## 5. All at once

`cargo run --release --features voice-bench/pcm,voice-bench/clip` plays all three in parallel:
the easiest way to compare them side by side.

## 6. Report

For each robot, the decision: buzzer only, amplifier, or clip player, with the wake-up time and
the current from 5 V. If it works: order three more sets (see [bom](bom.md)). Then the robot's
lead integrates from its page in `docs/integration/`.
