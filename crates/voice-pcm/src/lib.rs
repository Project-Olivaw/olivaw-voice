//! # voice-pcm: droid phrases as samples
//!
//! The rich path, for the PAM8403 amplifier and a speaker: up to three oscillators per segment
//! (main, layer, ring modulator), a resonant filter sweep, envelopes and a live pitch bend, all
//! in fixed point per sample ([`Renderer`]). [`onebit`] turns the samples into a 1-bit stream an
//! I2S data pin sends through an RC filter. The host CLI uses the same renderer to write the WAV
//! files, so what is heard on the Mac is what the robot plays.

#![cfg_attr(not(test), no_std)]

pub mod onebit;
pub mod osc;
pub mod render;
pub mod svf;

pub use render::{Renderer, phrase_len};
