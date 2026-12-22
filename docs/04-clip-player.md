# 04. The clip player: MP3-TF-16P

## What it is

The MP3-TF-16P (Didacticas Electronicas, "dfplayer modulo") is a clone of DFRobot's DFPlayer Mini:
a 20 x 20 x 10 mm module that reads MP3 or WAV files from a microSD card (FAT16 or FAT32, up to
32 GB) and drives a small speaker directly on SPK_1/SPK_2 (power not stated by the seller
`[measure]`), or gives line level on DAC_R/DAC_L for the PAM8403. Supply 3.2 to 5 V. Serial control at 9600 baud. Up to 100 folders of
255 tracks, 30 volume steps (seller and DFRobot wiki, see [papers](papers.md)).

Use it when a robot has no pin or CPU for the synth, or as the loud option: no RC filter, no
rendering on the chip. The price: the voice no longer reacts live (it picks one of a few
variants), and the module costs more than the amplifier.

## The card

`scripts/sd.sh` writes `sounds/sd/`: one folder per mood in `voice_core::Mood` order, `001.mp3`
upwards inside, rendered by the same synth at 22.05 kHz, mono, 64 kbit/s (LAME):

| Folder | Mood | Files | | Folder | Mood | Files |
| --- | --- | --- | --- | --- | --- | --- |
| 01 | happy | 4 | | 08 | boot | 2 |
| 02 | curious | 4 | | 09 | shutdown | 2 |
| 03 | affirmative | 4 | | 10 | low battery | 4 |
| 04 | negative | 4 | | 11 | fall | 4 |
| 05 | alarmed | 4 | | 12 | obstacle | 4 |
| 06 | thinking | 4 | | 13 | chatter | 16 |
| 07 | greeting | 4 | | | | |

The firmware asks for "folder N, track T" (command 0x0F), so file order on the card does not
matter, but names do: keep the two-digit folders and three-digit file names.

Copying from a Mac (the module chokes on the hidden files macOS writes):

```sh
# card formatted FAT32 (Disk Utility: MS-DOS (FAT), Master Boot Record), mounted as /Volumes/VOICE
cp -R sounds/sd/ /Volumes/VOICE/
dot_clean -m /Volumes/VOICE              # remove the ._ files
rm -rf /Volumes/VOICE/.Spotlight-V100 /Volumes/VOICE/.fseventsd /Volumes/VOICE/.Trashes
diskutil eject /Volumes/VOICE
```

## Wiring

```
ESP32 UART TX ── 1 kohm ── module RX        (the resistor tames the 3.3 V / 5 V mismatch and the hum
ESP32 UART RX ──────────── module TX         some clones get from a direct connection; RX is optional)
ESP32 GPIO (input) ─────── module BUSY      (low while playing; optional)
5 V (logic buck) ───────── module VCC, with 100 uF + 100 nF at the module
GND ────────────────────── module GND (both GND pins)
module SPK_1, SPK_2 ────── speaker (8 ohm, 1 W)    or   DAC_R ── 1 uF ── PAM8403 IN, DAC GND
```

Check the pin names on the module's silkscreen before wiring: clones differ `[measure]`.

## Protocol

10-byte frames, `7E FF 06 CMD FB PH PL CH CL EF`, checksum = minus the sum of the six bytes after
`7E` (`voice_dfplayer::frame`, with a worked example as a test). The kit sends:

| Command | Code | Parameter |
| --- | --- | --- |
| play folder / track | 0x0F | folder (high byte), track (low byte) |
| volume | 0x06 | 0 to 30 |
| select microSD | 0x09 | 2 |
| stop | 0x16 | |

and understands the replies "track finished" (0x3D), "online" (0x3F), "error" (0x40) and ACK
(0x41). `voice_dfplayer::Driver` waits 1.5 s after power-up before the first command and 40 ms
between commands `[measure]` (clones differ; some ignore commands sent too soon), and a new play
request replaces one not yet sent. The firmware task (`voice_esp::clip::run`) uses only TX and
BUSY; the reply parser is ready for RX.

The command table on DFRobot's wiki is an image; the frame format here is the one in DFRobot's
own library (`DFRobotDFPlayerMini`, linked in [papers](papers.md)) and every DFPlayer driver we
know. Confirm on the bench: `0x06` with 15 must change the volume.
