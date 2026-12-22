//! Passive buzzer on the LEDC: each step reprograms a LEDC timer's frequency and the channel's
//! duty, then sleeps until the step ends.
//!
//! Wiring and the transistor stage: docs/02-buzzer.md. The timer and channel numbers are
//! parameters so the buzzer can share the LEDC with servos or motors (use a timer nobody else
//! uses: changing the frequency changes it for every channel on that timer).

use crate::link::VoiceLink;
use embassy_time::{Duration, Instant, Timer};
use esp_hal::gpio::DriveMode;
use esp_hal::gpio::interconnect::PeripheralOutput;
use esp_hal::ledc::channel::{self, ChannelHW, ChannelIFace};
use esp_hal::ledc::timer::{self, TimerIFace};
use esp_hal::ledc::{Ledc, LowSpeed};
use esp_hal::time::Rate;
use voice_buzzer::{Player, Profile, Step};

/// Duty resolution: 10 bits gives 76 Hz to 78 kHz from the 80 MHz APB clock.
const DUTY: timer::config::Duty = timer::config::Duty::Duty10Bit;
const DUTY_MAX: u32 = 1 << 10;

/// Errors from the LEDC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The timer rejected the frequency.
    Timer,
    /// The channel rejected its configuration.
    Channel,
}

/// The buzzer's LEDC channel and the timer it owns.
pub struct LedcBuzzer {
    ledc: &'static Ledc<'static>,
    timer_number: timer::Number,
    channel: channel::Channel<'static, LowSpeed>,
    hz: u16,
}

impl LedcBuzzer {
    /// Sets up `timer_number` and `channel_number` on `pin`, silent.
    ///
    /// `ledc` must have its global slow clock set to the APB clock
    /// (`ledc.set_global_slow_clock(LSGlobalClkSource::APBClk)`) and `timer` must be a handle
    /// for `timer_number` kept in a `static` (the channel holds a reference to it).
    ///
    /// # Errors
    /// [`Error`] if the LEDC refuses the setup.
    pub fn new(
        ledc: &'static Ledc<'static>,
        timer: &'static mut timer::Timer<'static, LowSpeed>,
        timer_number: timer::Number,
        channel_number: channel::Number,
        pin: impl PeripheralOutput<'static>,
    ) -> Result<Self, Error> {
        timer.configure(config(1000)).map_err(|_| Error::Timer)?;
        let timer: &'static timer::Timer<'static, LowSpeed> = timer;
        let mut channel = ledc.channel::<LowSpeed>(channel_number, pin);
        channel
            .configure(channel::config::Config {
                timer,
                duty_pct: 0,
                drive_mode: DriveMode::PushPull,
            })
            .map_err(|_| Error::Channel)?;
        Ok(Self {
            ledc,
            timer_number,
            channel,
            hz: 1000,
        })
    }

    /// Plays one step's tone (or silence).
    pub fn apply(&mut self, step: Step) {
        if step.hz == 0 || step.duty_permille == 0 {
            self.silence();
            return;
        }
        if step.hz != self.hz {
            // A fresh handle for the same hardware timer: reprogramming it does not disturb the
            // channel, which only reads the duty resolution from its own handle.
            let mut t = self.ledc.timer::<LowSpeed>(self.timer_number);
            if t.configure(config(step.hz)).is_ok() {
                self.hz = step.hz;
            }
        }
        self.channel
            .set_duty_hw(u32::from(step.duty_permille.min(500)) * DUTY_MAX / 1000);
    }

    /// Output low: no sound, no current through the coil.
    pub fn silence(&mut self) {
        self.channel.set_duty_hw(0);
    }
}

fn config(hz: u16) -> timer::config::Config<timer::LSClockSource> {
    timer::config::Config {
        duty: DUTY,
        clock_source: timer::LSClockSource::APBClk,
        frequency: Rate::from_hz(u32::from(hz.max(80))),
    }
}

/// The buzzer task: waits for a request, plays it step by step, checks for a newer request or a
/// stop between steps. Each wake-up does a few register writes (microseconds).
pub async fn run(mut out: LedcBuzzer, link: &'static VoiceLink, profile: Profile) -> ! {
    let mut player = Player::new(profile);
    out.silence();
    loop {
        if let Some(req) = link.take() {
            player.play(&req.phrase);
        }
        if link.take_stop() || !link.enabled() {
            player.stop();
        }
        player.set_bend(link.bend());
        let woke = Instant::now();
        match player.next_step() {
            Some(step) => {
                link.set_busy(true);
                out.apply(step);
                link.record_us(woke.elapsed().as_micros() as u32);
                Timer::at(woke + Duration::from_micros(u64::from(step.dur_us))).await;
            }
            None => {
                // Idle: sleep until the robot says something. No polling, no wake-ups.
                out.silence();
                link.set_busy(false);
                let req = link.wait().await;
                player.play(&req.phrase);
            }
        }
    }
}
