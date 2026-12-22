# References

For whoever takes the voice further. Each link was opened (or its DOI resolved through Crossref)
when this list was written. "Read first" marks where to start.

## Why droid sounds work

- **Read first.** R. Read and T. Belpaeme, "How to use non-linguistic utterances to convey emotion
  in child-robot interaction", Proc. 7th ACM/IEEE International Conference on Human-Robot
  Interaction (HRI), 2012. <https://doi.org/10.1145/2157689.2157764>. Take: beeps and whistles carry
  emotion through pitch contour and rhythm; the moods here are built on that.
- **Read first.** R. Read and T. Belpaeme, "People Interpret Robotic Non-linguistic Utterances
  Categorically", International Journal of Social Robotics, 2015 (2016 issue).
  <https://doi.org/10.1007/s12369-015-0304-0>. Take: listeners sort robot utterances into a few
  categories, so a small set of clear gestures beats many subtle ones.
- S. Yilmazyildiz, R. Read, T. Belpaeme and W. Verhelst, "Review of Semantic-Free Utterances in
  Social Human-Robot Interaction", International Journal of Human-Computer Interaction, 2015.
  <https://doi.org/10.1080/10447318.2015.1093856>. Take: the survey of gibberish, beeps and musical
  utterances, and how they were evaluated; read before designing a listening test.
- Wikipedia, "ARP 2600". <https://en.wikipedia.org/wiki/ARP_2600>. Take: "Sound designer Ben Burtt
  used an ARP 2600, combined with his own voice, to create the voice of R2-D2" (the article cites
  J.-M. Reveillac, *Synthesizers and Subtractive Synthesis, Volume 2*, Wiley, 2024, p. 114). The
  inspiration, not a template: no sound here is sampled or copied.

## How the synth is built

- **Read first.** V. Valimaki and A. Huovilainen, "Antialiasing Oscillators in Subtractive
  Synthesis", IEEE Signal Processing Magazine, 2007. <https://doi.org/10.1109/MSP.2007.323276>.
  Take: why naive saw and pulse waves alias at low sample rates, and the family of corrections the
  PolyBLEP oscillators in `voice-pcm::osc` belong to.
- A. Simper (Cytomic), technical note on the linear state-variable filter with trapezoidal
  integration (`SvfLinearTrapOptimised2`), 2013, last updated 2016.
  <https://cytomic.com/files/dsp/SvfLinearTrapOptimised2.pdf>.
  Take: the trapezoidal state-variable filter `voice-pcm::svf` implements in fixed point; stable at
  any cutoff below Nyquist.
- Wikipedia, "Ring modulation". <https://en.wikipedia.org/wiki/Ring_modulation>. Take: the output
  holds "the sum and difference of the frequencies present in each waveform", which is what the
  tests in `voice-pcm/tests/render.rs` check and what the buzzer imitates.
- Wikipedia, "Delta-sigma modulation". <https://en.wikipedia.org/wiki/Delta-sigma_modulation>.
  Take: the idea behind `voice-pcm::onebit` (oversampled 1-bit output with the error fed forward).

## Hardware

- Diodes Incorporated, PAM8403 datasheet. <https://www.diodes.com/assets/Datasheets/PAM8403.pdf>.
  Take: 2.5 to 5.5 V, 24 dB fixed gain with an input resistor of at least 18 kohm (the basis of
  the 100 kohm level resistor), 1.4 W into 8 ohm at 5 V, supply decoupling advice.
- DFRobot, "DFPlayer Mini SKU DFR0299" wiki. <https://wiki.dfrobot.com/DFPlayer_Mini_SKU_DFR0299>.
  Take: 9600 baud, 30 volume levels, up to 100 folders of 255 tracks; the command table (an image).
- DFRobot, DFRobotDFPlayerMini library. <https://github.com/DFRobot/DFRobotDFPlayerMini>. Take: the
  reference implementation of the serial frames `voice-dfplayer` encodes.
- Espressif, ESP32 Technical Reference Manual.
  <https://www.espressif.com/sites/default/files/documentation/esp32_technical_reference_manual_en.pdf>.
  Take: the I2S controller and LED PWM controller chapters, for the clocking behind both back ends.
- Wikipedia, "Helmholtz resonance". <https://en.wikipedia.org/wiki/Helmholtz_resonance>. Take: the
  port tuning formula used in `hardware/cad/build.py`, f = v / (2 pi) x sqrt(A / (V0 x Leq)).

## Software to read

- esp-hal 1.2.2 (I2S, DMA stream buffers, LEDC): <https://docs.rs/esp-hal/1.2.2/esp_hal/>.
