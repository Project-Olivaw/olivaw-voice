//! Listening checks a program can do: the glide goes where the phrase says, ring modulation puts
//! energy at the sum and difference frequencies, and nothing clicks.

use voice_core::{Glide, Mood, Phrase, Ring, Segment, Telemetry, Wave, generate};
use voice_pcm::{Renderer, phrase_len};

const FS: u32 = 22_050;

fn render(p: &Phrase) -> Vec<i16> {
    let mut r = Renderer::new(FS);
    r.set_volume(100);
    r.play(p);
    let mut out = vec![0i16; phrase_len(p, FS)];
    r.fill(&mut out);
    out
}

fn one(seg: Segment) -> Phrase {
    let mut p = Phrase::new();
    p.push(seg).ok();
    p
}

/// Energy at `hz` over a window (Goertzel).
fn power(x: &[i16], hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / f64::from(FS);
    let c = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0, 0.0);
    for &v in x {
        let s = f64::from(v) + c * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    (s1 * s1 + s2 * s2 - c * s1 * s2) / (x.len() as f64).powi(2)
}

/// Frequency from zero crossings over a window.
fn zc_hz(x: &[i16]) -> f64 {
    let crossings = x.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
    crossings as f64 * f64::from(FS) / x.len() as f64
}

#[test]
fn a_glide_moves_from_its_start_to_its_end() {
    let mut s = Segment::tone(400, 500, 2000, Wave::Sine);
    s.glide = Glide::Exp;
    let x = render(&one(s));
    let win = (FS / 20) as usize; // 50 ms
    let start = zc_hz(&x[win / 2..win / 2 + win]);
    let mid = zc_hz(&x[x.len() / 2 - win / 2..x.len() / 2 + win / 2]);
    let tone_end = (FS as usize) * 400 / 1000;
    let end = zc_hz(&x[tone_end - win - 300..tone_end - 300]);
    assert!(start < 700.0, "start {start}");
    assert!(
        (mid - 1000.0).abs() < 120.0,
        "an exponential glide is one octave up at half time: {mid}"
    );
    assert!(end > 1600.0, "end {end}");
}

#[test]
fn ring_modulation_puts_energy_at_sum_and_difference() {
    let mut s = Segment::tone(500, 1000, 1000, Wave::Sine);
    s.ring = Ring {
        ratio_milli: 1414,
        depth_pct: 100,
    };
    s.attack_ms = 20;
    s.release_ms = 20;
    let x = render(&one(s));
    let mid = &x[2000..9000];
    let carrier = power(mid, 1000.0);
    let diff = power(mid, 414.0);
    let sum = power(mid, 2414.0);
    assert!(
        diff > 50.0 * carrier,
        "difference band {diff} vs carrier {carrier}"
    );
    assert!(sum > 50.0 * carrier, "sum band {sum} vs carrier {carrier}");
}

#[test]
fn a_layer_adds_its_octave() {
    let mut s = Segment::tone(300, 800, 800, Wave::Sine);
    s.layer = voice_core::Layer {
        wave: Wave::Sine,
        ratio_milli: 2000,
        mix_pct: 50,
    };
    let x = render(&one(s));
    let mid = &x[1000..5000];
    assert!(power(mid, 1600.0) > 0.3 * power(mid, 800.0));
}

#[test]
fn phrases_start_and_end_silent_and_never_jump() {
    for mood in Mood::ALL {
        let x = render(&generate(mood, 1, &Telemetry::NEUTRAL));
        assert!(x[0].abs() < 300, "{mood:?} starts at {}", x[0]);
        assert!(x[x.len() - 1].abs() < 300, "{mood:?} ends at {}", x[x.len() - 1]);
        let peak = x.iter().map(|v| i32::from(*v).abs()).max().unwrap_or(0);
        assert!(peak > 3000, "{mood:?} is audible: peak {peak}");
        assert!(peak < 32_767, "{mood:?} never clips");
    }
}

#[test]
fn volume_and_bend_act_live() {
    let s = Segment::tone(600, 1000, 1000, Wave::Sine);
    let p = one(s);
    let mut r = Renderer::new(FS);
    r.set_volume(100);
    r.set_bend(2000);
    r.play(&p);
    let mut out = vec![0i16; 6000];
    r.fill(&mut out);
    let f = zc_hz(&out[2000..6000]);
    assert!((f - 2000.0).abs() < 60.0, "bend doubles the pitch: {f}");
    let loud = out[2000..6000]
        .iter()
        .map(|v| i32::from(*v).abs())
        .max()
        .unwrap_or(0);
    r.set_volume(25);
    r.fill(&mut out);
    let soft = out[2000..6000]
        .iter()
        .map(|v| i32::from(*v).abs())
        .max()
        .unwrap_or(0);
    assert!(
        soft * 3 < loud && soft * 5 > loud,
        "quarter volume: {soft} vs {loud}"
    );
}

#[test]
fn fill_reports_how_much_carried_sound_and_then_rests() {
    let p = one(Segment::tone(10, 1000, 1000, Wave::Sine));
    let mut r = Renderer::new(FS);
    r.play(&p);
    let mut out = vec![1i16; 4000];
    let n = r.fill(&mut out);
    assert!(n > 200 && n < 400, "{n}");
    assert!(out[1000..].iter().all(|v| *v == 0));
    assert!(!r.is_playing());
}
