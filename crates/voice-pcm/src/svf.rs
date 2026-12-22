//! Resonant low-pass filter: a state-variable filter discretised with the trapezoidal rule
//! (the "zero-delay feedback" form in Simper's note, docs/papers.md), in fixed point.
//!
//! Unlike the textbook Chamberlin filter it stays stable for every cutoff below Nyquist, which a
//! 16 kHz device sample rate needs: the sweeps go up to 7 kHz.

/// Coefficients in Q28.
const Q: u32 = 28;

/// The filter state and its current coefficients.
#[derive(Clone, Copy, Debug)]
pub struct Svf {
    a1: i64,
    a2: i64,
    a3: i64,
    ic1: i32,
    ic2: i32,
}

impl Default for Svf {
    fn default() -> Self {
        let mut s = Self {
            a1: 0,
            a2: 0,
            a3: 0,
            ic1: 0,
            ic2: 0,
        };
        s.set(0.45, 0);
        s
    }
}

impl Svf {
    /// Sets the cutoff as a fraction of the sample rate (clamped to 0.001..0.45) and the
    /// resonance in percent (0 is a Butterworth response, 90 rings strongly).
    pub fn set(&mut self, cutoff_over_fs: f32, resonance_pct: u8) {
        let x = cutoff_over_fs.clamp(0.001, 0.45);
        let g = libm::tanf(core::f32::consts::PI * x);
        let k = core::f32::consts::SQRT_2 - 1.1 * f32::from(resonance_pct.min(90)) / 100.0;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let scale = (1u64 << Q) as f32;
        self.a1 = (a1 * scale) as i64;
        self.a2 = (a2 * scale) as i64;
        self.a3 = (a3 * scale) as i64;
    }

    /// Filters one Q15 sample; returns the low-pass output.
    pub fn process(&mut self, v0: i32) -> i32 {
        let v3 = i64::from(v0) - i64::from(self.ic2);
        let v1 = (self.a1 * i64::from(self.ic1) + self.a2 * v3) >> Q;
        let v2 = i64::from(self.ic2) + ((self.a2 * i64::from(self.ic1) + self.a3 * v3) >> Q);
        let lim = 1i64 << 20;
        self.ic1 = (2 * v1 - i64::from(self.ic1)).clamp(-lim, lim) as i32;
        self.ic2 = (2 * v2 - i64::from(self.ic2)).clamp(-lim, lim) as i32;
        v2.clamp(-lim, lim) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osc::{Osc, increment};
    use voice_core::Wave;

    fn gain(cutoff: f32, tone_hz: f32, res: u8) -> f32 {
        let fs = 16_000;
        let mut f = Svf::default();
        f.set(cutoff / fs as f32, res);
        let mut o = Osc::new(1);
        let inc = increment(tone_hz, fs);
        let mut peak = 0;
        for i in 0..8000 {
            let y = f.process(o.next(Wave::Sine, inc));
            if i > 4000 {
                peak = peak.max(y.abs());
            }
        }
        peak as f32 / 32_767.0
    }

    #[test]
    fn passes_below_the_cutoff_and_cuts_above() {
        assert!(gain(2000.0, 200.0, 0) > 0.95);
        assert!(gain(500.0, 4000.0, 0) < 0.03); // two octaves... three: -12 dB per octave
        let at = gain(1000.0, 1000.0, 0);
        assert!(
            (at - 0.707).abs() < 0.05,
            "Butterworth: -3 dB at the cutoff, got {at}"
        );
    }

    #[test]
    fn resonance_lifts_the_cutoff() {
        assert!(gain(1000.0, 1000.0, 80) > 1.5);
    }

    #[test]
    fn stays_stable_at_the_top_of_the_band() {
        assert!(gain(7000.0, 7000.0, 90) < 20.0);
        assert!(gain(7000.0, 300.0, 0) > 0.9);
    }
}
