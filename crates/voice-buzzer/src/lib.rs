//! # voice-buzzer: a droid phrase on one square wave
//!
//! A passive buzzer plays one square wave at a time, louder near its own resonance. It cannot
//! mix, filter or ring-modulate. What it can do is change pitch quickly, and pitch movement is
//! most of what makes a sound read as a droid. So the [`Player`] follows the phrase's pitch line
//! (from `voice_core::pitch`, the same function the amplifier path uses) every few milliseconds
//! and turns the rest into tricks:
//!
//! * ring modulation becomes a fast alternation between the sum and difference frequencies,
//! * a second oscillator becomes an arpeggio between the two pitches,
//! * noise becomes random pitch jitter,
//! * waveform, filter and loudness become the duty cycle (narrower is thinner and quieter).
//!
//! The output is a list of [`Step`]s for a PWM peripheral (the ESP32 LEDC in `voice-esp`).

#![cfg_attr(not(test), no_std)]

mod player;

pub use player::{Player, Profile, Step, merged};
