//! The streaming sample renderer: give it a phrase, then ask for samples a buffer at a time.
//!
//! Work is split in two rates. Every block (at most 16 samples, about 1 ms) the renderer asks
//! `voice_core::pitch` for pitch, cutoff and loudness, in floating point. Every sample it only
//! adds, multiplies and shifts integers, ramping pitch and gain linearly across the block, so a
//! glide is smooth and a level change never clicks. The cost per call is bounded by the buffer
//! length, which is how the firmware keeps its control loop on time (docs/05-timing.md).

use crate::osc::{ONE, Osc, increment, sine};
use crate::svf::Svf;
use voice_core::{Phrase, Segment, pitch};

/// Samples per control block.
pub const BLOCK: usize = 16;

/// Renders phrases to signed 16-bit samples.
#[derive(Clone, Debug)]
pub struct Renderer {
    sample_rate_hz: u32,
    phrase: Phrase,
    seg: usize,
    pos: u32,
    main: Osc,
    layer: Osc,
    ring: Osc,
    svf: Svf,
    inc: u32,
    gain_q16: i32,
    bend_permille: u16,
    volume_pct: u8,
    active: bool,
}

impl Renderer {
    /// A silent renderer.
    pub fn new(sample_rate_hz: u32) -> Self {
        Self {
            sample_rate_hz,
            phrase: Phrase::new(),
            seg: 0,
            pos: 0,
            main: Osc::new(0x1234_5678),
            layer: Osc::new(0x0bad_cafe),
            ring: Osc::new(7),
            svf: Svf::default(),
            inc: 0,
            gain_q16: 0,
            bend_permille: 1000,
            volume_pct: 80,
            active: false,
        }
    }

    /// Sample rate this renderer was made for.
    pub fn sample_rate_hz(&self) -> u32 {
        self.sample_rate_hz
    }

    /// Starts a phrase, replacing whatever was playing (the gain ramps, no click).
    pub fn play(&mut self, phrase: &Phrase) {
        self.phrase = *phrase;
        self.seg = 0;
        self.pos = 0;
        self.active = !phrase.is_empty();
    }

    /// Stops after a short fade.
    pub fn stop(&mut self) {
        self.active = false;
    }

    /// Whether a phrase is still sounding (including the final fade).
    pub fn is_playing(&self) -> bool {
        self.active || self.gain_q16 > 0
    }

    /// Live pitch multiplier in permille (1000 is none): pitch follows the wheels.
    pub fn set_bend(&mut self, permille: u16) {
        self.bend_permille = permille.clamp(250, 4000);
    }

    /// Master volume, 0 to 100 percent.
    pub fn set_volume(&mut self, pct: u8) {
        self.volume_pct = pct.min(100);
    }

    fn seg_len(&self, s: &Segment) -> u32 {
        (u64::from(s.dur_ms) * u64::from(self.sample_rate_hz) / 1000) as u32
    }

    /// Fills `out` completely: the phrase, then silence. Returns the samples that carried sound.
    pub fn fill(&mut self, out: &mut [i16]) -> usize {
        let mut done = 0;
        let mut sounding = 0;
        while done < out.len() {
            let n = (out.len() - done).min(BLOCK);
            let n = self.block(&mut out[done..done + n]);
            if self.is_playing() {
                sounding = done + n;
            }
            done += n;
        }
        sounding
    }

    /// Renders up to one block that does not cross a segment boundary; returns its length.
    fn block(&mut self, out: &mut [i16]) -> usize {
        // Skip finished and empty segments.
        while self.active {
            match self.phrase.segments().get(self.seg) {
                Some(s) if self.pos < self.seg_len(s) => break,
                Some(_) => {
                    self.seg += 1;
                    self.pos = 0;
                }
                None => self.active = false,
            }
        }
        let fs = self.sample_rate_hz;
        let seg = if self.active {
            self.phrase.segments().get(self.seg).copied()
        } else {
            None
        };
        let mut n = out.len();
        let (target_inc, target_gain) = match seg {
            Some(s) => {
                let left = self.seg_len(&s) - self.pos;
                n = n.min(left as usize);
                let end_ms = (self.pos + n as u32) as f32 * 1000.0 / fs as f32;
                let salt = pitch::salt(&s, self.seg);
                let hz = pitch::pitch_hz(&s, end_ms, salt) * f32::from(self.bend_permille) / 1000.0;
                let cut = pitch::cutoff_hz(&s, end_ms);
                if cut > 0.0 {
                    self.svf.set(cut / fs as f32, s.filter.resonance_pct);
                } else {
                    self.svf.set(0.45, 0);
                }
                let env = pitch::envelope(&s, end_ms) * f32::from(self.volume_pct) / 100.0;
                let inc = if hz > 0.0 { increment(hz, fs) } else { self.inc };
                (inc, (env * 65_536.0) as i32)
            }
            None => (self.inc, 0),
        };
        let blank = Segment::rest(0);
        let s = seg.unwrap_or(blank);
        let step_inc = (i64::from(target_inc) - i64::from(self.inc)) / n as i64;
        let step_gain = (target_gain - self.gain_q16) / n as i32;
        let layer_ratio = u64::from(s.layer.ratio_milli);
        let ring_ratio = u64::from(s.ring.ratio_milli);
        let layer_mix = i32::from(s.layer.mix_pct.min(100));
        let ring_mix = i32::from(s.ring.depth_pct.min(100));
        for sample in out.iter_mut().take(n) {
            self.inc = (i64::from(self.inc) + step_inc) as u32;
            self.gain_q16 += step_gain;
            let inc = self.inc;
            let mut v = self.main.next(s.wave, inc);
            if layer_mix > 0 {
                let l_inc = (u64::from(inc) * layer_ratio / 1000).min(u64::from(u32::MAX / 2)) as u32;
                let l = self.layer.next(s.layer.wave, l_inc);
                v = (v * (100 - layer_mix) + l * layer_mix) / 100;
            }
            if ring_mix > 0 && ring_ratio > 0 {
                let r_inc = (u64::from(inc) * ring_ratio / 1000).min(u64::from(u32::MAX / 2)) as u32;
                self.ring.phase = self.ring.phase.wrapping_add(r_inc);
                let product = (v * sine(self.ring.phase)) >> 15;
                v = (v * (100 - ring_mix) + product * ring_mix) / 100;
            }
            let y = self.svf.process(v);
            let out_v = (i64::from(y) * i64::from(self.gain_q16.max(0))) >> 17; // half scale headroom
            *sample = out_v.clamp(-i64::from(ONE), i64::from(ONE) - 1) as i16;
        }
        self.inc = target_inc;
        self.gain_q16 = target_gain;
        if seg.is_some() {
            self.pos += n as u32;
        }
        n
    }
}

/// Number of samples a whole phrase takes at `sample_rate_hz`, plus a short tail for the fade.
pub fn phrase_len(phrase: &Phrase, sample_rate_hz: u32) -> usize {
    let body: u64 = phrase
        .segments()
        .iter()
        .map(|s| u64::from(s.dur_ms) * u64::from(sample_rate_hz) / 1000)
        .sum();
    body as usize + BLOCK * 4
}
