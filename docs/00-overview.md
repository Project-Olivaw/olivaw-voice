# 00. Overview

## The idea in one paragraph

A droid voice is mostly gesture: a pitch that swoops and lands, a trill, a metallic edge, a filter
opening. Gestures can be written down as data. So the kit describes every utterance once, as a
`Phrase` (a list of segments: pitch glide, waveform, second layer, ring modulation, vibrato or
trill, filter sweep, loudness envelope), and lets each output device play as much of it as it can.
The amplifier path plays all of it. The buzzer plays the pitch line and fakes the rest. The clip
player plays files the same synth rendered on the Mac.

## How a request travels

```mermaid
flowchart LR
  E["robot event<br/>(fall, boot, obstacle...)"] --> D["Director<br/>priority, cooldown, chatter"]
  T["telemetry<br/>speed, tilt, distance, battery"] --> D
  D -->|"Request: mood, seed, phrase"| L["VoiceLink<br/>(a static; never blocks)"]
  T -->|live pitch bend| L
  L --> B["buzzer task<br/>LEDC, 4 ms steps"]
  L --> P["amplifier task<br/>synth, 1-bit I2S, DMA"]
  L --> C["clip task<br/>UART to MP3-TF-16P"]
  B --> BZ[passive buzzer]
  P --> RC[RC filter] --> AMP[PAM8403] --> SPK[speaker]
  C --> MP3[MP3-TF-16P] --> SPK2[speaker]
```

1. Something happens in the robot's control loop: it calls `director.on_event(now, Event::Fall,
   &telemetry)`. The director answers `None` (voice off, a more important phrase playing, mood in
   its cooldown) or a `Request` with a fresh seed and the phrase already bent by the telemetry.
2. The robot posts the request: `LINK.say(req)`. That copies about a kilobyte into a signal and
   returns. The robot never waits for the voice.
3. The voice task, wherever it runs, picks the request up at its next wake-up and plays it. It
   reads the live pitch bend (from the wheel speed) every step or block.
4. Idle: `director.poll(now, &telemetry)` every tick produces chatter every 20 to 60 s.

## Where each piece lives

| Piece | Crate | Notes |
| --- | --- | --- |
| Phrase, Segment, Wave, Glide, Lfo, Ring, Layer, Filter | `voice-core::phrase` | fixed capacity (32 segments), `Copy` |
| Pitch, cutoff and loudness at a time | `voice-core::pitch` | the single definition both renderers use |
| 13 moods and their recipes | `voice-core::generator` | deterministic: same mood, seed and telemetry, same phrase |
| Telemetry and its bends | `voice-core::telemetry` | neutral values for robots without a sensor |
| Director | `voice-core::director` | events to moods, priorities, cooldowns, chatter |
| Synth | `voice-pcm::render` | 16 kHz on the chip, 22.05 kHz for the files |
| 1-bit encoder | `voice-pcm::onebit` | 128 bits per sample with error feedback |
| Buzzer steps | `voice-buzzer` | 4 ms steps, tricks for what one square wave cannot do |
| Clip protocol | `voice-dfplayer` | frames, replies, command spacing, card layout |
| Hardware | `firmware/voice-esp` | three async tasks and `VoiceLink` |

## Which output to use

| | Passive buzzer | PAM8403 + speaker | MP3-TF-16P + speaker |
| --- | --- | --- | --- |
| Sound | one square wave, chirpy, thin | full synth, the real thing | full synth, pre-rendered |
| Reacts to telemetry | yes, live | yes, live | only by picking a variant |
| Pins | 1 GPIO | 1 GPIO (I2S data) | 1 UART TX (+ BUSY input) |
| CPU | a few register writes every 4 ms | about 1 to 3 percent of one core `[measure]` | none |
| Parts cost (Didacticas, Dec 2026) | 785 COP bare, 2 112 COP module | 2 827 + 2 304 COP | 5 983 + 2 304 COP + a card |
| Status | compiled | compiled | compiled |

Start with the buzzer on every robot (one pin, no power worries); add the amplifier where there
is room and a 5 V rail. The clip player is the fallback for a robot without a free I2S pin or CPU.
