//! Both renderings of a phrase as sample vectors: the amplifier path and the buzzer path.

use voice_buzzer::{Player, Profile};
use voice_core::{Phrase, Wave};
use voice_pcm::osc::{Osc, increment};
use voice_pcm::{Renderer, phrase_len};

/// Sample rate of every file the CLI writes. The MP3-TF-16P lists 22.05 kHz among its rates.
pub const FS: u32 = 22_050;
/// Volume of the amplifier renders, percent.
pub const VOLUME_PCT: u8 = 90;

/// Amplifier path: the full synth. `bend` gives the live pitch multiplier (permille) at a time
/// in seconds, as the wheels would.
pub fn hifi(p: &Phrase, bend: &dyn Fn(f32) -> u16) -> Vec<i16> {
    let mut r = Renderer::new(FS);
    r.set_volume(VOLUME_PCT);
    r.play(p);
    let mut out = vec![0i16; phrase_len(p, FS)];
    for (i, chunk) in out.chunks_mut(256).enumerate() {
        r.set_bend(bend((i * 256) as f32 / FS as f32));
        r.fill(chunk);
    }
    out
}

/// Buzzer path: the square-wave steps the LEDC would play, band-limited for listening.
pub fn buzzer(p: &Phrase, bend: &dyn Fn(f32) -> u16) -> Vec<i16> {
    let mut pl = Player::new(Profile::DEFAULT);
    pl.play(p);
    let mut osc = Osc::new(1);
    let mut out = Vec::with_capacity(phrase_len(p, FS));
    let mut t_us: u64 = 0;
    loop {
        pl.set_bend(bend(t_us as f32 / 1e6));
        let Some(step) = pl.next_step() else { break };
        let start = (t_us * u64::from(FS) / 1_000_000) as usize;
        t_us += u64::from(step.dur_us);
        let end = (t_us * u64::from(FS) / 1_000_000) as usize;
        let wave = Wave::Square {
            duty_permille: step.duty_permille.max(10),
        };
        let inc = increment(f32::from(step.hz), FS);
        for _ in start..end {
            let v = if step.hz == 0 { 0 } else { osc.next(wave, inc) / 3 };
            out.push(v.clamp(-32_768, 32_767) as i16);
        }
    }
    out.extend(std::iter::repeat_n(0, 64));
    out
}

/// No live bend.
pub fn still(_t: f32) -> u16 {
    1000
}

/// Concatenates renders with silence between them.
pub fn join(parts: &[Vec<i16>], gap_ms: u32) -> Vec<i16> {
    let gap = (FS * gap_ms / 1000) as usize;
    let mut out = Vec::new();
    for p in parts {
        out.extend_from_slice(p);
        out.extend(std::iter::repeat_n(0, gap));
    }
    out
}
