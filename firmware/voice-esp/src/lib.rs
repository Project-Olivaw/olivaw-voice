//! # voice-esp: the droid voice on an ESP32
//!
//! Three back ends, one per way of making sound, each an `async fn` the firmware wraps in its own
//! Embassy task:
//!
//! * [`buzzer::run`]: a passive buzzer on any GPIO through the LEDC, one step every 4 ms;
//! * [`pcm::run`]: the full synth into a PAM8403, as a 1-bit stream on an I2S data pin with DMA;
//! * [`clip::run`]: a DFPlayer Mini / MP3-TF-16P over a UART, playing clips from its card.
//!
//! The robot talks to them through one [`VoiceLink`] in a `static`: it posts a request and moves
//! on. Nothing here waits for the robot, and the robot never waits for the voice. With nothing
//! wired, every back end runs into thin air and the robot behaves exactly as before.

#![no_std]

pub mod buzzer;
pub mod clip;
pub mod link;
pub mod pcm;

pub use link::VoiceLink;
