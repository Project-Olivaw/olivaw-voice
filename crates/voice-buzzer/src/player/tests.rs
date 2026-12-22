use super::*;
use voice_core::{Glide, Mood, Ring, Telemetry, generate};

fn all(p: &Phrase) -> Vec<Step> {
    let mut pl = Player::new(Profile::DEFAULT);
    pl.play(p);
    core::iter::from_fn(|| pl.next_step()).collect()
}

fn one(s: Segment) -> Phrase {
    let mut p = Phrase::new();
    p.push(s).ok();
    p
}

#[test]
fn steps_last_exactly_as_long_as_the_phrase() {
    for mood in Mood::ALL {
        let p = generate(mood, 4, &Telemetry::NEUTRAL);
        let us: u64 = all(&p).iter().map(|s| u64::from(s.dur_us)).sum();
        assert_eq!(us, u64::from(p.duration_ms()) * 1000, "{mood:?}");
    }
}

#[test]
fn a_glide_climbs_step_by_step() {
    let mut s = Segment::tone(200, 500, 2000, Wave::Sine);
    s.glide = Glide::Exp;
    let hz: Vec<u16> = all(&one(s)).iter().filter(|s| s.hz > 0).map(|s| s.hz).collect();
    assert!(hz.windows(2).all(|w| w[1] >= w[0]));
    assert!(hz[0] < 560 && *hz.last().unwrap_or(&0) > 1900);
}

#[test]
fn ring_modulation_becomes_sum_and_difference() {
    let mut s = Segment::tone(100, 1000, 1000, Wave::Sine);
    s.ring = Ring {
        ratio_milli: 1414,
        depth_pct: 80,
    };
    let hz: Vec<u16> = all(&one(s)).iter().filter(|s| s.hz > 0).map(|s| s.hz).collect();
    assert!(hz.iter().any(|f| (2380..=2450).contains(f)), "sum band");
    assert!(hz.iter().any(|f| (400..=430).contains(f)), "difference band");
}

#[test]
fn rests_and_fades_are_silent_and_duty_never_passes_half() {
    let p = generate(Mood::Chatter, 2, &Telemetry::NEUTRAL);
    let steps = all(&p);
    assert!(steps.iter().any(|s| s.hz == 0));
    assert!(steps.iter().all(|s| s.duty_permille <= 500));
    assert!(
        steps
            .iter()
            .filter(|s| s.hz > 0)
            .all(|s| (150..=7000).contains(&s.hz))
    );
}

#[test]
fn bend_raises_the_pitch() {
    let s = Segment::tone(40, 1000, 1000, Wave::Sine);
    let mut pl = Player::new(Profile::DEFAULT);
    pl.set_bend(1500);
    pl.play(&one(s));
    pl.next_step();
    assert_eq!(pl.next_step().map(|s| s.hz), Some(1500));
}

#[test]
fn merging_keeps_the_total_and_joins_equal_neighbours() {
    let flat = one(Segment::tone(100, 1000, 1000, Wave::Sine));
    let raw = all(&flat);
    let mut pl = Player::new(Profile::DEFAULT);
    pl.play(&flat);
    let m: Vec<Step> = merged(core::iter::from_fn(|| pl.next_step())).collect();
    assert!(m.len() < raw.len());
    let t = |v: &[Step]| v.iter().map(|s| s.dur_us).sum::<u32>();
    assert_eq!(t(&m), t(&raw));
}

#[test]
fn too_high_notes_fold_down_an_octave() {
    let s = Segment::tone(20, 7500, 7500, Wave::Sine);
    let hz: Vec<u16> = all(&one(s)).iter().filter(|s| s.hz > 0).map(|s| s.hz).collect();
    assert!(hz.iter().all(|f| *f == 3750));
}
