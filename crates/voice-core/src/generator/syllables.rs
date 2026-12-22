//! The syllables every mood is built from. Each one is a small gesture of one to three segments;
//! the character of the Olivaw voice lives here: an inharmonic ring ratio (1.414) for the
//! metallic edge, a saw layer an octave up for brightness, and fast landing glides.

use crate::phrase::{Filter, Glide, Layer, Lfo, LfoShape, Ring, Segment, Wave};
use crate::rng::Rng;

/// Lowest pitch of the speaking register.
pub const REG_LO_HZ: u16 = 520;
/// Highest pitch of the speaking register.
pub const REG_HI_HZ: u16 = 3200;
/// The house ring ratio: the square root of two, never a harmonic, always metallic.
pub const RING_MILLI: u16 = 1414;

/// Builds a phrase and counts segments that did not fit (tests require none).
#[derive(Default)]
pub struct Builder {
    /// The phrase so far.
    pub phrase: crate::phrase::Phrase,
    /// Segments dropped because the phrase was full.
    pub dropped: u8,
}

impl Builder {
    /// Appends a segment, or counts it as dropped.
    pub fn add(&mut self, s: Segment) {
        if self.phrase.push(s).is_err() {
            self.dropped = self.dropped.saturating_add(1);
        }
    }
}

/// Scales a pitch by a ratio in thousandths, clamped to what a small speaker can say.
pub fn scale(hz: u16, milli: u32) -> u16 {
    (u32::from(hz) * milli / 1000).clamp(80, 7500) as u16
}

/// A random pitch inside a register.
pub fn pitch(rng: &mut Rng, lo: u16, hi: u16) -> u16 {
    // Uniform in octaves, not in hertz, so low and high notes are equally likely to the ear.
    let x = rng.unit();
    let f = f32::from(lo) * libm::powf(f32::from(hi) / f32::from(lo), x);
    f as u16
}

/// A whistle that swoops and lands: the basic droid "word".
pub fn chirp(b: &mut Builder, rng: &mut Rng, from_hz: u16, up: bool) {
    let octaves_milli = rng.range(500, 1400);
    let ratio = libm::exp2f(octaves_milli as f32 / 1000.0);
    let to = if up {
        f32::from(from_hz) * ratio
    } else {
        f32::from(from_hz) / ratio
    };
    let mut s = Segment::tone(
        rng.range16(45, 110),
        from_hz,
        (to as u16).clamp(200, 7000),
        Wave::Sine,
    );
    s.glide = Glide::EaseOut;
    s.layer = Layer {
        wave: Wave::Square { duty_permille: 500 },
        ratio_milli: 2000,
        mix_pct: 18,
    };
    s.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: rng.range(8, 22) as u8,
    };
    s.level_pct = 85;
    b.add(s);
}

/// A short flat beep with a pulse timbre: the "bit" of droid talk.
pub fn blip(b: &mut Builder, rng: &mut Rng, hz: u16, level_pct: u8) {
    let duty = rng.pick(&[250u16, 330, 500], 500);
    let mut s = Segment::tone(rng.range16(28, 60), hz, hz, Wave::Square { duty_permille: duty });
    s.attack_ms = 2;
    s.release_ms = 10;
    s.level_pct = level_pct;
    s.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 12,
    };
    b.add(s);
}

/// A pure beep of a given length: boot arpeggios and confirmations.
pub fn beep(b: &mut Builder, hz: u16, dur_ms: u16, level_pct: u8) {
    let mut s = Segment::tone(dur_ms, hz, hz, Wave::Triangle);
    s.layer = Layer {
        wave: Wave::Square { duty_permille: 500 },
        ratio_milli: 1000,
        mix_pct: 35,
    };
    s.level_pct = level_pct;
    s.attack_ms = 2;
    s.release_ms = 12;
    b.add(s);
}

/// A trill between two notes with a ring-modulated edge: the droid warble.
pub fn warble(b: &mut Builder, rng: &mut Rng, hz: u16, rate_dhz: u16, depth_cents: u16, dur_ms: u16) {
    let mut s = Segment::tone(dur_ms, hz, scale(hz, rng.range(950, 1100)), Wave::Triangle);
    s.lfo = Lfo {
        shape: LfoShape::Square,
        rate_dhz,
        depth_cents,
    };
    s.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 30,
    };
    s.layer = Layer {
        wave: Wave::Saw,
        ratio_milli: 2000,
        mix_pct: 20,
    };
    s.level_pct = 85;
    b.add(s);
}

/// A long synth sweep with a resonant filter following it.
pub fn sweep(b: &mut Builder, from_hz: u16, to_hz: u16, dur_ms: u16, glide: Glide) {
    let mut s = Segment::tone(dur_ms, from_hz, to_hz, Wave::Saw);
    s.glide = glide;
    s.layer = Layer {
        wave: Wave::Square { duty_permille: 500 },
        ratio_milli: 1004,
        mix_pct: 30,
    };
    let (lo, hi) = (from_hz.min(to_hz), from_hz.max(to_hz));
    let (f0, f1) = if to_hz >= from_hz {
        (lo, scale(hi, 2500))
    } else {
        (scale(hi, 2500), lo)
    };
    s.filter = Filter {
        from_hz: f0,
        to_hz: f1,
        resonance_pct: 55,
    };
    s.attack_ms = 8;
    s.release_ms = 30;
    s.level_pct = 85;
    b.add(s);
}

/// A low, rough, ring-modulated bubble of pitched noise.
pub fn gurgle(b: &mut Builder, rng: &mut Rng, hz: u16, dur_ms: u16) {
    let mut s = Segment::tone(dur_ms, hz, scale(hz, rng.range(700, 1300)), Wave::Noise);
    s.ring = Ring {
        ratio_milli: rng.range16(2100, 3300),
        depth_pct: 65,
    };
    s.lfo = Lfo {
        shape: LfoShape::Random,
        rate_dhz: 280,
        depth_cents: 500,
    };
    s.layer = Layer {
        wave: Wave::Square { duty_permille: 300 },
        ratio_milli: 1000,
        mix_pct: 45,
    };
    s.filter = Filter {
        from_hz: 2400,
        to_hz: 900,
        resonance_pct: 40,
    };
    s.level_pct = 90;
    b.add(s);
}

/// A legato contour through several pitches (no dips between the parts).
pub fn contour(b: &mut Builder, points_hz: &[u16], part_ms: &[u16], wave: Wave) {
    let n = points_hz.len().saturating_sub(1).min(part_ms.len());
    for i in 0..n {
        let mut s = Segment::tone(part_ms[i], points_hz[i], points_hz[i + 1], wave);
        s.glide = Glide::EaseOut;
        s.layer = Layer {
            wave: Wave::Saw,
            ratio_milli: 2000,
            mix_pct: 15,
        };
        s.ring = Ring {
            ratio_milli: RING_MILLI,
            depth_pct: 10,
        };
        s.attack_ms = if i == 0 { 5 } else { 0 };
        s.release_ms = if i + 1 == n { 15 } else { 0 };
        b.add(s);
    }
}

/// Silence of a random length.
pub fn rest(b: &mut Builder, rng: &mut Rng, lo_ms: u16, hi_ms: u16) {
    b.add(Segment::rest(rng.range16(lo_ms, hi_ms)));
}
