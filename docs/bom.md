# Parts

## Owned, testing (Didacticas Electronicas, ordered December 2026)

One of each to test; **if it works in any robot, three more sets** (one per robot that keeps it).
Prices from the shop's pages (COP, "confirmar precio y disponibilidad con un asesor").

| Part | Qty | Price each | Link | What the seller states | Still `[measure]` |
| --- | ---: | ---: | --- | --- | --- |
| KY-006 passive buzzer module (TAR-BUZZER) | 1 | 2 112 | [shop](https://www.didacticaselectronicas.com/shop/tar-buzzer-modulo-buzzer-piezoelectrico-ky006-7076) | piezo, passive, 1.5 to 15 V, 1.5 to 2.5 kHz, 18.5 x 15 mm | pinout, piezo or magnetic, resonance |
| Bare passive buzzer 3 to 12 V (BZ-PASIVO, "12085 16R") | 5 | 785 | [shop](https://www.didacticaselectronicas.com/shop/bz-pasivo-buzzer-zumbador-pasivo-3-12vdc-44192) | 2 pins, 16 R, 12 x 8.2 mm | coil resistance (expected 16 ohm: magnetic), pin pitch |
| Mini PAM8403 amplifier 3 W x 2 (MINI-PAM8403) | 1 | 2 827 | [shop](https://www.didacticaselectronicas.com/shop/mini-pam8403-mini-amplificador-de-audio-3wx2-5563) | 2.5 to 5.5 V, 0.45 to 3.2 W per channel, 4 or 8 ohm, 20 x 18 mm; never join the negative outputs | input capacitors, pin names |
| Speaker 1 W 8 ohm "1020" (PARL-8-1W-1020) | 1 | 2 304 | [shop](https://www.didacticaselectronicas.com/shop/parl-8-1w-1020-parlante-1w-8r-1020-18266) | oval, 8 ohm, 1 W, 85 dB/W, moving coil | every dimension, resonance |
| MP3-TF-16P player (DFPlayer Mini clone) | 1 | 5 983 | [shop](https://www.didacticaselectronicas.com/shop/mp3-tf-16p-mini-reproductor-mp3-mp3-tf-16p-50586) | 3.2 to 5 V, MP3/WAV/WMA, FAT16/32 to 32 GB, 100 folders x 255 tracks, 30 volume steps, 20 x 20 x 10 mm | pin names, power on SPK, boot time |

Total for the test set: about 17 150 COP.

## To buy (small parts, same shop or the bench drawer)

Not in `roadmap/hardware-pool.md`, so listed here; check the drawer first.

| Part | Qty per robot | For |
| --- | ---: | --- |
| NPN transistor (2N2222, S8050 or BC337) | 1 | buzzer stage |
| 1N4148 diode | 1 | buzzer stage (magnetic element) |
| Resistors: 33 ohm, 1 kohm (x3), 10 kohm, 100 kohm | 1 set | buzzer stage, RC filter, level |
| Capacitors: 22 nF (x2), 1 uF, 10 uF, 100 uF, 100 nF | 1 set | RC filter, coupling, decoupling |
| microSD card, 32 GB or less | 1 | clip player only |

## Printed (PETG, from `hardware/cad/stl`)

| Part | Qty | Notes |
| --- | ---: | --- |
| buzzer-pod | 1 per buzzer | sound hole down, no supports |
| ky006-cradle | 1 | one M3 heat-set insert (owned kit) |
| speaker-back + speaker-front | 1 each | four M3 inserts and four M3 x 8 screws (owned kits) |
| port-plug | 1 | for the sealed-or-ported comparison |

## The plan for three more sets

If the bench says yes: buzzers for every robot (they are cheap: order 10), and PAM8403 + speaker
for the robots that have room and a 5 V logic rail (ESTEL, the rover, Zancudo), the clip player
only where a robot keeps it. Lazaro runs from a USB port: buzzer only (see its page).
