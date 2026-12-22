# 06. Putting the voice in a robot's firmware

The pattern every robot follows. The per-robot pages in `integration/` give the pins, events and
power for each one. Nothing here changes a robot until its lead integrates it.

## 1. A cargo feature, off by default

In the robot's firmware binary:

```toml
[features]
voice = ["dep:voice-core", "dep:voice-esp"]

[dependencies]
voice-core = { path = "../../../olivaw-voice/crates/voice-core", optional = true }
voice-esp = { path = "../../../olivaw-voice/firmware/voice-esp", optional = true }   # esp-hal 1.2 robots
```

Every voice line in the robot sits behind `#[cfg(feature = "voice")]`. Without the feature the
binary is the same as before, byte for byte in behaviour.

## 2. A runtime switch: "voice present"

With the feature on, the voice can still be absent or unwanted:

- `director.set_enabled(false)` and `LINK.set_enabled(false)` silence everything at run time. Wire
  them to the robot's settings (a console command `voice on|off`, a BLE characteristic, a stored
  flag), default on.
- Nothing wired is not an error. The buzzer task toggles a pin nobody listens to; the amplifier
  task streams into an open pin; the clip task sends frames nobody reads and sees BUSY never go
  low. The robot cannot tell, and does not need to.

## 3. The director in the control loop

```rust
#[cfg(feature = "voice")]
static VOICE: voice_esp::VoiceLink = voice_esp::VoiceLink::new();

// in the control task, once:
#[cfg(feature = "voice")]
let mut director = voice_core::Director::new(chip_id_low_bits);

// every tick, after the robot's own work:
#[cfg(feature = "voice")]
{
    let t = voice_core::Telemetry {
        speed_permille: speed_share,          // -1000..1000, 0 if the robot has no wheels
        tilt_cdeg: tilt_from_upright,          // 0 if no IMU
        distance_mm: nearest_ahead_or_zero,    // 0 if no range sensor
        battery_permille: charge_or_1000,      // 1000 if unknown
    };
    VOICE.set_bend(t.live_pitch_permille());
    for event in events_this_tick {            // the robot's own edge detection
        if let Some(req) = director.on_event(now_ms, event, &t) {
            VOICE.say(req);
        }
    }
    if let Some(req) = director.poll(now_ms, &t) {
        VOICE.say(req);                        // idle chatter
    }
}
```

Events must be edges, not levels: "fell over" once when the IMU crosses the threshold, not every
tick while lying down (the cooldowns catch mistakes, but do not rely on them).

## 4. The back-end task

Spawn one of `voice_esp::buzzer::run`, `voice_esp::pcm::run` or `voice_esp::clip::run` in a small
`#[embassy_executor::task]` wrapper, exactly as `firmware/voice-bench/src/outputs.rs` does, with
the robot's pins. Start it after the robot's safety-critical init (motors off), never before.

## Robots on the esp-hal 1.1 line (ESTEL, the car firmware on the Jansen walker)

`voice-esp` is pinned to esp-hal 1.2.2 and cannot be linked next to 1.1.2. Those robots depend on
the four host crates only (no esp-hal inside them) and copy the back end they need from
`firmware/voice-esp/src/` into their board crate, with these differences:

| In 1.2.2 (`voice-esp`) | In 1.1.2 (read in the esp-hal 1.1.2 source) |
| --- | --- |
| `I2s::new(I2S0, DMA_I2S0, TdmConfig::new_tdm_philips()...)` | `I2s::new(I2S0, dma_channel, Config::new_tdm_philips()...)`: same builder methods (`with_sample_rate`, `with_data_format`, `with_channels`) |
| `i2s_tx.with_dout(pin).build()` and `dma_tx_stream_buffer!` | the TX builder takes DMA descriptors (`dma_buffers!`); the transfer is `write_dma_circular_async(buffer)` |
| `transfer.wait_for_available_async()` then `push_with` | the circular transfer's `available()` (poll it from a `Ticker` every 4 ms) and `push_with` |
| LEDC, UART, GPIO | the same calls (check that `set_duty_hw` is reachable through `ChannelHW`) |

The encoder (`voice_pcm::onebit`), the synth and the step player are the same. Check the copied
file against the 1.1.2 docs on docs.rs; compile it in the robot's repository.

## The ESP32-S2 (Lazaro)

The bench compiles for the S2 (`cd firmware && cargo build-s2 --release`). The S2 has one core and
no FPU: the buzzer is the safe choice; the amplifier path works the same but costs more
`[measure]`. The S2 Mini's USB port is the chip's own USB, not UART0: the bench's `esp-println`
output goes to UART0 (TX on GPIO43, not broken out on the S2 Mini), so on that board the bench is
silent on the console but still plays.
