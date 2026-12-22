//! Pitch, cutoff and loudness of a segment at a moment: the one definition every renderer uses,
//! so the buzzer and the amplifier sing the same line.

use crate::phrase::{Glide, LfoShape, Segment};
use crate::rng::hash32;
use core::f32::consts::TAU;

/// Glide progress after shaping, from linear progress `x` in 0..=1.
pub fn shape(glide: Glide, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    match glide {
        Glide::Linear | Glide::Exp => x,
        Glide::EaseOut => {
            let r = 1.0 - x;
            1.0 - r * r * r
        }
        Glide::EaseIn => x * x * x,
    }
}

/// Pitch of the glide alone (no LFO) at progress `x` in 0..=1. 0 for a rest.
pub fn glide_hz(seg: &Segment, x: f32) -> f32 {
    if seg.is_rest() {
        return 0.0;
    }
    let f0 = f32::from(seg.from_hz);
    let f1 = f32::from(seg.to_hz.max(1));
    let p = shape(seg.glide, x);
    match seg.glide {
        Glide::Linear => f0 + (f1 - f0) * p,
        Glide::Exp | Glide::EaseOut | Glide::EaseIn => f0 * libm::powf(f1 / f0, p),
    }
}

/// LFO value in -1..=1 at `t_s` seconds into the segment. `salt` makes `Random` differ per segment.
pub fn lfo_unit(seg: &Segment, t_s: f32, salt: u32) -> f32 {
    let lfo = seg.lfo;
    if lfo.depth_cents == 0 || lfo.rate_dhz == 0 {
        return 0.0;
    }
    let cycles = f32::from(lfo.rate_dhz) * 0.1 * t_s;
    match lfo.shape {
        LfoShape::Sine => libm::sinf(TAU * cycles),
        LfoShape::Square => {
            if libm::fmodf(cycles, 1.0) < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        LfoShape::Random => {
            let step = cycles as u32;
            let h = hash32(step ^ salt.rotate_left(13));
            (h >> 8) as f32 / 8_388_608.0 - 1.0
        }
    }
}

/// Salt for the random LFO of segment `index`: depends on the content, not on the renderer.
pub fn salt(seg: &Segment, index: usize) -> u32 {
    hash32(u32::from(seg.from_hz) << 16 ^ u32::from(seg.dur_ms) ^ (index as u32).rotate_left(24))
}

/// Full pitch in hertz `t_ms` into the segment, with the LFO. 0 for a rest.
pub fn pitch_hz(seg: &Segment, t_ms: f32, salt: u32) -> f32 {
    let dur = f32::from(seg.dur_ms.max(1));
    let base = glide_hz(seg, t_ms / dur);
    if base <= 0.0 {
        return 0.0;
    }
    let cents = lfo_unit(seg, t_ms * 0.001, salt) * f32::from(seg.lfo.depth_cents);
    base * libm::exp2f(cents / 1200.0)
}

/// Filter cutoff in hertz `t_ms` into the segment (exponential sweep). 0 when bypassed.
pub fn cutoff_hz(seg: &Segment, t_ms: f32) -> f32 {
    let f = seg.filter;
    if f.from_hz == 0 {
        return 0.0;
    }
    let x = (t_ms / f32::from(seg.dur_ms.max(1))).clamp(0.0, 1.0);
    let f0 = f32::from(f.from_hz);
    let f1 = f32::from(f.to_hz.max(20));
    f0 * libm::powf(f1 / f0, x)
}

/// Loudness 0..=1 `t_ms` into the segment: level times the attack and release ramps.
pub fn envelope(seg: &Segment, t_ms: f32) -> f32 {
    if seg.is_rest() {
        return 0.0;
    }
    let level = f32::from(seg.level_pct.min(100)) / 100.0;
    let dur = f32::from(seg.dur_ms);
    let mut g = 1.0_f32;
    if seg.attack_ms > 0 {
        g = g.min(t_ms / f32::from(seg.attack_ms));
    }
    if seg.release_ms > 0 {
        g = g.min((dur - t_ms) / f32::from(seg.release_ms));
    }
    level * g.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phrase::{Lfo, Wave};

    fn seg(glide: Glide) -> Segment {
        let mut s = Segment::tone(100, 500, 2000, Wave::Sine);
        s.glide = glide;
        s
    }

    #[test]
    fn glides_start_and_end_on_their_pitches() {
        for g in [Glide::Linear, Glide::Exp, Glide::EaseOut, Glide::EaseIn] {
            let s = seg(g);
            assert!((glide_hz(&s, 0.0) - 500.0).abs() < 0.5, "{g:?}");
            assert!((glide_hz(&s, 1.0) - 2000.0).abs() < 0.5, "{g:?}");
        }
    }

    #[test]
    fn exp_glide_is_one_octave_per_half_of_a_two_octave_sweep() {
        // 500 -> 2000 Hz is two octaves: halfway in time is one octave up, 1000 Hz.
        assert!((glide_hz(&seg(Glide::Exp), 0.5) - 1000.0).abs() < 0.5);
        // Linear in hertz is 1250 Hz at the same moment.
        assert!((glide_hz(&seg(Glide::Linear), 0.5) - 1250.0).abs() < 0.5);
    }

    #[test]
    fn ease_out_is_ahead_and_ease_in_behind() {
        let mid = glide_hz(&seg(Glide::Exp), 0.3);
        assert!(glide_hz(&seg(Glide::EaseOut), 0.3) > mid);
        assert!(glide_hz(&seg(Glide::EaseIn), 0.3) < mid);
    }

    #[test]
    fn a_trill_jumps_between_two_notes() {
        let mut s = Segment::tone(1000, 1000, 1000, Wave::Square { duty_permille: 500 });
        s.lfo = Lfo {
            shape: LfoShape::Square,
            rate_dhz: 100,
            depth_cents: 1200,
        };
        // 10 Hz: high for the first 50 ms (one octave up), low for the next 50 ms.
        assert!((pitch_hz(&s, 25.0, 0) - 2000.0).abs() < 1.0);
        assert!((pitch_hz(&s, 75.0, 0) - 500.0).abs() < 1.0);
    }

    #[test]
    fn envelope_ramps_in_and_out_and_rests_are_silent() {
        let s = Segment::tone(100, 1000, 1000, Wave::Sine);
        assert!(envelope(&s, 0.0) < 0.01);
        assert!((envelope(&s, 50.0) - 0.8).abs() < 1e-3);
        assert!(envelope(&s, 100.0) < 0.01);
        assert!(envelope(&Segment::rest(50), 25.0) < 1e-6);
    }

    #[test]
    fn cutoff_sweeps_exponentially() {
        let mut s = Segment::tone(100, 1000, 1000, Wave::Saw);
        s.filter.from_hz = 400;
        s.filter.to_hz = 1600;
        assert!((cutoff_hz(&s, 50.0) - 800.0).abs() < 1.0);
    }
}
