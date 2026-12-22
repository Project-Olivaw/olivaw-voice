//! # voice-dfplayer: the clip path (DFPlayer Mini and the MP3-TF-16P clone)
//!
//! The module plays MP3 or WAV files from a microSD card on its own and drives a small speaker
//! directly (or a PAM8403 from its DAC pins). The robot only sends 10-byte commands over a
//! 9600-baud UART. This crate builds and parses those frames ([`frame`]) and spaces the commands
//! so the module is never flooded ([`Driver`]), without touching hardware: the firmware writes
//! the bytes and reads the BUSY pin.
//!
//! Card layout (written by `olivaw-voice sd`): one folder per mood, `01/` to `13/` in
//! `voice_core::Mood` order, files `001.mp3` to `NNN.mp3` inside. See [`bank`].

#![cfg_attr(not(test), no_std)]

pub mod bank;
mod driver;
pub mod frame;

pub use driver::Driver;
pub use frame::{Command, Reply, ReplyParser};
