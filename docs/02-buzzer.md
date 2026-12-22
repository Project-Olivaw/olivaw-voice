# 02. The passive buzzer

## What the parts are (from the seller's pages)

| Part | Seller says | Not stated, so `[measure]` |
| --- | --- | --- |
| KY-006 module (TAR-BUZZER) | "buzzer piezoeléctrico pasivo", 1.5 to 15 V, "tonos en el rango de 1.5KHz a 2.5KHz", 18.5 x 15 mm | pinout, whether the element really is piezo, resonance |
| Bare passive buzzer, 5 pieces (BZ-PASIVO) | "Buzzer pasivo 12085 16R 12V", 3 to 12 V, 2 pins, 12 x 8.2 mm | polarity mark, resonance, current |

An **active** buzzer has its own oscillator and plays one fixed tone: useless here. Both parts
above are **passive**: they need a square wave, and they play whatever frequency they get.

### Piezo or magnetic? Measure before wiring

"16R" means a coil of about 16 ohm: the bare 12085 parts are almost certainly **electromagnetic**
(a coil and a steel disc), not piezo. The KY-006 says piezo, but many KY-006 boards carry a
magnetic element. One multimeter reading settles it (resistance between the two leads, or between
S and the minus pin of the module):

| Reading | Element | Driving it |
| --- | --- | --- |
| open (megaohms) | piezo | straight from a GPIO through 100 ohm is fine; through the transistor stage needs a 1 kohm resistor across the element |
| 10 to 50 ohm | magnetic | **never** straight from a GPIO (3.3 V into 16 ohm is 200 mA, five times what a pin may give): use the transistor stage with the diode |

Write the reading into `docs/bom.md` and correct this page.

## The driver stage (works for both)

```
 5 V ──── R_s 33 ohm ────┬───────────────┐
                         │               │
                    buzzer +         1N4148 cathode     (magnetic: the diode catches the coil's
                    buzzer -         1N4148 anode        kick when the transistor turns off)
                         │               │
                         ├───────────────┘
                         │
                     C  NPN (2N2222, S8050 or BC337)
 GPIO ── 1 kohm ──── B
           │         E ──── GND
         10 kohm
           │
          GND
```

- Base: 1 kohm from the GPIO gives about 2.6 mA of base current, enough to saturate the transistor
  at 100 mA. The 10 kohm to ground keeps it off while the ESP32 boots (pins float at reset).
- `R_s` limits the coil current to about 100 mA peak on 5 V (5 V / 49 ohm). Lower it for loudness
  if the buzzer and transistor stay cool `[measure]`; never below 10 ohm.
- Piezo element: drop the diode, put 1 kohm across the element (a piezo is a capacitor; without the
  resistor it never discharges and goes quiet), `R_s` can be 0.
- Ground: the buzzer's current returns to the ESP32's ground, not through the motor wiring.
- Decoupling: 10 uF across 5 V and ground near the stage; the pulses are sharp.

The firmware caps the duty cycle at 50 percent (`Profile::max_duty_permille`): the coil is never
held on for longer than half a period.

## Pins and LEDC

Any output-capable GPIO works (the LEDC routes through the GPIO matrix). Avoid the strapping pins
0, 2, 5, 12 and 15 unless a robot has nothing else (the stage above holds the pin low at boot,
which is what GPIO12 needs). The per-robot pins are in `docs/integration/`.

`voice_esp::buzzer::LedcBuzzer` takes a LEDC **timer of its own** (it reprograms the frequency at
every step, and every channel on that timer would follow) and one channel: the bench uses timer 1
and channel 2, leaving timer 0 and channels 0 and 1 to servos and motors. Duty resolution is 10
bits, which reaches 76 Hz to 78 kHz from the 80 MHz APB clock.

## What the buzzer can and cannot do

| In the phrase | On the buzzer |
| --- | --- |
| pitch glide, vibrato, trill | followed every 4 ms (`Profile::step_ms`) |
| ring modulation (depth 25 to 59 percent) | the step pattern pitch, sum band, pitch, difference band |
| ring modulation (60 percent and up) | alternating sum and difference bands: rough and metallic |
| second layer (30 percent and up) | an arpeggio: two steps at the pitch, two at the layer's pitch |
| noise | random pitch jitter, plus and minus 30 percent per step |
| waveform | duty: square as given (mirrored to 50 percent at most), saw 25, triangle 40, sine 50 percent |
| filter closed below twice the pitch | duty 50 percent (the softest square) |
| loudness envelope | duty scaled by the envelope (thinner is quieter); silent below 12 percent |
| notes above 7 kHz or below 150 Hz | folded by octaves into the range |

Listen to the difference: `sounds/buzzer/` against `sounds/wav/`. The buzzer is loudest near its
resonance; the seller's 1.5 to 2.5 kHz band for the KY-006 is where most chirps already sit.

## The printed pod

`hardware/cad/stl/buzzer-pod.stl`: a cup for the 12 mm element with a 4 mm sound hole and two M3
tabs; print it sound-hole down, PETG, no supports. `ky006-cradle.stl` holds the module board with
a window over its buzzer and one M3 insert for the board's hole. Both from `hardware/params.toml`;
measure the parts and rebuild (`hardware/cad/cad.sh`) before printing. A buzzer inside a closed
shell is muffled: put the pod's sound hole against a 3 to 4 mm hole in the shell.
