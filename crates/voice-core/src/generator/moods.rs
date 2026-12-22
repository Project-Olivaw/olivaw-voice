//! One recipe per mood. A recipe fixes the gesture (rising, falling, steady, shaking) and leaves
//! the details (pitches, counts, lengths) to the seed, so every utterance is new but every
//! "happy" sounds happy.

use super::syllables::{
    Builder, REG_HI_HZ, REG_LO_HZ, RING_MILLI, beep, blip, chirp, contour, gurgle, pitch, rest, scale, sweep,
    warble,
};
use crate::phrase::{Glide, Lfo, LfoShape, Ring, Segment, Wave};
use crate::rng::Rng;

/// Quick rising chirps, each a little higher, and a last one with a happy vibrato.
pub fn happy(b: &mut Builder, rng: &mut Rng) {
    let mut f = pitch(rng, 900, 1500);
    for _ in 0..rng.range(3, 5) {
        chirp(b, rng, f, true);
        rest(b, rng, 18, 45);
        f = scale(f, rng.range(1050, 1250)).min(2600);
    }
    let mut last = Segment::tone(rng.range16(160, 240), f, scale(f, 1500), Wave::Sine);
    last.glide = Glide::EaseOut;
    last.lfo = Lfo {
        shape: LfoShape::Sine,
        rate_dhz: 90,
        depth_cents: 45,
    };
    last.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 15,
    };
    b.add(last);
}

/// A few mid blips, a pause, then a long rise that hangs with a vibrato: "hm?".
pub fn curious(b: &mut Builder, rng: &mut Rng) {
    for _ in 0..rng.range(2, 3) {
        let f = pitch(rng, 800, 1400);
        blip(b, rng, f, 70);
        rest(b, rng, 30, 60);
    }
    rest(b, rng, 60, 110);
    let f = pitch(rng, 700, 1000);
    let mut q = Segment::tone(
        rng.range16(380, 520),
        f,
        scale(f, rng.range(1800, 2400)),
        Wave::Triangle,
    );
    q.glide = Glide::EaseIn;
    q.lfo = Lfo {
        shape: LfoShape::Sine,
        rate_dhz: 62,
        depth_cents: 35,
    };
    q.filter = crate::phrase::Filter {
        from_hz: 900,
        to_hz: 5000,
        resonance_pct: 45,
    };
    q.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 12,
    };
    q.release_ms = 40;
    b.add(q);
}

/// Two bright beeps, the second a fifth higher, and a quick upward flick.
pub fn affirmative(b: &mut Builder, rng: &mut Rng) {
    let f = pitch(rng, 1000, 1400);
    beep(b, f, rng.range16(70, 95), 85);
    rest(b, rng, 30, 50);
    beep(b, scale(f, 1500), rng.range16(100, 130), 90);
    rest(b, rng, 15, 25);
    chirp(b, rng, scale(f, 1500), true);
}

/// A short high blip, then a long falling sigh with a slow wobble and a darkening filter.
pub fn negative(b: &mut Builder, rng: &mut Rng) {
    let top = pitch(rng, 1300, 1800);
    blip(b, rng, top, 70);
    rest(b, rng, 40, 70);
    let mut s = Segment::tone(
        rng.range16(520, 760),
        top,
        scale(top, rng.range(330, 420)),
        Wave::Saw,
    );
    s.lfo = Lfo {
        shape: LfoShape::Sine,
        rate_dhz: 42,
        depth_cents: 60,
    };
    s.filter = crate::phrase::Filter {
        from_hz: 4000,
        to_hz: 500,
        resonance_pct: 35,
    };
    s.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 25,
    };
    s.release_ms = 80;
    s.level_pct = 75;
    b.add(s);
}

/// Soft blips at a steady rate from a small scale, then a short "hmm" warble.
pub fn thinking(b: &mut Builder, rng: &mut Rng) {
    let root = pitch(rng, 700, 1000);
    let steps: [u32; 5] = [1000, 1122, 1260, 1498, 1682];
    for _ in 0..rng.range(6, 9) {
        let f = scale(root, rng.pick(&steps, 1000) * rng.pick(&[1u32, 2], 1));
        let mut s = Segment::tone(45, f, f, Wave::Square { duty_permille: 300 });
        s.ring = Ring {
            ratio_milli: RING_MILLI,
            depth_pct: 20,
        };
        s.level_pct = 55;
        s.attack_ms = 2;
        s.release_ms = 10;
        b.add(s);
        b.add(Segment::rest(40));
    }
    warble(b, rng, root, 75, 120, 220);
}

/// "Hel-lo-o": a rise, a fall and a rise, legato, then a chirp.
pub fn greeting(b: &mut Builder, rng: &mut Rng) {
    let f = pitch(rng, 800, 1100);
    let pts = [f, scale(f, 1600), scale(f, 1150), scale(f, 1900)];
    let parts = [
        rng.range16(110, 140),
        rng.range16(130, 170),
        rng.range16(180, 230),
    ];
    contour(b, &pts, &parts, Wave::Triangle);
    rest(b, rng, 50, 80);
    chirp(b, rng, scale(f, 1500), true);
}

/// A random string of syllables in a wandering register.
pub fn chatter(b: &mut Builder, rng: &mut Rng) {
    let syllables = rng.range(4, 7);
    let mut f = pitch(rng, REG_LO_HZ + 300, REG_HI_HZ - 900);
    for _ in 0..syllables {
        match rng.range(0, 9) {
            0..=2 => {
                let up = rng.chance(60);
                chirp(b, rng, f, up);
            }
            3..=5 => {
                let level = rng.range(55, 85) as u8;
                blip(b, rng, f, level);
            }
            6 => {
                let rate = rng.range16(90, 200);
                let dur = rng.range16(110, 220);
                let depth = rng.range16(200, 600);
                warble(b, rng, f, rate, depth, dur);
            }
            7 => {
                let to = scale(f, rng.pick(&[500u32, 700, 1500, 2000], 1500));
                sweep(b, f, to, rng.range16(140, 260), Glide::EaseOut);
            }
            8 => {
                let g = pitch(rng, 200, 360);
                let dur = rng.range16(60, 110);
                gurgle(b, rng, g, dur);
            }
            _ => {
                blip(b, rng, f, 70);
                b.add(Segment::rest(25));
                blip(b, rng, scale(f, 1260), 70);
            }
        }
        rest(b, rng, 15, 80);
        f = scale(f, rng.range(750, 1330)).clamp(REG_LO_HZ, REG_HI_HZ);
    }
}
