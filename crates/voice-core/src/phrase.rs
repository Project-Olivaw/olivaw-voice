//! A droid phrase as plain data: a short list of segments played back to back.
//!
//! Every renderer reads the same [`Phrase`]: the sample renderer (`voice-pcm`) plays every field,
//! the buzzer renderer (`voice-buzzer`) keeps the pitch line and turns the rest into tricks, and
//! the host CLI writes both to WAV. Units are in the field names.

/// Most segments a phrase holds. A long chatter phrase uses about 24.
pub const MAX_SEGMENTS: usize = 32;

/// Oscillator waveform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    /// Pure tone: soft, whistle-like.
    Sine,
    /// Odd harmonics falling fast: a rounder beep.
    Triangle,
    /// Every harmonic: bright and buzzy, the classic synth lead.
    Saw,
    /// Pulse wave with a duty cycle in permille (500 is a square): hollow and nasal when narrow.
    Square {
        /// High time per period, 1 to 999 permille.
        duty_permille: u16,
    },
    /// A new random level every period: pitched noise, the gurgle and the static.
    Noise,
}

/// How the pitch travels from `from_hz` to `to_hz` across a segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glide {
    /// Straight line in hertz.
    Linear,
    /// Straight line in octaves (a constant musical speed): the smooth portamento.
    Exp,
    /// Fast at first, then settles on the target: the "landing" swoop of a droid chirp.
    EaseOut,
    /// Slow at first, then rushes: the rising question.
    EaseIn,
}

/// Low-frequency modulation of the pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LfoShape {
    /// Vibrato: a smooth wobble.
    Sine,
    /// Trill: the pitch jumps between two notes, the droid warble.
    Square,
    /// A new random offset every LFO period: nervous jitter.
    Random,
}

/// Pitch modulation: vibrato, trill or jitter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lfo {
    /// Shape of the modulation.
    pub shape: LfoShape,
    /// Rate in tenths of a hertz (65 is 6.5 Hz).
    pub rate_dhz: u16,
    /// Peak deviation in cents (100 cents is a semitone). 0 turns the LFO off.
    pub depth_cents: u16,
}

impl Lfo {
    /// No modulation.
    pub const OFF: Self = Self {
        shape: LfoShape::Sine,
        rate_dhz: 0,
        depth_cents: 0,
    };
}

/// Ring modulation: the tone multiplied by a sine at a ratio of its own pitch.
/// The result holds the sum and difference frequencies: the metallic, robotic edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ring {
    /// Modulator pitch over the tone pitch, in thousandths. 0 turns ring modulation off.
    pub ratio_milli: u16,
    /// Wet share in percent: 0 dry, 100 pure ring modulation.
    pub depth_pct: u8,
}

impl Ring {
    /// No ring modulation.
    pub const OFF: Self = Self {
        ratio_milli: 0,
        depth_pct: 0,
    };
}

/// A second oscillator mixed with the first ("several waveforms at once").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    /// Waveform of the second oscillator.
    pub wave: Wave,
    /// Its pitch over the main pitch, in thousandths (2000 is an octave up, 1005 a slight detune).
    pub ratio_milli: u16,
    /// Its share of the mix in percent. 0 turns it off.
    pub mix_pct: u8,
}

impl Layer {
    /// No second oscillator.
    pub const OFF: Self = Self {
        wave: Wave::Sine,
        ratio_milli: 1000,
        mix_pct: 0,
    };
}

/// Resonant low-pass filter with a cutoff sweep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Filter {
    /// Cutoff at the start of the segment. 0 bypasses the filter.
    pub from_hz: u16,
    /// Cutoff at the end of the segment.
    pub to_hz: u16,
    /// Resonance 0 to 90 percent: higher rings at the cutoff (the "wah" of a sweep).
    pub resonance_pct: u8,
}

impl Filter {
    /// Filter bypassed.
    pub const OFF: Self = Self {
        from_hz: 0,
        to_hz: 0,
        resonance_pct: 0,
    };
}

/// One gesture of a phrase: a tone (possibly gliding) or a rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Length in milliseconds.
    pub dur_ms: u16,
    /// Pitch at the start. 0 makes the segment a rest.
    pub from_hz: u16,
    /// Pitch at the end.
    pub to_hz: u16,
    /// Path between the two pitches.
    pub glide: Glide,
    /// Main oscillator waveform.
    pub wave: Wave,
    /// Second oscillator.
    pub layer: Layer,
    /// Ring modulation.
    pub ring: Ring,
    /// Vibrato, trill or jitter.
    pub lfo: Lfo,
    /// Resonant low-pass sweep.
    pub filter: Filter,
    /// Loudness 0 to 100 percent.
    pub level_pct: u8,
    /// Fade-in time. 0 continues from the previous segment without a dip (legato).
    pub attack_ms: u8,
    /// Fade-out time. 0 runs straight into the next segment (legato).
    pub release_ms: u8,
}

impl Segment {
    /// A plain tone with short fades and nothing else: the starting point of every builder.
    pub const fn tone(dur_ms: u16, from_hz: u16, to_hz: u16, wave: Wave) -> Self {
        Self {
            dur_ms,
            from_hz,
            to_hz,
            glide: Glide::Exp,
            wave,
            layer: Layer::OFF,
            ring: Ring::OFF,
            lfo: Lfo::OFF,
            filter: Filter::OFF,
            level_pct: 80,
            attack_ms: 3,
            release_ms: 6,
        }
    }

    /// Silence.
    pub const fn rest(dur_ms: u16) -> Self {
        let mut s = Self::tone(dur_ms, 0, 0, Wave::Sine);
        s.level_pct = 0;
        s
    }

    /// Whether the segment is silent.
    pub const fn is_rest(&self) -> bool {
        self.from_hz == 0 || self.level_pct == 0
    }
}

/// Error when a phrase is full.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Full;

/// A fixed-capacity list of segments. No allocation: it lives on the stack or in a static.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    segments: [Segment; MAX_SEGMENTS],
    len: u8,
}

impl Default for Phrase {
    fn default() -> Self {
        Self::new()
    }
}

impl Phrase {
    /// An empty phrase.
    pub const fn new() -> Self {
        Self {
            segments: [Segment::rest(0); MAX_SEGMENTS],
            len: 0,
        }
    }

    /// Appends a segment.
    ///
    /// # Errors
    /// [`Full`] when the phrase already holds [`MAX_SEGMENTS`].
    pub fn push(&mut self, segment: Segment) -> Result<(), Full> {
        let i = usize::from(self.len);
        if i >= MAX_SEGMENTS {
            return Err(Full);
        }
        self.segments[i] = segment;
        self.len += 1;
        Ok(())
    }

    /// The segments, in order.
    pub fn segments(&self) -> &[Segment] {
        &self.segments[..usize::from(self.len)]
    }

    /// The segments, mutable (the generator bends them after building).
    pub fn segments_mut(&mut self) -> &mut [Segment] {
        &mut self.segments[..usize::from(self.len)]
    }

    /// Number of segments.
    pub fn len(&self) -> usize {
        usize::from(self.len)
    }

    /// Whether the phrase has no segments.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Room left.
    pub fn remaining(&self) -> usize {
        MAX_SEGMENTS - self.len()
    }

    /// Total length in milliseconds.
    pub fn duration_ms(&self) -> u32 {
        self.segments().iter().map(|s| u32::from(s.dur_ms)).sum()
    }

    /// A 32-bit fingerprint of the content (FNV-1a over the fields), to tell phrases apart.
    pub fn fingerprint(&self) -> u32 {
        let mut h: u32 = 0x811c_9dc5;
        let mut eat = |v: u32| {
            for b in v.to_le_bytes() {
                h ^= u32::from(b);
                h = h.wrapping_mul(0x0100_0193);
            }
        };
        for s in self.segments() {
            eat(u32::from(s.dur_ms) | u32::from(s.from_hz) << 16);
            eat(u32::from(s.to_hz) | u32::from(s.lfo.depth_cents) << 16);
            eat(u32::from(s.ring.ratio_milli) | u32::from(s.lfo.rate_dhz) << 16);
            eat(u32::from(s.level_pct) | u32::from(s.filter.from_hz) << 8);
        }
        h
    }
}
