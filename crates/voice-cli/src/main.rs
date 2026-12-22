//! `olivaw-voice`: renders the droid sound bank on the Mac, so it can be heard before anything
//! is flashed.
//!
//! ```text
//! olivaw-voice bank [DIR]                  canonical clips, demos and README (default: sounds)
//! olivaw-voice sd DIR                      every card variant as WAV (scripts/sd.sh makes MP3s)
//! olivaw-voice say MOOD [SEED] [OPTIONS]   one phrase to a WAV file
//!     --buzzer  --speed N  --tilt CDEG  --distance MM  --battery N  -o FILE
//! olivaw-voice describe MOOD [SEED]        print the phrase's segments
//! ```

mod bank;
mod render;
mod wav;

use std::path::PathBuf;
use std::process::ExitCode;
use voice_core::{Mood, Telemetry, generate};

fn usage() -> ExitCode {
    eprintln!(
        "usage: olivaw-voice bank [DIR] | sd DIR | say MOOD [SEED] [--buzzer] [--speed N] [--tilt CDEG] [--distance MM] [--battery N] [-o FILE] | describe MOOD [SEED]"
    );
    eprintln!(
        "moods: {}",
        Mood::ALL.iter().map(|m| m.slug()).collect::<Vec<_>>().join(", ")
    );
    ExitCode::from(2)
}

struct Say {
    mood: Mood,
    seed: u32,
    buzzer: bool,
    telemetry: Telemetry,
    out: PathBuf,
}

fn parse_say(args: &[String]) -> Option<Say> {
    let mood = Mood::from_slug(args.first()?)?;
    let mut s = Say {
        mood,
        seed: 0,
        buzzer: false,
        telemetry: Telemetry::NEUTRAL,
        out: PathBuf::new(),
    };
    let mut i = 1;
    if let Some(seed) = args.get(1).and_then(|a| a.parse().ok()) {
        s.seed = seed;
        i = 2;
    }
    while i < args.len() {
        let val = args.get(i + 1);
        match args[i].as_str() {
            "--buzzer" => {
                s.buzzer = true;
                i += 1;
                continue;
            }
            "--speed" => s.telemetry.speed_permille = val?.parse().ok()?,
            "--tilt" => s.telemetry.tilt_cdeg = val?.parse().ok()?,
            "--distance" => s.telemetry.distance_mm = val?.parse().ok()?,
            "--battery" => s.telemetry.battery_permille = val?.parse().ok()?,
            "-o" => s.out = PathBuf::from(val?),
            _ => return None,
        }
        i += 2;
    }
    if s.out.as_os_str().is_empty() {
        let kind = if s.buzzer { "buzzer" } else { "amp" };
        s.out = PathBuf::from(format!("{}-{}-{kind}.wav", s.mood.slug(), s.seed));
    }
    Some(s)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("bank") => {
            let dir = PathBuf::from(args.get(1).map_or("sounds", String::as_str));
            bank::write_bank(&dir).map(|n| println!("bank: {n} clips in {}", dir.display()))
        }
        Some("sd") => {
            let Some(dir) = args.get(1) else { return usage() };
            bank::write_sd(&PathBuf::from(dir)).map(|n| println!("sd: {n} files in {dir}"))
        }
        Some("say") => {
            let Some(s) = parse_say(&args[1..]) else {
                return usage();
            };
            let p = generate(s.mood, s.seed, &s.telemetry);
            let x = if s.buzzer {
                render::buzzer(&p, &render::still)
            } else {
                render::hifi(&p, &render::still)
            };
            wav::write(&s.out, render::FS, &x)
                .map(|()| println!("{} ({} ms)", s.out.display(), p.duration_ms()))
        }
        Some("describe") => {
            let Some(mood) = args.get(1).and_then(|a| Mood::from_slug(a)) else {
                return usage();
            };
            let seed = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
            for (i, seg) in generate(mood, seed, &Telemetry::NEUTRAL)
                .segments()
                .iter()
                .enumerate()
            {
                println!("{i:2} {seg:?}");
            }
            Ok(())
        }
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("olivaw-voice: {e}");
            ExitCode::FAILURE
        }
    }
}
