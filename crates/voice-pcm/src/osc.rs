//! Fixed-point oscillators: a 32-bit phase accumulator per voice, Q15 samples out.
//!
//! Integer arithmetic per sample, so the ESP32-S2 (no floating-point unit) renders as cheaply as
//! the classic ESP32. Saw and pulse use PolyBLEP corrections: without them, a 3 kHz saw at a
//! 16 kHz sample rate folds its harmonics back as an inharmonic hiss.

use voice_core::Wave;

/// Full scale of a Q15 sample.
pub const ONE: i32 = 32_768;
const TABLE_BITS: u32 = 10;
const TABLE_LEN: usize = 1 << TABLE_BITS;

const fn sine_at(i: usize) -> i16 {
    // Taylor series around the nearest multiple of pi/2, evaluated at compile time.
    let x = (i as f64) * core::f64::consts::TAU / TABLE_LEN as f64;
    let (quadrant, r) = {
        let q = (x / core::f64::consts::FRAC_PI_2 + 0.5) as i64;
        (q, x - q as f64 * core::f64::consts::FRAC_PI_2)
    };
    let r2 = r * r;
    let s = r * (1.0 - r2 / 6.0 * (1.0 - r2 / 20.0 * (1.0 - r2 / 42.0 * (1.0 - r2 / 72.0))));
    let c = 1.0 - r2 / 2.0 * (1.0 - r2 / 12.0 * (1.0 - r2 / 30.0 * (1.0 - r2 / 56.0)));
    let v = match quadrant & 3 {
        0 => s,
        1 => c,
        2 => -s,
        _ => -c,
    };
    (v * 32_767.0) as i16
}

const fn sine_table() -> [i16; TABLE_LEN + 1] {
    let mut t = [0i16; TABLE_LEN + 1];
    let mut i = 0;
    while i <= TABLE_LEN {
        t[i] = sine_at(i % TABLE_LEN);
        i += 1;
    }
    t
}

static SINE: [i16; TABLE_LEN + 1] = sine_table();

/// Sine of a 32-bit phase, Q15, linearly interpolated.
pub fn sine(phase: u32) -> i32 {
    let i = (phase >> (32 - TABLE_BITS)) as usize;
    let frac = ((phase >> (16 - TABLE_BITS)) & 0xffff) as i32;
    let a = i32::from(SINE[i]);
    let b = i32::from(SINE[i + 1]);
    a + (((b - a) * frac) >> 16)
}

/// PolyBLEP residual in Q15 for phase `t` and increment `dt` (both 32-bit phase units).
fn blep(t: u32, dt: u32) -> i32 {
    if dt == 0 {
        return 0;
    }
    let dt64 = i64::from(dt);
    if t < dt {
        let x = (i64::from(t) << 16) / dt64; // 0..1 in Q16
        let v = 2 * x - ((x * x) >> 16) - 65_536;
        (v >> 1) as i32
    } else if t > u32::MAX - dt {
        let x = ((i64::from(t) - (1i64 << 32)) << 16) / dt64; // -1..0 in Q16
        let v = ((x * x) >> 16) + 2 * x + 65_536;
        (v >> 1) as i32
    } else {
        0
    }
}

/// One oscillator.
#[derive(Clone, Copy, Debug, Default)]
pub struct Osc {
    /// Phase, a full turn is 2^32.
    pub phase: u32,
    noise: i32,
    lfsr: u32,
}

impl Osc {
    /// A silent oscillator at phase 0. `seed` feeds the noise waveform.
    pub const fn new(seed: u32) -> Self {
        Self {
            phase: 0,
            noise: 0,
            lfsr: seed | 1,
        }
    }

    /// Advances by `inc` and returns the next sample of `wave` in Q15.
    pub fn next(&mut self, wave: Wave, inc: u32) -> i32 {
        let t = self.phase;
        let (next, wrapped) = t.overflowing_add(inc);
        self.phase = next;
        match wave {
            Wave::Sine => sine(t),
            Wave::Triangle => {
                let x = (t >> 15) as i32; // 0..131071
                ((x - 65_536).abs() - 32_768).clamp(-ONE, ONE - 1)
            }
            Wave::Saw => ((t >> 16) as i32 - ONE) - blep(t, inc),
            Wave::Square { duty_permille } => {
                let d = u32::from(duty_permille.clamp(10, 990));
                let edge = ((u64::from(d) << 32) / 1000) as u32;
                let naive = if t < edge { ONE - 1 } else { -ONE };
                let dc = ((2 * i64::from(d) - 1000) * i64::from(ONE) / 1000) as i32;
                naive + blep(t, inc) - blep(t.wrapping_sub(edge), inc) - dc
            }
            Wave::Noise => {
                if wrapped {
                    // xorshift32: a new level once per period gives pitched noise.
                    let mut x = self.lfsr;
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    self.lfsr = x;
                    self.noise = (x >> 16) as i32 - ONE;
                }
                self.noise
            }
        }
    }
}

/// Phase increment for `hz` at `sample_rate_hz`.
pub fn increment(hz: f32, sample_rate_hz: u32) -> u32 {
    let max = sample_rate_hz as f32 * 0.49;
    let f = hz.clamp(0.0, max);
    (f64::from(f) * 4_294_967_296.0 / f64::from(sample_rate_hz)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_table_hits_the_landmarks() {
        assert!(sine(0).abs() <= 1);
        assert!((sine(1 << 30) - 32_767).abs() <= 2);
        assert!(sine(1 << 31).abs() <= 2);
        assert!((sine(3 << 30) + 32_767).abs() <= 2);
    }

    #[test]
    fn waves_stay_in_range_and_have_no_dc() {
        let waves = [
            Wave::Sine,
            Wave::Triangle,
            Wave::Saw,
            Wave::Square { duty_permille: 500 },
            Wave::Square { duty_permille: 200 },
        ];
        for w in waves {
            let mut o = Osc::new(1);
            let inc = increment(441.0, 44_100); // exactly 100 samples per period
            let mut sum = 0i64;
            for _ in 0..10_000 {
                let v = o.next(w, inc);
                // A narrow pulse with its DC removed swings up to 2 * (1 - duty) of full scale.
                assert!((-66_000..=66_000).contains(&v), "{w:?} {v}");
                sum += i64::from(v);
            }
            assert!((sum / 10_000).abs() < 700, "{w:?} dc {}", sum / 10_000);
        }
    }

    #[test]
    fn increment_counts_turns_per_second() {
        let inc = increment(1000.0, 16_000);
        let turns = u64::from(inc) * 16_000 / (1u64 << 32);
        assert!((999..=1000).contains(&turns), "{turns}");
    }
}
