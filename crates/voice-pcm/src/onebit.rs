//! One-bit audio for the I2S data line: each sample becomes 128 bits whose share of ones is the
//! sample's level, spread evenly, with the rounding error carried to the next sample.
//!
//! Why: an I2S peripheral with DMA clocks the bits out by itself, so the CPU never touches a
//! sample at the sample rate, and the data pin plus an RC low-pass is a DAC on any GPIO. It works
//! the same on the ESP32 and the ESP32-S2 and on both esp-hal lines the robots use (the hardware
//! PDM mode of the classic ESP32 needs esp-hal 1.2 and does not exist on the S2).
//!
//! 128 bits per sample at 16 kHz is a 2.048 MHz bit stream: run I2S at 64 kHz, 16-bit stereo.
//! 129 levels (7 bits) with error feedback: coarse by hi-fi standards, plenty for a droid.

/// Bits sent per audio sample.
pub const BITS_PER_SAMPLE: usize = 128;
/// Bytes written per audio sample.
pub const BYTES_PER_SAMPLE: usize = BITS_PER_SAMPLE / 8;
/// I2S frame rate (16-bit stereo, 32 bits per frame) for a given audio sample rate.
pub const fn i2s_rate_hz(audio_rate_hz: u32) -> u32 {
    audio_rate_hz * (BITS_PER_SAMPLE as u32 / 32)
}

const LEVELS: usize = BITS_PER_SAMPLE + 1;

const fn pattern(ones: usize) -> [u32; 4] {
    // Bresenham: bit i is set when floor((i+1)*n/128) steps past floor(i*n/128).
    let mut w = [0u32; 4];
    let mut i = 0;
    while i < BITS_PER_SAMPLE {
        if (i + 1) * ones / BITS_PER_SAMPLE > i * ones / BITS_PER_SAMPLE {
            w[i / 32] |= 1 << (31 - (i % 32));
        }
        i += 1;
    }
    w
}

const fn table() -> [[u32; 4]; LEVELS] {
    let mut t = [[0u32; 4]; LEVELS];
    let mut n = 0;
    while n < LEVELS {
        t[n] = pattern(n);
        n += 1;
    }
    t
}

static PATTERNS: [[u32; 4]; LEVELS] = table();

/// Encoder state: the rounding error carried between samples.
#[derive(Clone, Copy, Debug, Default)]
pub struct Encoder {
    err: i32,
}

impl Encoder {
    /// A fresh encoder.
    pub const fn new() -> Self {
        Self { err: 0 }
    }

    /// Number of ones for `sample`, updating the carried error.
    pub fn level(&mut self, sample: i16) -> usize {
        // Exact level in 1/65536 of a bit: (sample + 32768) * 128 / 65536 bits.
        let want = (i32::from(sample) + 32_768) * BITS_PER_SAMPLE as i32 + self.err;
        let n = ((want + 32_768) >> 16).clamp(0, BITS_PER_SAMPLE as i32);
        self.err = (want - (n << 16)).clamp(-(1 << 16), 1 << 16);
        n as usize
    }

    /// Encodes one sample as four words.
    pub fn word4(&mut self, sample: i16) -> [u32; 4] {
        PATTERNS[self.level(sample)]
    }

    /// Encodes samples into `out` (16 bytes each, little-endian words, as the DMA reads them).
    /// Returns the bytes written; stops early when `out` is full.
    pub fn encode(&mut self, samples: &[i16], out: &mut [u8]) -> usize {
        let mut written = 0;
        let (chunks, _) = out.as_chunks_mut::<BYTES_PER_SAMPLE>();
        for (s, chunk) in samples.iter().zip(chunks.iter_mut()) {
            let (words, _) = chunk.as_chunks_mut::<4>();
            for (w, b) in self.word4(*s).iter().zip(words.iter_mut()) {
                *b = w.to_le_bytes();
            }
            written += BYTES_PER_SAMPLE;
        }
        written
    }
}

/// The soft start: sample `i` of `n` rising from the bottom rail to mid-level, so the amplifier's
/// input capacitor charges slowly instead of popping when the stream starts.
pub fn warmup_sample(i: usize, n: usize) -> i16 {
    if n == 0 || i >= n {
        return 0;
    }
    (-32_768 + (32_768 * i / n) as i32) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ones(w: [u32; 4]) -> usize {
        w.iter().map(|x| x.count_ones() as usize).sum()
    }

    #[test]
    fn patterns_hold_exactly_their_level() {
        for (n, p) in PATTERNS.iter().enumerate() {
            assert_eq!(ones(*p), n);
        }
    }

    #[test]
    fn mid_level_alternates_so_the_carrier_is_far_above_audio() {
        assert_eq!(PATTERNS[64], [0x5555_5555; 4]);
        let mut e = Encoder::new();
        assert_eq!(e.level(0), 64);
    }

    #[test]
    fn rails_are_all_zeros_and_all_ones() {
        let mut e = Encoder::new();
        assert_eq!(e.word4(i16::MIN), [0; 4]);
        let mut e = Encoder::new();
        assert_eq!(e.word4(i16::MAX), [u32::MAX; 4]);
    }

    #[test]
    fn error_feedback_keeps_the_average_exact() {
        // A level between two steps: the long-run density must match, not round to one step.
        let mut e = Encoder::new();
        let s: i16 = 100; // 64.39 ones per sample
        let total: usize = (0..10_000).map(|_| e.level(s)).sum();
        let exact = (f64::from(s) + 32_768.0) * 128.0 / 65_536.0 * 10_000.0;
        assert!((total as f64 - exact).abs() <= 1.0);
    }

    #[test]
    fn a_sine_survives_encoding() {
        let mut e = Encoder::new();
        let mut worst = 0.0f64;
        for i in 0..1600 {
            let x = libm::sin(2.0 * core::f64::consts::PI * 1000.0 * f64::from(i) / 16_000.0) * 30_000.0;
            let n = e.level(x as i16);
            let back = n as f64 / 128.0 * 65_536.0 - 32_768.0;
            worst = worst.max((back - x).abs());
        }
        assert!(worst <= 65_536.0 / 128.0, "one level at most, got {worst}");
    }

    #[test]
    fn encode_writes_sixteen_bytes_per_sample() {
        let mut e = Encoder::new();
        let mut buf = [0u8; 40];
        assert_eq!(e.encode(&[0, 0, 0], &mut buf), 32); // only two fit
        assert_eq!(&buf[..4], &0x5555_5555u32.to_le_bytes());
    }

    #[test]
    fn warmup_rises_from_the_bottom_to_the_middle() {
        assert_eq!(warmup_sample(0, 100), -32_768);
        assert!(warmup_sample(50, 100) > -17_000 && warmup_sample(50, 100) < -16_000);
        assert_eq!(warmup_sample(100, 100), 0);
    }
}
