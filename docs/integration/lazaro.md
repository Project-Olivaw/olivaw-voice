# Lazaro (the get-up robot)

Repository: [Project-Olivaw/lazaro](https://github.com/Project-Olivaw/lazaro).
Lolin S2 Mini (ESP32-S2, one core, no FPU), esp-hal 1.2.2 set, two MG90S servos on LEDC timer 0,
MPU-6500, an RL policy at 50 Hz, Wi-Fi access point and USB console. Powered from the computer's
USB port. Hand-off for the lead: nothing in the Lazaro repository changed.

> **Owner's decision (2026-12-22): Lazaro gets no voice.** It stays an ESP32-S2, an IMU and two
> servos, so nothing extra can disturb policy training and the get-up runs. The plan below is kept
> only for reference; do not integrate it.

**Recommendation:** buzzer only. Lazaro lives on a USB port with a 1.2 A limit and servos that
already use 0.9 A of it; a speaker amplifier would push it over.

## Pins

Taken (`hardware/params.toml`): 16 and 18 servos (LEDC timer 0, channels 0 and 1), 33 and 35 IMU
I2C, 15 LED, 19 and 20 USB, 0 BOOT. GPIO17 and 18 are the S2's DACs: 18 is a servo.

| Signal | GPIO | Peripheral | Why this pin |
| --- | --- | --- | --- |
| Buzzer (through the transistor stage) | 7 | LEDC timer 1, channel 2 | free, no strapping role; timer 0 is the servos' 50 Hz |
| Amplifier feed, if ever | 9 | I2S0 data out, DMA | free |
| Clip player TX, if ever (via 1 kohm) | 11 | UART1 TX | UART0 is free too; the console is USB |
| Clip player BUSY, if ever | 12 | input | free |

**Do not** put the buzzer on the servos' LEDC timer: the buzzer changes its timer's frequency every
4 ms, and the servos would follow. `Servos::new` creates the `Ledc` and drops it; keep it in a
`StaticCell` and give the buzzer `Timer1`.

## Firmware

- Feature `voice` on `lazaro-fw`; depend on `voice-core` and `voice-esp` with
  `default-features = false, features = ["esp32s2"]`. The bench builds for the S2 already
  (`cargo build-s2`).
- Runtime switch: the web page's settings and a USB console command, default on.

| Event | When in Lazaro |
| --- | --- |
| `Boot` | after init, servos limp |
| `Fall` | the IMU says it is lying down (edge): the moment before it tries to get up |
| `Thinking` | the policy starts a get-up attempt |
| `Happy` | it is upright again (the episode's success condition) |
| `Negative` | an attempt failed or timed out |
| `Connected` | a phone joins the access point or opens the page |
| `Alarm` | the servo current budget is exceeded or a brown-out was detected at boot |

Lazaro is the robot whose story the voice tells best: a whimper when it falls, thinking while it
works out how to stand, a happy chirp when it is up.

Telemetry: `tilt_cdeg` from the IMU (a wobble in the voice while it is on its side), the rest
neutral (no wheels, no range sensor, USB power).

## Power

The buzzer stage on VBUS (5 V from USB): a magnetic 16 ohm buzzer through 33 ohm draws up to 0.1 A
in pulses, average about 50 mA while sounding `[measure]`. The USB budget in `params.toml`: MCU
0.12 A, servos 0.9 A, port limit 1.2 A: the buzzer fits, barely; the 1000 uF bulk capacitor that
bridges servo peaks also covers the buzzer's. Raise `R_s` to 47 ohm if the port trips while the
servos work. No PAM8403 on USB power.

## Mount

Lazaro's parts are designed in Fusion (see its repository), so: a `buzzer-pod` pocket, 17.2 mm
round and 10.1 mm deep with two M3 tabs 32.2 mm overall, on the base plate with the sound hole
facing out and a 4 mm hole in any cover. The pod's STEP is in `hardware/cad/step/`.

## Timing

50 Hz policy (20 ms). The buzzer's wake-ups are microseconds even with software floats. The
amplifier would be the one to measure on the S2 (no FPU); it is not recommended here anyway.

## Open points

- USB current with servos and buzzer together: measure at the port.
- The bench's console output goes to UART0, not to the S2 Mini's USB: on Lazaro the voice task uses
  Lazaro's own logging instead.
