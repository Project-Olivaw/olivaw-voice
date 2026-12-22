//! The amplifier path: the full synth rendered on the chip and sent as a 1-bit stream on an I2S
//! data pin, which an RC low-pass turns into the PAM8403's input (docs/03-amplifier.md).
//!
//! Timing: the I2S peripheral and its DMA clock every bit out by themselves. The CPU only refills
//! the DMA ring, one chunk of [`CHUNK`] samples (8 ms of sound) per wake-up, so the work per
//! wake-up has a fixed ceiling, measured and published in [`VoiceLink::worst_us`]. If the task is
//! ever late, the ring runs dry and the stream restarts: a glitch in the sound, never a delay in
//! the robot.

use crate::link::VoiceLink;
use embassy_time::Instant;
use esp_hal::Async;
use esp_hal::dma::DmaTxStreamBuf;
use esp_hal::i2s::master::I2sTx;
use voice_pcm::Renderer;
use voice_pcm::onebit::{BYTES_PER_SAMPLE, Encoder, warmup_sample};

/// Audio sample rate on the chip.
pub const AUDIO_HZ: u32 = 16_000;
/// I2S frame rate to configure (16-bit stereo): 128 bits per audio sample.
pub const I2S_HZ: u32 = voice_pcm::onebit::i2s_rate_hz(AUDIO_HZ);
/// Samples rendered per wake-up.
pub const CHUNK: usize = 128;
/// Bytes of DMA ring to allocate: four chunks, 32 ms of sound.
pub const RING_BYTES: usize = 4 * CHUNK * BYTES_PER_SAMPLE;
/// Bytes per DMA descriptor (one chunk).
pub const CHUNK_BYTES: usize = CHUNK * BYTES_PER_SAMPLE;
/// Soft start length in samples (100 ms): the amplifier's input capacitor charges without a pop.
const WARMUP: usize = AUDIO_HZ as usize / 10;

/// The amplifier task. `tx` is an async I2S transmitter (16-bit stereo at [`I2S_HZ`], only DOUT
/// connected) and `ring` a stream buffer of [`RING_BYTES`] in [`CHUNK_BYTES`] chunks.
pub async fn run(mut tx: I2sTx<'static, Async>, mut ring: DmaTxStreamBuf, link: &'static VoiceLink) -> ! {
    let mut synth = Renderer::new(AUDIO_HZ);
    let mut enc = Encoder::new();
    let mut warm = 0usize;
    let mut samples = [0i16; CHUNK];
    loop {
        let mut transfer = match tx.write(ring) {
            Ok(t) => t,
            Err((_, t, r)) => {
                // The DMA refused to start: wait a little and try again with the same parts.
                tx = t;
                ring = r;
                embassy_time::Timer::after_millis(100).await;
                continue;
            }
        };
        loop {
            if transfer.wait_for_available_async().await.is_err() {
                break; // ran dry: restart the stream below
            }
            let woke = Instant::now();
            if let Some(req) = link.take() {
                synth.play(&req.phrase);
            }
            if link.take_stop() || !link.enabled() {
                synth.stop();
            }
            synth.set_bend(link.bend());
            synth.set_volume(link.volume());
            transfer.push_with(|bytes| {
                let n = (bytes.len() / BYTES_PER_SAMPLE).min(CHUNK);
                let chunk = &mut samples[..n];
                if warm < WARMUP {
                    for (i, s) in chunk.iter_mut().enumerate() {
                        *s = warmup_sample(warm + i, WARMUP);
                    }
                    warm += n;
                } else {
                    synth.fill(chunk);
                }
                enc.encode(chunk, bytes)
            });
            link.set_busy(synth.is_playing());
            link.record_us(woke.elapsed().as_micros() as u32);
        }
        let (t, r) = transfer.stop();
        tx = t;
        ring = r;
    }
}
