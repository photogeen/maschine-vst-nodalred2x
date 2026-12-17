# NODALRED2X for Maschine+

CreativeCave’s standalone Maschine+ port of [NodalRed2x for MPC by sd88me](https://github.com/sd88me/mpc-vst-nodalred2x). It runs your own Nord Lead 2X firmware in [gearmulator](https://github.com/dsp56300/gearmulator), with a Linux VST3 interface and ten pages built for Maschine’s two displays and eight encoders.

**Experimental release · NativeOS 2.4 · Maschine 3.7.3 · Your own 512 KiB Nord Lead 2X flash dump required.** The reduced internal playback rate changes timing and tone. Read [Performance](#performance) before installing.

[Download NODALRED2X-0.1.5-MaschinePlus.zip](https://github.com/photogeen/maschine-vst-nodalred2x/releases/download/v0.1.5/NODALRED2X-0.1.5-MaschinePlus.zip) · [CreativeCave instruments](https://photogeen.github.io/creativecave-plugins/)

![PLAY panel with separate bank and preset controls](screens/preview-1.png)

## Sounds and controls

Start with INIT, SAW LEAD, PULSE BASS, SOFT PAD, PLUCK, SYNC SWEEP, RING BELL or ACID. Try SYNC SWEEP with oscillator 2 pitch, or change the filter type and resonance on ACID. Switch RANDOM from Off to Random for another program. Turn it back to Off before rolling again.

- Two oscillators, pulse width, FM, sync, ring modulation, multimode filter and distortion.
- Three envelopes, two LFOs, arpeggiator, unison, glide, pitch bend, sustain and 25 morph offsets.
- On PLAY touch **1 BANK** or **2 PRESET** to open a seven-row list on the left display. Turn to scroll. The current item stays highlighted. Release to dismiss. Hold Shift for finer movement.
- BANK changes quickly and starts the next bank at its first program. PRESET moves one slot at a time within the current bank. **3 MASTER** controls output level.
- Save edits in your Maschine project. The MPC favourites keyboard and MPC preset slots are omitted. Changing the bank list can change program numbers.

![Oscillator page](screens/preview-3.png)
![Filter page](screens/preview-4.png)

### BANK and PRESET on PLAY

| BANK · full set installed | PRESET · built-in starters |
|---|---|
| ![Bank selection](screens/bank-list.png) | ![Starter programs](screens/starter-list.png) |
| **PRESET · Nord factory titles** | **PRESET · generated Sound Card descriptions** |
| ![Factory titles](screens/factory-list.png) | ![Sound Card programs](screens/preset-list.png) |

## Installation

**Upgrading to 0.1.5** — Keep your ROM and banks. Merge the VST3 and run the new Setup.html once to replace the old shared PANEL. Save and restart Maschine+. The first three parameter IDs are unchanged from 0.1.4. If you have old generated .txt labels, move them outside the banks folder before replacing a bank. Keep your own intentional name overrides.

1. Save your project, back up your card and unzip the **MaschinePlus.zip** release asset. Merge **Native Instruments** into the SD card root. Preserve the existing folder and its other contents.
2. Copy one private 524,288-byte Nord Lead 2X flash dump into `Native Instruments/VST/NODALRED2X.vst3/Contents/Resources/roms/`. Any filename ending in .bin works if the firmware passes n2xLib validation. A Nord Lead 1 or Lead 2 EPROM will not work. The ZIP contains no firmware. Keep your dump private.
3. [Import the original Nord Lead 2 programs](#import-nord-lead-2-programs) or add your own single-dump .syx or .mid files to the adjacent `Resources/banks/` folder. Names embedded in dumps take precedence. For unnamed sounds use a matching .txt file with one name per line. Files load in filename order, split into banks of 99, with up to 63 extra banks. Fully reload the plug-in after changing banks or firmware.
4. Enable **Settings → System → Advanced → Custom VSTs → RESCAN**. In the first Sound slot choose **Instrument → VST3 → CreativeCave → NODALRED2X**. Allow several seconds for boot. Standard controls work without PANEL.
5. For PANEL, select **Custom Resources → EXPORT**. Open this release’s **Setup.html** on your computer, select the exported **Built-in/3.7.3** folder and generate your private setup ZIP. Update older CreativeCave overlays once. MINI-JV users should also select their existing catalog.tsv. Back up or manually merge any other overlays.
6. Merge the generated **Native Instruments** folder onto the card and choose **Custom Resources → RELOAD**. In plug-in view press button **4** for PANEL and **1** to return.

![Browser artwork](screens/overview.png)

## Import Nord Lead 2 programs

The firmware runs the synth. Program files supply the additional sounds. Get both free archives from [Nord’s official Nord Lead 2 downloads](https://www.nordkeyboards.com/legacy-products/nord-lead-2/downloads/) under **Nord Lead 2 Factory Sounds**. The SD ZIP includes the eight starters. Download the Nord files separately.

| Download | Files to copy after unzipping | Single programs |
|---|---|---:|
| [Nord Lead 2 Factory Bank](https://www.nordkeyboards.com/wt/documents/708/Nord%20Lead%202%20Factory%20Bank.zip) | `internal.mid` | 40 |
| [Nord Lead 2 Sound Card 1–4](https://www.nordkeyboards.com/wt/documents/709/Nord%20Lead%202%20Sound%20Card%201-4.zip) | `n2lib1b1.mid` … `n2lib4b3.mid` (three b1/b2/b3 files from each of four folders) | 12 × 99 |

1. Save the project and shut down Maschine+ before removing its card.
2. On the SD card open `Native Instruments/VST/NODALRED2X.vst3/Contents/Resources/banks/`. On macOS, right-click the .vst3 bundle and choose **Show Package Contents**. Create `banks` if missing.
3. Copy the desired .mid files directly into `banks`. Filenames determine the sort order. Subfolders and ZIPs are skipped. Leave out `*pf.mid` performance files. Embedded drum kits are skipped. The .bin firmware stays in the sibling `roms` folder. No MIDI transfer or conversion is required.
4. Reinsert the card and start Maschine+. Load **Instrument → VST3 → CreativeCave → NODALRED2X**. Open **PLAY** and use encoder 1 for BANK and 2 for PRESET. Adding only banks requires no new panel export.

With both archives the selector has **14 banks and 1,236 entries**. Some programs repeat. STARTERS contains eight sounds and NL2 Factory contains 40. Card 1 B1 through Card 4 B3 contain 99 programs each. For example, choose Card 2 B3 and Program 04 for card 2, bank 3, program 4. You can install any subset. Back up your list before changing it because adding files can shift automation. The bank list follows the files you actually installed.

### How names work

On PLAY, touch BANK or PRESET to see the seven-row list. The label under the knob may be shortened. The list retains up to 22 characters per program. The plug-in resolves each name in this order.

1. An embedded title in a named single dump.
2. A matching UTF-8 text file beside the bank. For example, put `Studio.txt` beside `Studio.syx`. Use one line per valid single, including blank lines to let automatic naming take over. Keep the text file in sync when replacing or reordering sounds.
3. An exact match to one of the 40 Nord Lead 2 RAM programs, using the decoded sound bytes. The titles come from the [Nord Lead 2 English manual, page 101](https://www.nordkeyboards.com/legacy-products/nord-lead-2/downloads/).
4. A short description based on the oscillator mix, filter, playing mode and envelope. Descriptions can repeat. The program number identifies the slot.

Complete factory and Sound Card banks are recognized by their contents even after a rename. Other banks use the filename, with a suffix for each group of 99. A restart after changing files rebuilds the list without another export. The controller writes a temporary local name index to `/tmp/creativecave-nodalred2x-v1.tsv`. If PANEL cannot read it, the VST3 still reports the selected name. Unvisited rows may then show numbers.

## Panel navigation

| Button | Page | Controls |
|---|---|---|
| 2 | PLAY | Bank, preset, master, random, voice mode, glide and unison |
| 3 | CTRL | Bend, wheel, octave, auto glide, sustain and panic |
| 4 | OSC | Waveforms, pulse width, FM, mix, tuning and tracking |
| 5 | FILTER | Cutoff, resonance, mode, tracking, envelope amount, velocity, drive and sync |
| 6 | ENV | Filter and amplifier ADSR |
| 7 | MOD / LFO | Press again for LFO destinations, arpeggiator and range morph |
| 8 | MORPH | Press repeatedly for the other 24 signed morph offsets |

The page arrows also step through all ten pages. Use one instance and reduce other processing if you hear dropouts.

## Performance

The stock 98.2 kHz emulation repeatedly missed audio deadlines on our Maschine+. This version plays the emulated output at 24.55 kHz, transposes incoming notes up 24 semitones to restore pitch and buffers about 35 ms of audio. The playable MIDI range is 0–103. Envelopes, glide and free modulation run slower, filter response and upper bandwidth change, and modulation tied to note number may differ. Host tempo is forwarded. Sync accuracy has not been verified.

A separate VST3 test host on Maschine+ played all eight starters at 48 kHz and INIT at 44.1, 88.2 and 96 kHz. Two short final runs showed no buffer underruns with 128-frame blocks. INIT at MIDI note 48 measured about 130.8 Hz. Projects with other instruments can still overload the device. The 0.1.4 probe verified all 1,236 positions and migrated legacy state with the full set of banks. Panel navigation was tested with simulated controller events. The import test enumerated 1,236 entries, and the 0.1.4 test host played adjacent programs forward and backward in Starters, NL2 Factory and the first sound card bank at 48 kHz. Within each bank the test changed only PRESET. With 0.1.5 the separate test host verified labels for the full library, one renamed card, a single program and a split custom bank. PANEL list checks used simulated controls. The previews are rendered from the panel assets.

## Build and credits

Run `sh build.sh` with CMake, Make, Python 3.9+, Zig 0.14.1, Cargo and Rust’s x86_64-unknown-linux-gnu target. Use a fresh target folder when switching toolchains. Run `python3 graphics.py` with Pillow and ImageMagick 7 to regenerate the graphics. The [shared controller scripts and offline installer](https://github.com/photogeen/creativecave-plugins) are maintained separately. The probe in examples accepts the .so path and --all. Add --silent for a firmware-free check.

Thank you to [sd88me](https://github.com/sd88me/mpc-vst-nodalred2x/tree/5889c12cfa182bc4fad5faf4be3bb323cbffe2df) for the MPC port, starter bank and parameter mapping, Dieter Mueller and the gearmulator contributors for the emulation, and theusualsuspects for the n2xTrancy skin and knob strip. The wide keyboard illustration was AI-generated. The original component notices are in [CREDITS](upstream/CREDITS.md). See also [vendored sources](upstream/src/VENDORED.md), [VST3 bindings](VST3-RS-LICENSE) and [Jost](artwork/OFL.txt).

CreativeCave changes, December 2026, include the VST3 host adapter, sample-rate and note conversion, DSP buffering, ROM validation, bank handling, build configuration and panel. Distributed under [GPL-3.0](LICENSE) with the bundled components retaining their respective licences. Firmware is excluded. Independent of Clavia, Native Instruments and Akai.
