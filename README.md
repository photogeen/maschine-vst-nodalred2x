# NODALRED2X for Maschine+

CreativeCave’s standalone Maschine+ port of [NodalRed2x for MPC by sd88me](https://github.com/sd88me/mpc-vst-nodalred2x). It runs your own Nord Lead 2X firmware in [gearmulator](https://github.com/dsp56300/gearmulator), with a Linux VST3 interface and ten pages built for Maschine’s two displays and eight encoders.

**Experimental release · NativeOS 2.4 · Maschine 3.7.3 · Your own 512 KiB Nord Lead 2X flash dump required.** The reduced internal playback rate changes timing and tone. Read [Performance](#performance) before installing.

[Download NODALRED2X-0.1.1-MaschinePlus.zip](https://github.com/photogeen/maschine-vst-nodalred2x/releases/download/v0.1.1/NODALRED2X-0.1.1-MaschinePlus.zip) · [CreativeCave instruments](https://photogeen.github.io/creativecave-plugins/)

![PLAY panel preview with simulated ready status](screens/preview-1.png)

## Sounds and controls

Start with INIT, SAW LEAD, PULSE BASS, SOFT PAD, PLUCK, SYNC SWEEP, RING BELL or ACID. Try SYNC SWEEP with oscillator 2 pitch, or change the filter type and resonance on ACID. Switch RANDOM from Off to Random for another program. Turn it back to Off before rolling again.

- Two oscillators, pulse width, FM, sync, ring modulation, multimode filter and distortion.
- Three envelopes, two LFOs, arpeggiator, unison, glide, pitch bend, sustain and 25 morph offsets.
- Touch encoder 1 on PLAY to open the eight-sound list. Turn to scroll. With additional banks installed, use the standard Maschine program selector with numbered names instead.
- Save edits in your Maschine project. The MPC favourites keyboard and MPC preset slots are omitted. Changing the bank list can change program numbers.

![Oscillator page](screens/preview-3.png)
![Filter page](screens/preview-4.png)

## Installation

**Upgrading from 0.1.0** — Version 0.1.1 fixes the NI scanner crash during plug-in unload. Replace only `NODALRED2X.vst3/Contents/x86_64-linux/NODALRED2X.so`, keep your Resources folder and run Custom VSTs → RESCAN. The panel is unchanged.

1. Save your project, back up your card and unzip the **MaschinePlus.zip** release asset. Merge **Native Instruments** into the SD card root. Preserve the existing folder and its other contents.
2. Copy one private 524,288-byte Nord Lead 2X flash dump into `Native Instruments/VST/NODALRED2X.vst3/Contents/Resources/roms/`. Any filename ending in .bin works if the firmware passes n2xLib validation. A Nord Lead 1 or Lead 2 EPROM will not work. The ZIP contains no firmware. Keep your dump private.
3. Optionally add Nord single-dump .syx or .mid files to the adjacent `Resources/banks/` folder. Names embedded in dumps take precedence. For unnamed sounds use a matching .txt file with one name per line. Files load in filename order, split into banks of 99, with up to 63 extra banks. Fully reload the plug-in after changing banks or firmware.
4. Enable **Settings → System → Advanced → Custom VSTs → RESCAN**. In the first Sound slot choose **Instrument → VST3 → CreativeCave → NODALRED2X**. Allow several seconds for boot. Standard controls work without PANEL.
5. For PANEL, select **Custom Resources → EXPORT**. Open this release’s **Setup.html** on your computer, select the exported **Built-in/3.7.3** folder and generate your private setup ZIP. Update older CreativeCave overlays once. MINI-JV users should also select their existing catalog.tsv. Back up or manually merge any other overlays.
6. Merge the generated **Native Instruments** folder onto the card and choose **Custom Resources → RELOAD**. In plug-in view press button **4** for PANEL and **1** to return.

![Browser artwork](screens/overview.png)

## Panel navigation

| Button | Page | Controls |
|---|---|---|
| 2 | PLAY | Program, master, engine status, random, voice mode, glide and unison |
| 3 | CTRL | Bend, wheel, octave, auto glide, sustain and panic |
| 4 | OSC | Waveforms, pulse width, FM, mix, tuning and tracking |
| 5 | FILTER | Cutoff, resonance, mode, tracking, envelope amount, velocity, drive and sync |
| 6 | ENV | Filter and amplifier ADSR |
| 7 | MOD / LFO | Press again for LFO destinations, arpeggiator and range morph |
| 8 | MORPH | Press repeatedly for the other 24 signed morph offsets |

The page arrows also step through all ten pages. STATUS shows No ROM, Boot, Ready, Drops or Error. Drops indicates recent buffer starvation. Use one instance and reduce other processing if it appears.

![Envelope page](screens/preview-5.png)
![LFO and arpeggiator](screens/preview-7.png)
![Morph offsets](screens/preview-8.png)

## Performance

The stock 98.2 kHz emulation repeatedly missed audio deadlines on our Maschine+. This version plays the emulated output at 24.55 kHz, transposes incoming notes up 24 semitones to restore pitch and buffers about 35 ms of audio. The playable MIDI range is 0–103. Envelopes, glide and free modulation run slower, filter response and upper bandwidth change, and modulation tied to note number may differ. Host tempo is forwarded. Sync accuracy has not been verified.

A separate VST3 test host on Maschine+ played all eight starters at 48 kHz and INIT at 44.1, 88.2 and 96 kHz. Two short final runs showed no buffer underruns with 128-frame blocks. INIT at MIDI note 48 measured about 130.8 Hz. Projects with other instruments can still overload the device. Panel navigation was tested with simulated controller events. The previews are rendered from the panel assets.

## Build and credits

Run `sh build.sh` with CMake, Make, Python 3.9+, Zig 0.14.1, Cargo and Rust’s x86_64-unknown-linux-gnu target. Use a fresh target folder when switching toolchains. Run `python3 graphics.py` with Pillow and ImageMagick 7 to regenerate the graphics. The [shared controller scripts and offline installer](https://github.com/photogeen/creativecave-plugins) are maintained separately. The probe in examples accepts the .so path and --all. Add --silent for a firmware-free check.

Thank you to [sd88me](https://github.com/sd88me/mpc-vst-nodalred2x/tree/5889c12cfa182bc4fad5faf4be3bb323cbffe2df) for the MPC port, starter bank and parameter mapping, Dieter Mueller and the gearmulator contributors for the emulation, and theusualsuspects for the n2xTrancy skin and knob strip. The wide keyboard illustration was AI-generated. The original component notices are in [CREDITS](upstream/CREDITS.md). See also [vendored sources](upstream/src/VENDORED.md), [VST3 bindings](VST3-RS-LICENSE) and [Jost](artwork/OFL.txt).

CreativeCave changes, December 2026, include the VST3 host adapter, sample-rate and note conversion, DSP buffering, ROM validation, bank handling, build configuration and panel. Distributed under [GPL-3.0](LICENSE) with the bundled components retaining their respective licences. Firmware is excluded. Independent of Clavia, Native Instruments and Akai.
