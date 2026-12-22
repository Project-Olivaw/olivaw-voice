//! # voice-bench: the droid voice on an ESP32 DevKit V1, nothing else
//!
//! Plays every mood of the bank in turn, then idle chatter, while a fake "wheel speed" bends the
//! pitch. The BOOT button (GPIO0) makes it fall over. Every ten seconds it prints how long the
//! longest voice wake-up took: the number that says how much it could delay a robot's control
//! loop sharing the same executor.
//!
//! Back ends by cargo feature (any combination): `buzzer` (default, GPIO4), `pcm` (PAM8403 path,
//! I2S data on GPIO13), `clip` (MP3-TF-16P, UART1 TX on GPIO14, BUSY on GPIO35). Wiring:
//! docs/02-buzzer.md, docs/03-amplifier.md, docs/04-clip-player.md.
//!
//! Compiled, never flashed: nobody has run this on a board yet.

#![no_std]
#![no_main]

mod demo;
mod outputs;

use embassy_executor::Spawner;
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    println!("# PANIC: {info}");
    esp_hal::system::software_reset()
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    println!(
        "# voice-bench {}: the Olivaw droid voice",
        env!("CARGO_PKG_VERSION")
    );
    let timg0 = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timg0.timer0, p.FROM_CPU_INTR0);

    #[cfg(feature = "buzzer")]
    outputs::start_buzzer(spawner, p.LEDC, p.GPIO4);
    #[cfg(feature = "pcm")]
    outputs::start_pcm(spawner, p.I2S0, p.DMA_I2S0, p.GPIO13);
    #[cfg(feature = "clip")]
    outputs::start_clip(spawner, p.UART1, p.GPIO14, p.GPIO35);

    demo::run(p.GPIO0).await
}
