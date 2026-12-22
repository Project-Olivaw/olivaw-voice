//! The procedural generator: a mood, a seed and the telemetry in, a phrase out.
//!
//! Deterministic: the same three inputs give the same phrase on every machine, so the WAV the
//! owner hears on the Mac is the phrase the robot plays for that seed.

mod moods;
mod states;
pub mod syllables;

use crate::mood::Mood;
use crate::phrase::{Lfo, LfoShape, Phrase};
use crate::rng::{Rng, hash32};
use crate::telemetry::{Bend, Telemetry};
use syllables::Builder;

/// Generates a phrase for `mood`. Change `seed` for a new utterance of the same mood.
pub fn generate(mood: Mood, seed: u32, telemetry: &Telemetry) -> Phrase {
    build(mood, seed, telemetry).phrase
}

/// Like [`generate`], also reporting segments that did not fit (always 0; the tests check it).
pub fn build(mood: Mood, seed: u32, telemetry: &Telemetry) -> Builder {
    let mut rng = Rng::new(hash32(seed) ^ u32::from(mood.index()).wrapping_mul(0x9e37_79b9));
    let bend = telemetry.bend();
    let mut b = Builder::default();
    match mood {
        Mood::Happy => moods::happy(&mut b, &mut rng),
        Mood::Curious => moods::curious(&mut b, &mut rng),
        Mood::Affirmative => moods::affirmative(&mut b, &mut rng),
        Mood::Negative => moods::negative(&mut b, &mut rng),
        Mood::Alarmed => states::alarmed(&mut b, &mut rng),
        Mood::Thinking => moods::thinking(&mut b, &mut rng),
        Mood::Greeting => moods::greeting(&mut b, &mut rng),
        Mood::Boot => states::boot(&mut b, &mut rng),
        Mood::Shutdown => states::shutdown(&mut b, &mut rng),
        Mood::LowBattery => states::low_battery(&mut b, &mut rng),
        Mood::Fall => states::fall(&mut b, &mut rng),
        Mood::Obstacle => states::obstacle(&mut b, &mut rng, bend.urgency),
        Mood::Chatter => moods::chatter(&mut b, &mut rng),
    }
    apply_bend(&mut b.phrase, &bend);
    b
}

/// Bends a phrase: pitch, tempo and a wobble when the body is tilted.
pub fn apply_bend(phrase: &mut Phrase, bend: &Bend) {
    let pitch_milli = (bend.pitch * 1000.0) as u32;
    for s in phrase.segments_mut() {
        if !s.is_rest() {
            s.from_hz = syllables::scale(s.from_hz, pitch_milli);
            s.to_hz = syllables::scale(s.to_hz, pitch_milli);
        }
        if s.filter.from_hz != 0 {
            s.filter.from_hz = syllables::scale(s.filter.from_hz, pitch_milli);
            s.filter.to_hz = syllables::scale(s.filter.to_hz, pitch_milli);
        }
        s.dur_ms = ((f32::from(s.dur_ms) * bend.tempo) as u16).max(10);
        if bend.wobble_cents > 0 && !s.is_rest() {
            if s.lfo.depth_cents == 0 {
                s.lfo = Lfo {
                    shape: LfoShape::Sine,
                    rate_dhz: 55,
                    depth_cents: bend.wobble_cents,
                };
            } else {
                s.lfo.depth_cents = s.lfo.depth_cents.saturating_add(bend.wobble_cents);
            }
        }
    }
}

#[cfg(test)]
mod tests;
