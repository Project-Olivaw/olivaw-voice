//! The step player: a phrase in, (frequency, duration, duty) steps out, one at a time, so the
//! firmware never holds more than one step and a live pitch bend applies immediately.

use voice_core::{Phrase, Segment, Wave, pitch, rng::Rng};

/// One PWM setting held for a while. `hz == 0` is silence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// Square-wave frequency, 0 for silence.
    pub hz: u16,
    /// How long to hold it, in microseconds.
    pub dur_us: u32,
    /// High time per period in permille.
    pub duty_permille: u16,
}

/// What the buzzer and its driver can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Update period in milliseconds: shorter follows glides better, costs more wake-ups.
    pub step_ms: u8,
    /// Lowest useful pitch; lower notes are folded up by octaves.
    pub min_hz: u16,
    /// Highest useful pitch; higher notes are folded down by octaves.
    pub max_hz: u16,
    /// Duty cap. 500 is the loudest square; never above it (coil heating, `[measure]`).
    pub max_duty_permille: u16,
    /// Loudness (percent) under which a step is silent rather than very thin.
    pub silence_below_pct: u8,
}

impl Profile {
    /// Defaults for the 12 mm passive buzzers and the KY-006 module.
    pub const DEFAULT: Self = Self {
        step_ms: 4,
        min_hz: 150,
        max_hz: 7000,
        max_duty_permille: 500,
        silence_below_pct: 12,
    };
}

impl Default for Profile {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Plays one phrase as buzzer steps.
#[derive(Clone, Debug)]
pub struct Player {
    phrase: Phrase,
    profile: Profile,
    seg: usize,
    t_us: u32,
    step: u32,
    bend_permille: u16,
    rng: Rng,
    active: bool,
}

impl Player {
    /// An idle player.
    pub fn new(profile: Profile) -> Self {
        Self {
            phrase: Phrase::new(),
            profile,
            seg: 0,
            t_us: 0,
            step: 0,
            bend_permille: 1000,
            rng: Rng::new(0xb022),
            active: false,
        }
    }

    /// Starts a phrase, replacing whatever was playing.
    pub fn play(&mut self, phrase: &Phrase) {
        self.phrase = *phrase;
        self.seg = 0;
        self.t_us = 0;
        self.step = 0;
        self.active = !phrase.is_empty();
    }

    /// Stops; the next step is `None`.
    pub fn stop(&mut self) {
        self.active = false;
    }

    /// Whether steps remain.
    pub fn is_playing(&self) -> bool {
        self.active
    }

    /// Live pitch multiplier in permille.
    pub fn set_bend(&mut self, permille: u16) {
        self.bend_permille = permille.clamp(250, 4000);
    }

    /// The next step, or `None` when the phrase is over.
    pub fn next_step(&mut self) -> Option<Step> {
        while self.active {
            let Some(seg) = self.phrase.segments().get(self.seg).copied() else {
                self.active = false;
                break;
            };
            let seg_us = u32::from(seg.dur_ms) * 1000;
            if self.t_us >= seg_us {
                self.seg += 1;
                self.t_us = 0;
                continue;
            }
            let dur_us = (u32::from(self.profile.step_ms.max(1)) * 1000).min(seg_us - self.t_us);
            let mid_ms = (self.t_us + dur_us / 2) as f32 / 1000.0;
            let step = self.shape(&seg, mid_ms, dur_us);
            self.t_us += dur_us;
            self.step = self.step.wrapping_add(1);
            return Some(step);
        }
        None
    }

    fn shape(&mut self, seg: &Segment, t_ms: f32, dur_us: u32) -> Step {
        let silent = Step {
            hz: 0,
            dur_us,
            duty_permille: 0,
        };
        let env = pitch::envelope(seg, t_ms);
        if seg.is_rest() || env * 100.0 < f32::from(self.profile.silence_below_pct) {
            return silent;
        }
        let mut f =
            pitch::pitch_hz(seg, t_ms, pitch::salt(seg, self.seg)) * f32::from(self.bend_permille) / 1000.0;
        let k = self.step;
        let ring = seg.ring;
        let r = f32::from(ring.ratio_milli) / 1000.0;
        if ring.ratio_milli > 0 && ring.depth_pct >= 25 {
            // Sum and difference bands, the two things a ring modulator makes.
            let (sum, diff) = (f * (1.0 + r), (f * (r - 1.0)).abs().max(f * 0.25));
            f = if ring.depth_pct >= 60 {
                if k.is_multiple_of(2) { sum } else { diff }
            } else {
                match k % 4 {
                    1 => sum,
                    3 => diff,
                    _ => f,
                }
            };
        } else if seg.layer.mix_pct >= 30 && (k / 2) % 2 == 1 {
            f *= f32::from(seg.layer.ratio_milli) / 1000.0;
        }
        if seg.wave == Wave::Noise {
            f *= 0.7 + 0.6 * self.rng.unit();
        }
        let base = match seg.wave {
            Wave::Square { duty_permille } => duty_permille.min(1000 - duty_permille.min(1000)),
            Wave::Saw => 250,
            Wave::Triangle => 400,
            Wave::Sine => 500,
            Wave::Noise => 300,
        };
        let cut = pitch::cutoff_hz(seg, t_ms);
        let base = if cut > 0.0 && cut < 2.0 * f { 500 } else { base };
        let duty = ((f32::from(base) * env) as u16).clamp(40, self.profile.max_duty_permille);
        Step {
            hz: self.fold(f),
            dur_us,
            duty_permille: duty,
        }
    }

    fn fold(&self, mut f: f32) -> u16 {
        let (lo, hi) = (f32::from(self.profile.min_hz), f32::from(self.profile.max_hz));
        while f > hi {
            f *= 0.5;
        }
        while f < lo && f > 0.0 {
            f *= 2.0;
        }
        f as u16
    }
}

/// Joins consecutive steps with the same pitch and duty (fewer PWM writes).
pub fn merged(mut steps: impl Iterator<Item = Step>) -> impl Iterator<Item = Step> {
    let mut held = steps.next();
    core::iter::from_fn(move || {
        let mut cur = held?;
        loop {
            match steps.next() {
                Some(s) if s.hz == cur.hz && s.duty_permille == cur.duty_permille => cur.dur_us += s.dur_us,
                other => {
                    held = other;
                    return Some(cur);
                }
            }
        }
    })
}

#[cfg(test)]
mod tests;
