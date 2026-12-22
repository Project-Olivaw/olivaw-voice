use super::*;
use crate::phrase::MAX_SEGMENTS;
use crate::pitch;

fn rising(p: &Phrase) -> f32 {
    // Pitch at the end of the last tone over the pitch at the start of the first tone.
    let tones: Vec<_> = p.segments().iter().filter(|s| !s.is_rest()).collect();
    let first = tones.first().map_or(1.0, |s| f32::from(s.from_hz));
    let last = tones.last().map_or(1.0, |s| f32::from(s.to_hz));
    last / first
}

#[test]
fn every_mood_fits_and_has_a_sensible_length_for_many_seeds() {
    for mood in Mood::ALL {
        for seed in 0..300 {
            let b = build(mood, seed, &Telemetry::NEUTRAL);
            assert_eq!(b.dropped, 0, "{mood:?} seed {seed} overflowed");
            assert!(b.phrase.len() <= MAX_SEGMENTS);
            let ms = b.phrase.duration_ms();
            assert!((250..=3000).contains(&ms), "{mood:?} seed {seed}: {ms} ms");
            for s in b.phrase.segments().iter().filter(|s| !s.is_rest()) {
                assert!((80..=7500).contains(&s.from_hz) && (80..=7500).contains(&s.to_hz));
            }
        }
    }
}

#[test]
fn same_inputs_same_phrase() {
    for mood in Mood::ALL {
        assert_eq!(
            generate(mood, 42, &Telemetry::NEUTRAL),
            generate(mood, 42, &Telemetry::NEUTRAL)
        );
    }
}

#[test]
fn chatter_never_repeats_over_a_thousand_utterances() {
    let mut seen: Vec<u32> = (0..1000)
        .map(|s| generate(Mood::Chatter, s, &Telemetry::NEUTRAL).fingerprint())
        .collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 1000);
}

#[test]
fn moods_keep_their_direction() {
    for seed in 0..50 {
        let t = Telemetry::NEUTRAL;
        assert!(rising(&generate(Mood::Happy, seed, &t)) > 1.3, "happy rises");
        let q = generate(Mood::Curious, seed, &t);
        let last = q
            .segments()
            .iter()
            .rev()
            .find(|s| !s.is_rest())
            .map_or(0.0, |s| f32::from(s.to_hz) / f32::from(s.from_hz));
        assert!(last > 1.7, "a question ends on a long rise");
        assert!(rising(&generate(Mood::Boot, seed, &t)) > 2.0, "boot climbs");
        assert!(rising(&generate(Mood::Negative, seed, &t)) < 0.8, "sad falls");
        assert!(
            rising(&generate(Mood::Shutdown, seed, &t)) < 0.3,
            "shutdown sighs down"
        );
        assert!(
            rising(&generate(Mood::LowBattery, seed, &t)) < 0.8,
            "tired droops"
        );
    }
}

#[test]
fn fall_has_the_shriek_and_the_metallic_scream() {
    let p = generate(Mood::Fall, 3, &Telemetry::NEUTRAL);
    let peak = p
        .segments()
        .iter()
        .map(|s| s.from_hz.max(s.to_hz))
        .max()
        .unwrap_or(0);
    assert!(peak >= 3000);
    assert!(p.segments().iter().any(|s| s.ring.depth_pct >= 60));
}

#[test]
fn obstacle_gets_busier_and_higher_as_it_comes_closer() {
    let far = Telemetry {
        distance_mm: 950,
        ..Telemetry::NEUTRAL
    };
    let near = Telemetry {
        distance_mm: 80,
        ..Telemetry::NEUTRAL
    };
    let count = |t: &Telemetry| {
        generate(Mood::Obstacle, 9, t)
            .segments()
            .iter()
            .filter(|s| !s.is_rest())
            .count()
    };
    assert!(count(&near) > count(&far));
}

#[test]
fn speed_raises_the_pitch_and_shortens_the_phrase() {
    let still = generate(Mood::Chatter, 5, &Telemetry::NEUTRAL);
    let fast = generate(
        Mood::Chatter,
        5,
        &Telemetry {
            speed_permille: 1000,
            ..Telemetry::NEUTRAL
        },
    );
    assert!(fast.duration_ms() < still.duration_ms());
    let f = |p: &Phrase| {
        p.segments()
            .iter()
            .find(|s| !s.is_rest())
            .map_or(0, |s| s.from_hz)
    };
    assert!(f(&fast) > f(&still));
}

#[test]
fn tilt_adds_a_wobble() {
    let tilted = generate(
        Mood::Happy,
        1,
        &Telemetry {
            tilt_cdeg: 2500,
            ..Telemetry::NEUTRAL
        },
    );
    assert!(
        tilted
            .segments()
            .iter()
            .filter(|s| !s.is_rest())
            .all(|s| s.lfo.depth_cents >= 50)
    );
}

#[test]
fn rendered_pitch_never_leaves_the_audible_band() {
    for mood in Mood::ALL {
        let p = generate(mood, 11, &Telemetry::NEUTRAL);
        for (i, s) in p.segments().iter().enumerate() {
            let salt = pitch::salt(s, i);
            for k in 0..=20 {
                let t = f32::from(s.dur_ms) * k as f32 / 20.0;
                let f = pitch::pitch_hz(s, t, salt);
                assert!(f == 0.0 || (60.0..=12_000.0).contains(&f), "{mood:?} {f}");
            }
        }
    }
}
