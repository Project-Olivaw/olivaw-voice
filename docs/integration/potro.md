# P.O.T.R.O.

POTRO is the Jansen-linkage walker. Repository: [Project-Olivaw/potro](https://github.com/Project-Olivaw/potro).
ESP32 DevKit V1, an L298N and two TT gearmotors; it runs the Olivaw car firmware (`olivaw-fw`)
unchanged, on the esp-hal 1.1.2 line. Hand-off for the lead: nothing in either repository changed.

**Recommendation:** buzzer. The walker is a slow, charming machine: a chirp on every command and a
"thinking" blip while it walks suit it. The amplifier fits if the deck has room.

## Pins

The walker's `hardware/params.toml` copies `olivaw-fw/olivaw-board-esp32/src/pins.rs`: 2 LED,
16 and 17 right motor IN1/IN2, 18 and 19 left IN3/IN4, 22 and 23 the two PWM enables, 34 battery,
25 and 27 the lidar UART (UART1, configured by the car firmware even though the walker carries no
lidar). Free: 4, 13, 14, 26, 32, 33, 35, 36, 39 (and the strapping pins 5, 12, 15).

| Signal | GPIO | Peripheral | Why this pin |
| --- | --- | --- | --- |
| Buzzer (through the transistor stage) | 4 | LEDC timer 1, channel 2 | free; the car uses timer 0, channels 0 and 1 |
| Amplifier feed (1-bit stream) | 13 | I2S0 data out, DMA | free (GPIO26 is DAC2 and free too, but the kit uses I2S on every robot) |
| Clip player TX (via 1 kohm) | 14 | UART2 TX | UART1 is the lidar's |
| Clip player BUSY | 35 | input | input-only pin |

Same numbers as ESTEL and Zancudo on purpose: one bench wiring fits three robots.

## Firmware

The walker runs the car firmware, so the voice goes into `olivaw-fw` behind a `voice` feature, and
the car gets a voice too. The car is on esp-hal 1.1.2: depend on the host crates and copy the
buzzer back end into `olivaw-board-esp32` ([06-firmware](../06-firmware.md)). The car's motors
module creates the `Ledc` and drops it: keep it in a `StaticCell` and hand the buzzer timer 1.

| Event | When |
| --- | --- |
| `Boot` | after init |
| `Connected` / `Disconnected` | the pilot app connects or drops (BLE) |
| `CommandOk` | a drive command starts the legs from rest |
| `Thinking` | idle chatter replaced by soft blips while it walks (optional) |
| `LowBattery` | battery divider under the warning level |
| `Alarm` | the command watchdog stops the motors |

Telemetry: `speed_permille` from the duty command over `max_duty_permille` (the legs' pace lifts
the pitch), `battery_permille` from GPIO34, the rest neutral.

## Power

3S pack, the MP1584 5 V buck feeds the ESP32 and the L298N logic (the L298N's own 5 V jumper is
off). The buzzer stage and a PAM8403 take 5 V from that buck. The TT motors are brushed and noisy:
twist the speaker wires, keep the buzzer's ground return to the ESP32's ground pin, and put
100 uF + 100 nF at the PAM8403.

## Mount

The walker's deck is a printed plate: bolt `buzzer-pod` (two M3 tabs, 32.2 mm overall) on top with
the sound hole up. The speaker box (`speaker-back` and `speaker-front`, about 29 x 40 x 19 mm plus
tabs) fits beside the ESP32 if the deck has 45 x 40 mm free `[measure]`; its tabs take M3 screws
into the deck's insert pattern or two new inserts.

## Timing

The car firmware's control loop is slow (motor commands, no balance): the buzzer and the amplifier
are both far inside the budget. Measure with the bench anyway and note the number.

## Open points

- The voice lands in `olivaw-fw`, shared with the car: agree with the car's lead.
- Leg noise (gear whine) may mask a buzzer: listen with the motors running.
