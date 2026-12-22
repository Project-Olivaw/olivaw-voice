# ESTEL (the self-balancing robot)

Repository: [Project-Olivaw/estel](https://github.com/Project-Olivaw/estel) (formerly `pendulo`).
ESP32 DevKit V1, esp-hal 1.1.2 line, two NEMA 17 on TMC2209 (STEP pulses from the RMT), control at
250 Hz. Hand-off for the lead: nothing in the ESTEL repository has been changed.

**Recommendation:** buzzer first (one pin, microseconds of CPU). Amplifier second, after the bench
has measured the voice task's longest wake-up (see Timing). The clip player only if the amplifier
costs too much time.

## Pins

Taken (from `hardware/params.toml` `[pins]`): 0 BOOT button, 2 LED, 16 and 17 TMC UART (UART2),
18 and 19 the shell's OLED eyes (second I2C, reserved), 21 and 22 IMU, 25 and 26 left STEP and DIR,
27 driver enable, 32 and 33 right STEP and DIR, 34 battery. GPIO25 and 26 are the classic DAC pins:
taken, which is why the amplifier path uses an I2S data pin instead.

| Signal | GPIO | Peripheral | Why this pin |
| --- | --- | --- | --- |
| Buzzer (through the transistor stage) | 4 | LEDC timer 1, channel 2 | free, no strapping role, not input-only |
| Amplifier feed (1-bit stream) | 13 | I2S0 data out, DMA | free; I2S0 unused by ESTEL |
| Clip player TX (to module RX via 1 kohm) | 14 | UART1 TX | UART2 is the TMC bus |
| Clip player BUSY | 35 | input | input-only pins suit an input; the module drives it |

Add the four to `[pins]` (`voice_buzzer_gpio = 4` and so on) and let the board crate's pin checks
cover them. Free afterwards: 5, 12, 15 (strapping), 23, 36, 39.

## Firmware

- Feature `voice` on `estel-fw`, off by default ([06-firmware](../06-firmware.md)). ESTEL is on
  esp-hal 1.1.2: depend on `voice-core` (and `voice-buzzer` or `voice-pcm`) and copy
  `voice-esp/src/buzzer.rs` (and `link.rs`) into `estel-board`, adapting as the table in
  06-firmware says. The LEDC is not used by ESTEL yet: create it in the board, keep it in a
  `StaticCell`, give the buzzer timer 1.
- Runtime switch: a console command `voice on|off` and a stored flag, default on.
- Director: in the control task, after the balance step, never before it.

| Event | When in ESTEL |
| --- | --- |
| `Boot` | after init, motors disabled |
| `Armed` | BOOT button arms and it stands up |
| `Disarmed` | BOOT button disarms |
| `Fall` | the safety layer cuts the motors for tilt beyond the limit (edge) |
| `Alarm` | saturation timeout or a TMC fault |
| `LowBattery` | battery under the warning level (edge) |
| `Connected` / `Disconnected` | BLE central connects or drops |
| `CommandRefused` | a drive command refused while disarmed |
| `Happy` | it held balance for a minute after arming (optional) |

Telemetry: `speed_permille` from the commanded wheel speed over its limit, `tilt_cdeg` from the
estimator's pitch, `battery_permille` from the divider (between `empty_mv` and full),
`distance_mm` 0 (no range sensor).

## Power

3S pack (11.1 to 13 V) to the MP1584 5 V buck that feeds the ESP32. The buzzer stage and the
PAM8403 take 5 V from the same buck (3 A rating; the voice adds about 0.1 A for the buzzer, 0.25 A
average for the amplifier). Never from the 12 V motor rail. Star ground at the buck; keep the
speaker wires away from the IMU on the deck and from the stepper leads. 100 uF + 100 nF at the
PAM8403.

## Mount

The shell is being redesigned now; reserve these in it rather than an add-on:

- **Buzzer:** a pocket for `buzzer-pod` (17.2 mm round, 10.1 mm tall, two M3 tabs 32.2 mm overall)
  with a 4 mm hole through the shell, high on the front face (a mouth under the OLED eyes reads well).
- **Speaker (later):** a closed pocket of about 30 x 41 x 20 mm behind a grille, or the printed box
  (`speaker-back` and `speaker-front`, 29 x 40 x 19 mm with the lid, tabs extra). Keep it away from
  the IMU (the magnet and the vibration) and above the wheel axis so it does not shift the centre of
  mass down the wrong way: about 12 g with the speaker `[measure]`, add it to ESTEL's mass budget.

## Timing

250 Hz control: a 4 ms period. The buzzer's wake-ups are microseconds. The amplifier's chunk is
estimated at 100 to 300 us `[measure]`, up to 7 percent of the period: measure with the bench
first; if it is over 200 us, halve the chunk or run the voice on the second core
([05-timing](../05-timing.md)). A balancing robot is the one place where this matters.

## Open points

- Whether the 250 Hz loop tolerates the amplifier task on the same executor: measure.
- ESTEL's BLE needs the 1.1 line; when it moves to esp-hal 1.2, depend on `voice-esp` directly.
