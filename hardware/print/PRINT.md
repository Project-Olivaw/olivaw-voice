# Print it

**Sliced, not printed yet.** Every bought part's size is still a guess: measure it, correct `hardware/params.toml` and rebuild the CAD before printing.

Open a file in [OrcaSlicer](https://github.com/SoftFever/OrcaSlicer), slice, upload, print. The settings are inside, for a Creality Ender-3 V3 KE with a 0.4 mm nozzle; with another printer, pick yours after opening. Print in the order of the numbers, and never scale a part. Grams and times are the slicer's, supports included.

| Spool | Grams | Beds |
| --- | --- | --- |
| black PETG | 18 | 2 |
| **All** | **18** | **2, 1h 13m** |

## 1 buzzer

Measure the buzzer and the KY-006 board first.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-petg/01-buzzer.3mf](black-petg/01-buzzer.3mf) | ky006-cradle, buzzer-pod | Olivaw Fit 0.20mm | black PETG, 4 g | 0h 19m |

## 2 speaker box

Measure the speaker first. Listen with the plug in and out.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-petg/02-speaker-box.3mf](black-petg/02-speaker-box.3mf) | speaker-back, speaker-front, port-plug | Olivaw Fit 0.20mm | black PETG, 14 g | 0h 55m |

## Notes

- `buzzer-pod`: One per buzzer; the file has one. Prints sound hole down. Only the two mounting tabs stand on supports: break those off.
- `ky006-cradle`: Takes one M3 heat-set insert.
- `speaker-back`: Takes four M3 heat-set inserts. Seal the seam with a thin bead of hot glue or tape.
- `speaker-front`: Prints with the grille on the bed.
- `port-plug`: A light press fit in the port.

Made by `olivaw_print/make.py` from [print.toml](print.toml): edit that, then run `./print.sh`. To have the presets in your own OrcaSlicer: close it, then `python3 olivaw_print/orca.py install` (Python 3.11 or newer).
