//! The clip path: a DFPlayer Mini or MP3-TF-16P on a UART (9600 baud, TX only is enough) and,
//! optionally, its BUSY pin. The module decodes and plays the file; the robot sends 10 bytes.
//!
//! Every 20 ms the task passes new requests to the scheduler, reads BUSY and writes at most one
//! frame (10 bytes at 9600 baud fill the UART FIFO; the write returns at once).

use crate::link::VoiceLink;
use embassy_time::{Duration, Instant, Ticker};
use esp_hal::Async;
use esp_hal::gpio::Input;
use esp_hal::uart::UartTx;
use voice_dfplayer::Driver;

/// Module volume at start, 0 to 30 (`[measure]`: 20 suits the 1 W speaker on the bench).
pub const START_VOLUME: u8 = 20;

/// The clip task. `busy` is the module's BUSY pin (low while playing), if wired.
pub async fn run(
    mut tx: UartTx<'static, Async>,
    busy: Option<Input<'static>>,
    link: &'static VoiceLink,
) -> ! {
    let boot = Instant::now();
    let now_ms = || boot.elapsed().as_millis() as u32;
    let mut driver = Driver::new(now_ms(), START_VOLUME);
    let mut volume = link.volume();
    let mut ticker = Ticker::every(Duration::from_millis(20));
    loop {
        ticker.next().await;
        let woke = Instant::now();
        if let Some(req) = link.take() {
            driver.play(req.mood, req.seed);
        }
        if link.take_stop() {
            driver.stop();
        }
        if link.volume() != volume {
            volume = link.volume();
            driver.set_volume((u32::from(volume) * 30 / 100) as u8);
        }
        if let Some(pin) = &busy {
            driver.set_busy(pin.is_low());
            link.set_busy(driver.is_playing());
        }
        if let Some(frame) = driver.poll(now_ms()) {
            let _ = tx.write_async(&frame).await;
        }
        link.record_us(woke.elapsed().as_micros() as u32);
    }
}
