//! # voice-core: the Olivaw droid voice as data
//!
//! A droid "word" is a gesture more than a timbre: fast pitch glides that land, trills, a metallic
//! ring-modulated edge, filter sweeps. This crate describes those gestures as plain data
//! ([`Phrase`]), generates them per [`Mood`] from a seed ([`generate`]), bends them with what the
//! robot is doing ([`Telemetry`]), and decides what to say when ([`Director`]).
//!
//! It knows nothing about speakers: `voice-pcm` renders samples for the amplifier,
//! `voice-buzzer` reduces the same phrase to one square wave, `voice-dfplayer` plays pre-rendered
//! clips. `no_std`, no allocation, no unsafe code.
//!
//! The sounds are original: built from these generic gestures, not from any film recording.

#![cfg_attr(not(test), no_std)]

pub mod director;
pub mod generator;
pub mod mood;
pub mod phrase;
pub mod pitch;
pub mod rng;
pub mod telemetry;

pub use director::{Director, Event, Request};
pub use generator::generate;
pub use mood::Mood;
pub use phrase::{Filter, Glide, Layer, Lfo, LfoShape, Phrase, Ring, Segment, Wave};
pub use telemetry::{Bend, Telemetry};
