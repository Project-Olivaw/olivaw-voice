//! Sets up each back end on its pins and spawns its task. One [`VoiceLink`] per back end, so any
//! combination can run at once; the demo posts every request to all of them.

use embassy_executor::Spawner;
use esp_println::println;
use voice_core::director::Request;
use voice_esp::VoiceLink;

/// Link of the buzzer task.
#[cfg(feature = "buzzer")]
pub static BUZZER: VoiceLink = VoiceLink::new();
/// Link of the amplifier task.
#[cfg(feature = "pcm")]
pub static PCM: VoiceLink = VoiceLink::new();
/// Link of the clip-player task.
#[cfg(feature = "clip")]
pub static CLIP: VoiceLink = VoiceLink::new();

static LINKS: &[&VoiceLink] = &[
    #[cfg(feature = "buzzer")]
    &BUZZER,
    #[cfg(feature = "pcm")]
    &PCM,
    #[cfg(feature = "clip")]
    &CLIP,
];

/// Every link that is compiled in.
pub fn links() -> &'static [&'static VoiceLink] {
    LINKS
}

/// Posts a request to every back end.
pub fn say(req: &Request) {
    for l in links() {
        l.say(req.clone());
    }
}

#[cfg(feature = "buzzer")]
mod buzzer {
    use super::{BUZZER, Spawner, println};
    use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed, channel, timer};
    use esp_hal::peripherals::{GPIO4, LEDC};
    use static_cell::StaticCell;
    use voice_buzzer::Profile;
    use voice_esp::buzzer::LedcBuzzer;

    static LEDC_CELL: StaticCell<Ledc<'static>> = StaticCell::new();
    static TIMER: StaticCell<timer::Timer<'static, LowSpeed>> = StaticCell::new();

    #[embassy_executor::task]
    async fn task(out: LedcBuzzer) {
        voice_esp::buzzer::run(out, &BUZZER, Profile::DEFAULT).await;
    }

    /// LEDC timer 1, channel 2, GPIO4 (timer 0 and channels 0-1 stay free for servos or motors).
    pub fn start_buzzer(spawner: Spawner, ledc: LEDC<'static>, pin: GPIO4<'static>) {
        let mut ledc = Ledc::new(ledc);
        ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
        let ledc: &'static Ledc<'static> = LEDC_CELL.init(ledc);
        let t = TIMER.init(ledc.timer::<LowSpeed>(timer::Number::Timer1));
        match LedcBuzzer::new(ledc, t, timer::Number::Timer1, channel::Number::Channel2, pin) {
            Ok(out) => match task(out) {
                Ok(token) => spawner.spawn(token),
                Err(e) => println!("# buzzer task: {e:?}"),
            },
            Err(e) => println!("# buzzer: LEDC refused the setup: {e:?}"),
        }
        println!("# buzzer on GPIO4 (LEDC timer 1, channel 2)");
    }
}
#[cfg(feature = "buzzer")]
pub use buzzer::start_buzzer;

#[cfg(feature = "pcm")]
mod pcm {
    use super::{PCM, Spawner, println};
    use esp_hal::Async;
    use esp_hal::dma::DmaTxStreamBuf;
    use esp_hal::i2s::master::{Channels, DataFormat, I2s, I2sTx, TdmConfig};
    use esp_hal::peripherals::{DMA_I2S0, GPIO13, I2S0};
    use esp_hal::time::Rate;
    use voice_esp::pcm::{CHUNK_BYTES, I2S_HZ, RING_BYTES};

    #[embassy_executor::task]
    async fn task(tx: I2sTx<'static, Async>, ring: DmaTxStreamBuf) {
        voice_esp::pcm::run(tx, ring, &PCM).await;
    }

    /// I2S0, 16-bit stereo at 64 kHz, only the data line connected (GPIO13). No BCLK, no WS.
    pub fn start_pcm(spawner: Spawner, i2s: I2S0<'static>, dma: DMA_I2S0<'static>, pin: GPIO13<'static>) {
        let config = TdmConfig::new_tdm_philips()
            .with_sample_rate(Rate::from_hz(I2S_HZ))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::STEREO);
        let i2s = match I2s::new(i2s, dma, config) {
            Ok(i) => i.into_async(),
            Err(e) => {
                println!("# pcm: I2S refused the setup: {e:?}");
                return;
            }
        };
        let tx = i2s.i2s_tx.with_dout(pin).build();
        let ring = esp_hal::dma_tx_stream_buffer!(RING_BYTES, CHUNK_BYTES);
        match task(tx, ring) {
            Ok(token) => spawner.spawn(token),
            Err(e) => println!("# pcm task: {e:?}"),
        }
        println!(
            "# amplifier feed on GPIO13 (I2S0 data, 1-bit at {} Hz frames)",
            I2S_HZ
        );
    }
}
#[cfg(feature = "pcm")]
pub use pcm::start_pcm;

#[cfg(feature = "clip")]
mod clip {
    use super::{CLIP, Spawner, println};
    use esp_hal::Async;
    use esp_hal::gpio::{Input, InputConfig};
    use esp_hal::peripherals::{GPIO14, GPIO35, UART1};
    use esp_hal::uart::{Config, UartTx};

    #[embassy_executor::task]
    async fn task(tx: UartTx<'static, Async>, busy: Input<'static>) {
        voice_esp::clip::run(tx, Some(busy), &CLIP).await;
    }

    /// UART1 TX on GPIO14 at 9600 baud, BUSY on GPIO35 (input only, no internal pull: the module
    /// drives it).
    pub fn start_clip(
        spawner: Spawner,
        uart: UART1<'static>,
        tx_pin: GPIO14<'static>,
        busy: GPIO35<'static>,
    ) {
        let tx = match UartTx::new(uart, Config::default().with_baudrate(9600)) {
            Ok(t) => t.with_tx(tx_pin).into_async(),
            Err(e) => {
                println!("# clip: UART refused the setup: {e:?}");
                return;
            }
        };
        let busy = Input::new(busy, InputConfig::default());
        match task(tx, busy) {
            Ok(token) => spawner.spawn(token),
            Err(e) => println!("# clip task: {e:?}"),
        }
        println!("# clip player on GPIO14 (UART1 TX), BUSY on GPIO35");
    }
}
#[cfg(feature = "clip")]
pub use clip::start_clip;
