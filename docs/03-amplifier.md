# 03. The amplifier path: synth, 1-bit I2S, PAM8403, speaker

## Why one I2S data pin

The classic ESP32 has two 8-bit DACs (GPIO25 and 26) and the S2 two more (GPIO17 and 18), but
ESTEL uses GPIO25 and 26 for its stepper, the rover and the car firmware use GPIO25 for the lidar,
and a DAC needs the CPU to write every sample (16 000 interrupts a second). Instead the kit sends a
**1-bit stream on an I2S data pin**:

- The synth renders 16-bit samples at 16 kHz, a chunk of 128 (8 ms) per wake-up.
- `voice_pcm::onebit` turns each sample into 128 bits whose share of ones is the sample's level,
  spread evenly, with the rounding error carried to the next sample (a first-order sigma-delta
  at the sample rate). 129 levels, about 7 bits: coarse for music, plenty for a droid.
- The I2S peripheral runs 16-bit stereo at 64 kHz, which is 2.048 Mbit/s on the data pin: 128 bits
  per audio sample. Its DMA clocks the bits out on its own from a 8 KB ring. BCLK and WS are not
  connected to anything.
- An RC low-pass turns the bit stream into a voltage. The mid level is an alternating 1010 pattern
  at 1 MHz, far above anything audible.

This works on any output GPIO, on the ESP32 and the ESP32-S2, and on both esp-hal lines the robots
use. (The classic ESP32 also has a hardware PDM mode on I2S0 in esp-hal 1.2; it is not used so that
every robot has the same path.)

## Wiring

```
GPIO (I2S data) ── 1 kohm ──┬── 1 kohm ──┬── 100 kohm ── 1 uF ── PAM8403 L-IN (or R-IN)
                            │            │
                          22 nF        22 nF
                            │            │
GND ────────────────────────┴────────────┴────────────────────── PAM8403 GND (input side)

5 V (logic buck, not the motor rail) ── PAM8403 VCC, with 100 uF + 100 nF across VCC-GND at the module
PAM8403 L+ ── speaker ── L-          (never join L- and R-, never tie a minus output to ground)
```

- **Two RC stages**, each 1 kohm and 22 nF: corner at 7.2 kHz each, 12 dB per octave above. The
  1 MHz carrier is gone; the 16 kHz residue of odd levels is down about 15 dB and above what the
  speaker plays. One stage also works; two are cheap.
- **100 kohm series resistor**: sets the loudness ceiling. The PAM8403 has a fixed 24 dB gain with
  an internal input resistor of at least 18 kohm (datasheet). An extra 100 kohm in series makes the
  gain about 2 x 142 / 118 = 2.4. Then a full-scale sine from the pin (3.3 V peak to peak, 1.17 V
  rms) gives about 2.8 V rms into 8 ohm: about 1 W, the speaker's rating. The synth peaks near half
  scale, so real phrases stay near 0.25 W at full volume. If it is too quiet, 47 kohm doubles it;
  then keep the software volume (`VoiceLink::set_volume`) at 60 percent or less. `[measure]`
- **1 uF**: blocks the 1.65 V average of the stream. Most PAM8403 boards already have input
  capacitors `[measure]`; a second one does no harm.
- **Soft start**: the firmware ramps the stream from 0 V to the mid level over 100 ms before the
  first sound (`onebit::warmup_sample`), so the coupling capacitor charges without a pop.
- **Power**: 2.5 to 5.5 V (datasheet). Take 5 V from the robot's logic buck, never from the motor
  supply; star the grounds at the buck. 1 W into 8 ohm draws about 0.25 A average from 5 V with
  short peaks; the datasheet recommends a low-ESR capacitor at the supply pins, and a large one
  (up to 1000 uF) when the leads are long.
- **Noise**: the PAM8403 is filterless class D; the speaker wires carry its switching. Twist them,
  keep them short and away from the IMU, I2C and encoder wires.

Datasheet numbers (Diodes Inc. PAM8403): supply 2.5 to 5.5 V; 1.4 W into 8 ohm at 5 V and 10
percent distortion, 3 W into 4 ohm; closed-loop gain 24 dB. The module's seller adds "Las salidas
negativas de los canales izquierdo y derecho no deben conectarse juntas". The speaker
(PARL-8-1W-1020): 8 ohm, 1 W, 85 dB/W, oval; size not given `[measure]`.

## The speaker box

A bare speaker in a printed shell sounds thin: the back wave cancels the front. Close the back.

`hardware/cad/stl/speaker-back.stl` and `speaker-front.stl` make a small box: the front holds the
speaker in a pocket behind grille slots; the back is the cavity with four M3 inserts, two mounting
tabs and a 5 mm port. `port-plug.stl` closes the port.

Numbers from `hardware/cad/CAD_REPORT.md` (rebuild after measuring the speaker):

- about 8.6 cm3 of air behind the speaker (12 cm3 inside, minus the insert bosses and the speaker);
- a 5 mm port, 8 mm long, tunes the cavity to about 840 Hz:
  f = c / (2 pi) x sqrt(A / (V x Leq)), Leq = L + 0.3 D (Helmholtz resonator, see papers).

The "15 to 20 cm3, 5 to 6 mm port" rule of thumb is for 28 to 40 mm speakers; for a 10 x 20 mm
micro speaker it would tune near 550 Hz, where such a speaker barely moves. The useful tuning is
near the speaker's own resonance: play `olivaw-voice say` sweeps or a tone generator, find where it
gets loud `[measure]`, then lengthen the port (lower) or shorten it (higher) in `params.toml`.
Listen with the plug in and out: ported should be louder in the low register (boot, shutdown,
obstacle) and no worse above. Print PETG, 3 perimeters (2.4 mm walls in the parameters), 30
percent infill or more; seal the seam with a thin bead of hot glue or a gasket of tape.

In a robot's shell the same idea works without the separate box: a closed pocket behind the speaker
with the volume above and a round port, which is how the integration pages describe it.

## Cost on the chip

Per wake-up: render 128 samples (three oscillators, filter, envelope) and encode them. Estimated
at 100 to 300 microseconds on a 240 MHz ESP32 `[measure]`; the bench prints the worst case
it sees. The ESP32-S2 has no FPU: the per-block pitch and filter maths are software floats there,
roughly twice the time `[measure]`. See [05-timing](05-timing.md).
