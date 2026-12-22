//! The bench program: every mood in turn, then chatter, with a fake wheel speed bending the pitch
//! and the BOOT button standing in for the IMU's fall detector. This is also the pattern a robot
//! follows: a director in the control loop, requests posted to a link, never awaited.

use crate::outputs::{links, say};
use embassy_time::{Duration, Instant, Ticker};
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::peripherals::GPIO0;
use esp_println::println;
use voice_core::{Director, Event, Mood, Telemetry};

/// Pause between two moods of the tour.
const GAP_MS: u32 = 900;

/// Runs forever.
pub async fn run(boot_pin: GPIO0<'static>) -> ! {
    let button = Input::new(boot_pin, InputConfig::default().with_pull(Pull::Up));
    let start = Instant::now();
    let mut director = Director::new(0x0b1a_7a00);
    director.set_chatter_gap(2_000, 5_000);
    let mut tour = 0usize;
    let mut next_ms = 500u32;
    let mut was_down = false;
    let mut report_ms = 10_000u32;
    let mut ticker = Ticker::every(Duration::from_millis(20));
    loop {
        ticker.next().await;
        let now = start.elapsed().as_millis() as u32;
        // A fake wheel speed: a slow sine, full speed every 12 s.
        let phase = f32::from((now % 12_000) as u16) / 12_000.0 * core::f32::consts::TAU;
        let speed = (approx_sin(phase) * 1000.0) as i16;
        let telemetry = Telemetry {
            speed_permille: speed,
            ..Telemetry::NEUTRAL
        };
        for l in links() {
            l.set_bend(telemetry.live_pitch_permille());
        }
        let down = button.is_low();
        if down
            && !was_down
            && let Some(req) = director.on_event(now, Event::Fall, &telemetry)
        {
            println!("fall! ({} ms)", req.phrase.duration_ms());
            say(&req);
            next_ms = now + req.phrase.duration_ms() + GAP_MS;
        }
        was_down = down;
        if now >= next_ms {
            director.finished();
            let req = if tour < Mood::ALL.len() {
                let mood = Mood::ALL[tour];
                tour += 1;
                director.say(now, mood, &Telemetry::NEUTRAL)
            } else {
                director.poll(now, &telemetry)
            };
            if let Some(req) = req {
                println!(
                    "say {} (seed {:#010x}, {} ms)",
                    req.mood.slug(),
                    req.seed,
                    req.phrase.duration_ms()
                );
                say(&req);
                next_ms = now + req.phrase.duration_ms() + GAP_MS;
            }
        }
        if now >= report_ms {
            report_ms = now + 10_000;
            for l in links() {
                println!("# longest voice wake-up so far: {} us", l.worst_us());
            }
        }
    }
}

/// Sine without pulling a float library into the binary: a parabola is plenty for a fake speed.
fn approx_sin(x: f32) -> f32 {
    let pi = core::f32::consts::PI;
    let x = if x > pi { x - core::f32::consts::TAU } else { x };
    4.0 / pi * x - 4.0 / (pi * pi) * x * if x < 0.0 { -x } else { x }
}
