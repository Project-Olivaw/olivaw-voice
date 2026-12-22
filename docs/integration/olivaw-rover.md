# Olivaw Rover

Repository: [Project-Olivaw/olivaw-rover](https://github.com/Project-Olivaw/olivaw-rover).
ESP32-WROOM-32D DevKit V1 (30 pins), esp-hal 1.2.2 set, two BTS7960, four encoders, MPU-6500,
RPLIDAR C1, a Jetson Nano above. Hand-off for the lead: nothing in the rover repository changed.

**Recommendation:** buzzer on the one free pin. For the rich voice, the Jetson is the better host
(see below): the ESP32 is out of pins.

## Pins

Taken (generated `hardware/schematics/pin-map.md`): 2, 4, 5, 13, 14, 15, 16, 17, 18, 19, 21, 22,
23, 25, 26, 27, 32, 33, 34, 35, 36, 39. Free: **GPIO12 only** (plus RX0/TX0 for the USB console).

| Signal | GPIO | Peripheral | Notes |
| --- | --- | --- | --- |
| Buzzer (through the transistor stage) | 12 | LEDC timer 1, channel 4 | strapping pin: see below |

GPIO12 (MTDI) selects the flash voltage at reset: it must be **low at boot**, or the module tries
1.8 V flash and does not start. The buzzer stage keeps it low: the 10 kohm from the transistor's
base to ground pulls the pin down, and the ESP32's own pull-down on GPIO12 agrees. Do not add any
pull-up there. `[measure]` on the bench: reset ten times with the stage wired; it must boot every
time.

The rover's LEDC already uses timer 0 with channels 0 to 3 for the BTS7960 inputs: the buzzer takes
timer 1 and channel 4. The board creates the `Ledc` in `motors.rs` and lets it go; keep it in a
`StaticCell` so the buzzer can borrow it.

Instead of the buzzer, GPIO12 could carry the amplifier feed (I2S0 data, same RC filter, which also
holds the pin low at boot) or the clip player's TX (UART2), but only one of the three.

## The richer voice: from the Jetson

The Jetson Nano already runs the rover's high-level software. Two ways to give it a voice without
any ESP32 pin:

- **Clip player on the Jetson's UART** (40-pin header, 3.3 V): the same 10-byte frames
  (`voice_dfplayer::frame` is plain Rust; the protocol is in [04-clip-player](../04-clip-player.md)).
- **A USB sound card** into the PAM8403: render with `voice-pcm` on the Jetson (it builds for Linux
  as is) and play with ALSA.

Either way the robot's events reach the Jetson over the existing link; the ESP32 keeps the buzzer
for boot and faults (the Jetson may be off).

## Firmware (the buzzer)

- Feature `voice` on `rover-fw`; depend on `voice-core` and `voice-esp` (same esp-hal 1.2.2 set)
  and spawn `voice_esp::buzzer::run`.
- Runtime switch through the existing MQTT/BLE settings: `voice on|off`.

| Event | When in the rover |
| --- | --- |
| `Boot` / `Shutdown` | after init / on the power switch if sensed |
| `Connected` / `Disconnected` | BLE or MQTT session |
| `Armed` / `Disarmed` | `driver_enable` raised / dropped |
| `Obstacle` | the nearest lidar return in the forward sector under 1 m (edge, then the cooldown repeats it while it stays) |
| `Alarm` | BTS7960 current over the limit, a stalled wheel, the watchdog stopping the motors |
| `LowBattery` | motor or compute pack under its warning level |
| `Thinking` | mapping or planning started (from the Jetson) |
| `Happy` | goal reached (from the Jetson) |

Telemetry: `speed_permille` from the mean wheel speed over the top speed (live pitch bend: the
rover's voice rises as it drives), `distance_mm` from the lidar's nearest forward return,
`battery_permille` from the motor pack, `tilt_cdeg` from the IMU's pitch.

## Power

Buzzer stage on the 5 V logic supply, not the motor pack. The BTS7960s switch large currents: keep
the buzzer's ground return to the ESP32's ground, not through the motor wiring. A PAM8403, if added
on the Jetson side, goes on the 5 V buck that feeds the Jetson (D24V90F5 in the plan), with its own
100 uF.

## Mount

The Pathfinder shell is being redesigned: reserve a `buzzer-pod` pocket (17.2 mm round, 10.1 mm
deep, two M3 tabs 32.2 mm overall) with a 4 mm hole, on top or at the front, away from the lidar's
scan plane. For the Jetson's speaker later, a 30 x 41 x 20 mm closed pocket with a 5 mm port, or the
printed box on the deck.

## Open points

- GPIO12 boot behaviour with the stage wired: measure.
- Whether the lead prefers to free a pin (for example by moving an encoder) for the amplifier on the
  ESP32 instead of using the Jetson.
