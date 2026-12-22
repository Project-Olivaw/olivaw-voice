# 01. Sound design

## What makes a sound read as a droid

R2-D2's voice was made by sound designer Ben Burtt with an ARP 2600 synthesiser combined with his
own voice (see [papers](papers.md)). We do not copy it; we take the general lesson, which also runs
through the research on robots' "non-linguistic utterances": people read emotion from the shape of
the pitch line and the rhythm, not from words. What the ear files under "droid":

| Ingredient | What it is | In the kit |
| --- | --- | --- |
| Portamento | pitch that glides instead of stepping | every segment glides `from_hz` to `to_hz`: `Linear`, `Exp` (constant speed in octaves), `EaseOut` (swoop that lands), `EaseIn` (slow then rushing) |
| Several waveforms at once | a second oscillator mixed in | `Layer`: a second wave at a ratio (an octave, a slight detune) |
| Ring modulation | the tone multiplied by a second sine: energy at the sum and difference frequencies, the metallic edge | `Ring`: ratio to the pitch and a wet share; the house ratio is 1.414, never harmonic |
| Trills and vibrato | fast or slow pitch wobble | `Lfo`: `Sine` (vibrato), `Square` (trill between two notes), `Random` (nervous jitter) |
| Filter sweeps | a resonant low-pass opening or closing | `Filter`: cutoff glides exponentially, resonance up to 90 percent |
| Envelopes and rests | short attacks, legato runs, silences | `attack_ms`, `release_ms` (0 means legato), `Segment::rest` |
| Pitched noise | a new random level every period | `Wave::Noise`: the gurgle and static |

## The Olivaw voice

Three choices make the robots sound like a family and not like anyone else's droid:

- the ring ratio is the square root of two everywhere (never a harmonic: always metallic);
- the speaking register is 520 to 3200 Hz, where a small speaker and a 12 mm buzzer are loud;
- chirps are `EaseOut` swoops of half an octave to 1.4 octaves with a quiet square layer an octave up.

## The moods

Each mood fixes a gesture; the seed picks the details, so no two utterances are equal but every
"happy" rises. Listen in [`sounds/`](../sounds/README.md).

| Mood | Gesture | Typical length | Priority |
| --- | --- | --- | --- |
| happy | 3 to 5 rising chirps, each higher, last one with vibrato | 0.6 s | 2 |
| curious | blips, a pause, a long `EaseIn` rise that hangs with vibrato | 0.75 s | 2 |
| affirmative | two beeps a fifth apart, an upward flick | 0.35 s | 3 |
| negative | a high blip, a slow falling sigh, filter closing | 0.75 s | 3 |
| alarmed | a fast high warble, a ring-modulated siren twice | 0.95 s | 8 |
| thinking | soft blips at a steady rate from a pentatonic set, a short warble | 0.9 s | 1 |
| greeting | rise, fall, rise (legato), a chirp | 0.65 s | 2 |
| boot | an accelerating arpeggio, a resonant opening sweep, two blips | 1.2 s | 6 |
| shutdown | a blip, a long falling sigh as the filter closes, a low blip | 1.5 s | 7 |
| low battery | two slow drooping tones, a tired wobble | 1.1 s | 4 |
| fall | a shriek up, a shaking ring-modulated top, a long metallic scream down | 1.0 s | 9 |
| obstacle | low ring-modulated gurgles, more and higher when closer | 0.4 to 1 s | 5 |
| chatter | 4 to 7 random syllables in a wandering register | 0.4 to 1.1 s | 0 |

A higher priority interrupts a lower one; equal or lower waits its turn (it is dropped, not
queued: a late "happy" is worse than none). Cooldowns stop floods: obstacle at most every 1.2 s,
fall every 3 s, low battery once a minute (`voice_core::director::cooldown_ms`).

## Telemetry

`Telemetry { speed_permille, tilt_cdeg, distance_mm, battery_permille }`, neutral when unknown.

| Input | Effect when the phrase is generated | Effect while it plays |
| --- | --- | --- |
| speed | pitch up to +25 percent, tempo up to 30 percent faster | live pitch bend, up to +25 percent |
| tilt | vibrato added: 2 cents per degree, up to 60 | |
| distance (under 1 m) | obstacle: 2 to 6 gurgles, up to 60 percent higher, shorter gaps | |
| battery (under 30 percent) | pitch down up to 20 percent, tempo up to 40 percent slower | |

Demos: `sounds/wav/demo-speed.wav`, `demo-obstacle.wav`, `demo-battery.wav`.

## Writing a new mood

1. Add a recipe in `crates/voice-core/src/generator/moods.rs` from the syllables in
   `syllables.rs` (or a new syllable).
2. Add the variant at the end of `Mood` (never in the middle: the card folders follow the order).
3. Add its direction to the tests in `generator/tests.rs` and to `EXPECT` in
   `scripts/spectrograms.py` if it has one.
4. `scripts/sounds.sh`, look at its spectrogram, listen, then `scripts/sd.sh`.

## Honest limits

- Nobody has listened yet. The program checks say the glides go the right way, the ring
  modulation puts energy at the sum and difference frequencies, nothing clips and nothing clicks.
  Whether it is charming is for ears.
- The obstacle gurgle sits at 180 to 500 Hz: a 1 W micro speaker is weak there `[measure]`. Raise
  `obstacle`'s register if it disappears.
- The ring-modulated saw can fold harmonics above 11 kHz back into the band at 22.05 kHz; on the
  fall scream this adds grit. Audible or not is `[listen]`.
