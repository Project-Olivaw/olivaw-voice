//! The sound bank: one canonical clip per mood in both renderings, demos of the telemetry
//! bending the voice, the microSD variants, and the generated README table.

use crate::render::{self, FS};
use crate::wav;
use std::fmt::Write as _;
use std::io;
use std::path::Path;
use voice_core::{Mood, Phrase, Telemetry, generate};
use voice_dfplayer::bank;

/// What each mood is meant to sound like (README table).
pub fn gesture(m: Mood) -> &'static str {
    match m {
        Mood::Happy => "quick rising chirps, each higher, last one with vibrato",
        Mood::Curious => "a few blips, a pause, a long rise that hangs: a question",
        Mood::Affirmative => "two bright beeps a fifth apart and an upward flick",
        Mood::Negative => "a high blip, then a slow falling sigh, filter closing",
        Mood::Alarmed => "a fast high warble, then a ring-modulated siren twice",
        Mood::Thinking => "soft blips at a steady rate from a small scale, a short warble",
        Mood::Greeting => "rise, fall, rise (legato) and a chirp: hello",
        Mood::Boot => "an accelerating arpeggio, an opening resonant sweep, two blips",
        Mood::Shutdown => "a blip, a long falling sigh as the filter closes, a low blip",
        Mood::LowBattery => "two slow drooping tones and a tired wobble",
        Mood::Fall => "a shriek up, a shaking top, a long metallic scream down",
        Mood::Obstacle => "low ring-modulated gurgles, busier when closer",
        Mood::Chatter => "random syllables; never the same twice",
    }
}

/// The canonical phrase of a mood: variant 0 of the card, neutral telemetry.
pub fn canonical(m: Mood) -> Phrase {
    generate(m, bank::seed(m, 0), &Telemetry::NEUTRAL)
}

fn name(m: Mood) -> String {
    format!("{:02}-{}", m.index() + 1, m.slug())
}

struct Row {
    file: String,
    ms: usize,
    what: String,
}

/// Renders the bank into `out` (`wav/`, `buzzer/`, `README.md`). Returns the rows written.
pub fn write_bank(out: &Path) -> io::Result<usize> {
    let mut rows = Vec::new();
    for m in Mood::ALL {
        let p = canonical(m);
        let n = name(m);
        let hifi = render::hifi(&p, &render::still);
        let buzz = render::buzzer(&p, &render::still);
        wav::write(&out.join(format!("wav/{n}.wav")), FS, &hifi)?;
        wav::write(&out.join(format!("buzzer/{n}.wav")), FS, &buzz)?;
        rows.push(Row {
            file: n,
            ms: p.duration_ms() as usize,
            what: gesture(m).to_owned(),
        });
    }
    for (n, what, hifi, buzz) in demos() {
        wav::write(&out.join(format!("wav/{n}.wav")), FS, &hifi)?;
        wav::write(&out.join(format!("buzzer/{n}.wav")), FS, &buzz)?;
        rows.push(Row {
            file: n.to_owned(),
            ms: hifi.len() * 1000 / FS as usize,
            what: what.to_owned(),
        });
    }
    std::fs::write(out.join("README.md"), readme(&rows))?;
    Ok(rows.len())
}

type Demo = (&'static str, &'static str, Vec<i16>, Vec<i16>);

/// Telemetry demos: the same voice bent by speed, distance and battery.
fn demos() -> Vec<Demo> {
    let mut v = Vec::new();
    // Speed: one chatter phrase, the wheels speeding up and slowing down under it.
    let p = generate(Mood::Chatter, 77, &Telemetry::NEUTRAL);
    let secs = p.duration_ms() as f32 / 1000.0;
    let wheels = move |t: f32| {
        let x = (t / secs).clamp(0.0, 1.0);
        let speed = (x * core::f32::consts::PI).sin();
        Telemetry {
            speed_permille: (speed * 1000.0) as i16,
            ..Telemetry::NEUTRAL
        }
        .live_pitch_permille()
    };
    v.push((
        "demo-speed",
        "chatter while the wheels speed up and slow down (live pitch bend)",
        render::hifi(&p, &wheels),
        render::buzzer(&p, &wheels),
    ));
    // Distance: the obstacle gurgle at 900, 600, 300 and 100 mm.
    let near: Vec<Phrase> = [900u16, 600, 300, 100]
        .iter()
        .map(|d| {
            generate(
                Mood::Obstacle,
                5,
                &Telemetry {
                    distance_mm: *d,
                    ..Telemetry::NEUTRAL
                },
            )
        })
        .collect();
    v.push((
        "demo-obstacle",
        "obstacle at 900, 600, 300 and 100 mm",
        render::join(
            &near
                .iter()
                .map(|p| render::hifi(p, &render::still))
                .collect::<Vec<_>>(),
            250,
        ),
        render::join(
            &near
                .iter()
                .map(|p| render::buzzer(p, &render::still))
                .collect::<Vec<_>>(),
            250,
        ),
    ));
    // Battery: the same chatter seed full and nearly empty.
    let pair: Vec<Phrase> = [1000u16, 50]
        .iter()
        .map(|b| {
            generate(
                Mood::Chatter,
                12,
                &Telemetry {
                    battery_permille: *b,
                    ..Telemetry::NEUTRAL
                },
            )
        })
        .collect();
    v.push((
        "demo-battery",
        "the same chatter with a full and a nearly empty battery",
        render::join(
            &pair
                .iter()
                .map(|p| render::hifi(p, &render::still))
                .collect::<Vec<_>>(),
            400,
        ),
        render::join(
            &pair
                .iter()
                .map(|p| render::buzzer(p, &render::still))
                .collect::<Vec<_>>(),
            400,
        ),
    ));
    v
}

fn readme(rows: &[Row]) -> String {
    let mut s = String::from(
        "# The sound bank\n\nGenerated by `cargo run -p voice-cli --release -- bank` (see `scripts/sounds.sh`). Do not edit.\n\n\
         Every clip exists twice: `wav/` is the amplifier path (PAM8403 and speaker, the full synth),\n\
         `buzzer/` is the same phrase as the passive buzzer plays it (one square wave). Mono, 16-bit,\n\
         22 050 Hz. Spectrograms of both are in `spectrograms/`; `index.html` plays them in a browser.\n\n\
         **No human has listened to these yet.** They were checked by program (tests in `voice-pcm`) and\n\
         by looking at the spectrograms; see `CHECK.md`.\n\n\
         | Clip | Length | What it should sound like | Amplifier | Buzzer | Spectrogram |\n| --- | ---: | --- | --- | --- | --- |\n",
    );
    for r in rows {
        let _ = writeln!(
            s,
            "| {f} | {ms} ms | {w} | [wav](wav/{f}.wav) | [wav](buzzer/{f}.wav) | [png](spectrograms/{f}.png) |",
            f = r.file,
            ms = r.ms,
            w = r.what
        );
    }
    s.push_str(
        "\nThe microSD card for the MP3-TF-16P is in `sd/` (one folder per mood, several variants each);\n\
         `docs/04-clip-player.md` says how to copy it.\n",
    );
    s
}

/// Renders every card variant as WAV into `out/NN/TTT.wav` (`scripts/sd.sh` encodes them).
pub fn write_sd(out: &Path) -> io::Result<usize> {
    let mut n = 0;
    for m in Mood::ALL {
        for v in 0..bank::variants(m) {
            let p = generate(m, bank::seed(m, v), &Telemetry::NEUTRAL);
            let path = out.join(format!("{:02}/{:03}.wav", bank::folder(m), v + 1));
            wav::write(&path, FS, &render::hifi(&p, &render::still))?;
            n += 1;
        }
    }
    Ok(n)
}
