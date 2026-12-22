# Zancudo (the quadruped)

Repository: [Project-Olivaw/zancudo](https://github.com/Project-Olivaw/zancudo).
ESP32 DevKit V1, esp-hal 1.2.2 set, twelve STS3215 bus servos on UART2, MPU-6500, control at 50 Hz.
Hand-off for the lead: nothing in the Zancudo repository changed.

**Recommendation:** buzzer now, amplifier when the body has its speaker pocket. A quadruped that
whimpers when it falls and chirps when it stands is the best stage the voice has.

## Pins

Taken (`hardware/params.toml`): 16 and 17 servo bus (UART2), 21 and 22 IMU, 2 LED, 34 battery
(optional divider). Plenty is free: 4, 5, 12, 13, 14, 15, 18, 19, 23, 25, 26, 27, 32, 33, 35, 36, 39.

| Signal | GPIO | Peripheral | Why this pin |
| --- | --- | --- | --- |
| Buzzer (through the transistor stage) | 4 | LEDC timer 1, channel 2 | free; Zancudo uses no LEDC |
| Amplifier feed (1-bit stream) | 13 | I2S0 data out, DMA | free (GPIO25 is DAC1 and free, but the kit uses I2S everywhere) |
| Clip player TX (via 1 kohm) | 14 | UART1 TX | UART2 is the servo bus |
| Clip player BUSY | 35 | input | input-only pin |

The same pins as ESTEL and the Jansen walker.

## Firmware

- Feature `voice` on `zancudo-fw`; depend on `voice-core` and `voice-esp` directly (same esp-hal
  1.2.2 set) and spawn the back-end task next to `console` ([06-firmware](../06-firmware.md)).
- Runtime switch: a console command `voice on|off`, default on.
- Director: in `control.rs`, after `Robot::tick` and the bus write, from the robot's state changes.

| Event | When in Zancudo |
| --- | --- |
| `Boot` | after "torque is off" |
| `Armed` | `arm`: it stands up |
| `Disarmed` | torque released |
| `Fall` | the tilt filter crosses the fall threshold (edge) |
| `Alarm` | a servo fault: overload, temperature, a servo that stops answering |
| `LowBattery` | the servos' lowest reported supply voltage under the warning level |
| `CommandOk` / `CommandRefused` | console replies `ok` / `refused` |
| `Curious` | gait changes |
| `Happy` | a gait completes a test run cleanly (optional) |

Telemetry: `speed_permille` from the gait's commanded speed over its maximum (trotting lifts the
pitch), `tilt_cdeg` from the tilt filter, `battery_permille` from the servos' supply voltage
between 6.0 and 8.4 V `[measure]` (or the divider on GPIO34 once fitted), `distance_mm` 0.

## Power

The servos run from the battery through the distribution board; the logic from the MP1584 5 V buck
(3 A rating, logic draw estimated at 0.25 A). The buzzer stage and the PAM8403 fit on that buck
(0.1 A and 0.25 A average). Twelve servos switching at once make the battery rail sag and ring:
never feed audio from it, star the grounds at the buck, put 100 uF + 100 nF at the PAM8403, and
route the speaker wires along the spine away from the IMU.

## Mount

Reserve in the body: a `buzzer-pod` pocket (17.2 mm round, 10.1 mm deep, two M3 tabs) with a 4 mm
hole at the head end; for the amplifier, a closed 30 x 41 x 20 mm pocket behind a grille with a
5 mm port, or the printed box (about 12 g `[measure]`) on the top plate near the centre of mass.
Servo vibration rattles loose parts: screw the box down, add a felt pad under it.

## Timing

50 Hz control (20 ms period) with a 12 ms read budget on the bus. The buzzer is negligible; the
amplifier's chunk (100 to 300 us `[measure]`) is under 2 percent of the period. Fine on the same
executor; measure with the bench and note the number.

## Open points

- Whether the servo whine masks the buzzer at a trot: listen.
- Battery percentage from servo voltage needs the pack's real discharge curve `[measure]`.
