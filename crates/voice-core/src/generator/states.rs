//! Recipes for the robot's state: waking, sleeping, alarms, falls, obstacles, a tired battery.
//! The social moods are in `moods.rs`.

use super::syllables::{Builder, RING_MILLI, beep, blip, gurgle, pitch, rest, scale, sweep, warble};
use crate::phrase::{Glide, Lfo, LfoShape, Ring, Segment, Wave};
use crate::rng::Rng;

/// A fast high warble, then a ring-modulated siren up and down, twice.
pub fn alarmed(b: &mut Builder, rng: &mut Rng) {
    let f = pitch(rng, 1600, 2200);
    let (rate, dur) = (rng.range16(180, 240), rng.range16(260, 340));
    warble(b, rng, f, rate, 700, dur);
    rest(b, rng, 20, 40);
    for _ in 0..2 {
        for (from, to) in [(scale(f, 700), scale(f, 1400)), (scale(f, 1400), scale(f, 700))] {
            let mut s = Segment::tone(
                rng.range16(130, 170),
                from,
                to,
                Wave::Square { duty_permille: 500 },
            );
            s.glide = Glide::Linear;
            s.ring = Ring {
                ratio_milli: 1500,
                depth_pct: 50,
            };
            s.level_pct = 100;
            s.attack_ms = 0;
            s.release_ms = 0;
            b.add(s);
        }
    }
    b.add(Segment::rest(20));
}

/// An arpeggio that speeds up, an opening sweep, and two blips: awake.
pub fn boot(b: &mut Builder, rng: &mut Rng) {
    let root = pitch(rng, 520, 700);
    let ladder: [u32; 7] = [1000, 1260, 1498, 2000, 2520, 2997, 4000];
    for (i, r) in ladder.iter().enumerate() {
        let dur = 95 - 9 * i as u16;
        beep(b, scale(root, *r), dur, 70 + 3 * i as u8);
        b.add(Segment::rest(18));
    }
    sweep(
        b,
        root,
        scale(root, rng.range(3800, 4400)),
        rng.range16(380, 480),
        Glide::Exp,
    );
    rest(b, rng, 50, 70);
    let f = scale(root, 4000);
    blip(b, rng, f, 80);
    b.add(Segment::rest(35));
    blip(b, rng, scale(f, 1260), 85);
}

/// A blip, then a long falling sigh as the filter closes, and a last low blip.
pub fn shutdown(b: &mut Builder, rng: &mut Rng) {
    let top = pitch(rng, 1800, 2300);
    blip(b, rng, top, 75);
    rest(b, rng, 60, 90);
    let mut s = Segment::tone(
        rng.range16(950, 1250),
        top,
        scale(top, rng.range(160, 210)),
        Wave::Saw,
    );
    s.glide = Glide::EaseOut;
    s.filter = crate::phrase::Filter {
        from_hz: 6000,
        to_hz: 260,
        resonance_pct: 60,
    };
    s.lfo = Lfo {
        shape: LfoShape::Sine,
        rate_dhz: 50,
        depth_cents: 30,
    };
    s.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 20,
    };
    s.attack_ms = 10;
    s.release_ms = 200;
    b.add(s);
    rest(b, rng, 90, 130);
    let mut last = Segment::tone(140, 320, 290, Wave::Triangle);
    last.release_ms = 100;
    last.level_pct = 55;
    b.add(last);
}

/// Two slow drooping tones, the second lower, and a tired wobble.
pub fn low_battery(b: &mut Builder, rng: &mut Rng) {
    let f = pitch(rng, 900, 1100);
    for hi in [f, scale(f, 750)] {
        let mut s = Segment::tone(rng.range16(230, 290), hi, scale(hi, 900), Wave::Triangle);
        s.layer = crate::phrase::Layer {
            wave: Wave::Saw,
            ratio_milli: 1000,
            mix_pct: 25,
        };
        s.level_pct = 65;
        s.release_ms = 40;
        b.add(s);
        rest(b, rng, 70, 100);
    }
    let mut w = Segment::tone(420, scale(f, 600), scale(f, 480), Wave::Sine);
    w.lfo = Lfo {
        shape: LfoShape::Sine,
        rate_dhz: 45,
        depth_cents: 80,
    };
    w.level_pct = 55;
    w.release_ms = 120;
    b.add(w);
}

/// A shriek up, a shaking top, and a long scream down full of ring modulation and jitter.
pub fn fall(b: &mut Builder, rng: &mut Rng) {
    let low = pitch(rng, 700, 900);
    let top = scale(low, rng.range(4200, 4800)).min(4200);
    let mut up = Segment::tone(rng.range16(70, 95), low, top, Wave::Saw);
    up.glide = Glide::EaseOut;
    up.level_pct = 100;
    up.release_ms = 0;
    b.add(up);
    let mut shake = Segment::tone(
        rng.range16(150, 190),
        top,
        top,
        Wave::Square { duty_permille: 500 },
    );
    shake.lfo = Lfo {
        shape: LfoShape::Square,
        rate_dhz: 250,
        depth_cents: 500,
    };
    shake.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 60,
    };
    shake.level_pct = 100;
    shake.attack_ms = 0;
    shake.release_ms = 0;
    b.add(shake);
    let mut down = Segment::tone(rng.range16(650, 800), top, scale(low, 500), Wave::Saw);
    down.glide = Glide::EaseIn;
    down.ring = Ring {
        ratio_milli: RING_MILLI,
        depth_pct: 70,
    };
    down.lfo = Lfo {
        shape: LfoShape::Random,
        rate_dhz: 300,
        depth_cents: 150,
    };
    down.filter = crate::phrase::Filter {
        from_hz: 7000,
        to_hz: 700,
        resonance_pct: 50,
    };
    down.level_pct = 100;
    down.attack_ms = 0;
    down.release_ms = 120;
    b.add(down);
}

/// Low gurgles; more of them, faster and higher as the obstacle comes closer.
pub fn obstacle(b: &mut Builder, rng: &mut Rng, urgency: f32) {
    let n = 2 + (urgency * 4.0) as u32;
    let lift = 1000 + (urgency * 600.0) as u32;
    for _ in 0..n {
        let f = scale(pitch(rng, 180, 320), lift);
        let dur = rng.range16(90, 150);
        gurgle(b, rng, f, dur);
        let gap = (90.0 - 60.0 * urgency) as u16;
        b.add(Segment::rest(gap.max(25)));
    }
}
