# DenseKick

[![Build Status](https://github.com/tatopenn-cell/Dense-Kick/actions/workflows/build.yml/badge.svg)](https://github.com/tatopenn-cell/Dense-Kick/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org)
[![VST3](https://img.shields.io/badge/VST3-supported-blue.svg)](https://github.com/steinbergmedia/vst3sdk)
[![CLAP](https://img.shields.io/badge/CLAP-supported-green.svg)](https://github.com/free-audio/clap)


**Kick drum synthesizer with Dense-Armor safety primitives** — VST3 / CLAP / Standalone

Built with Rust + `nih-plug`, DSP from `fundsp`, safety primitives ported from Python [Dense-Armor](https://github.com/tatopenn-cell/Dense-Armor).

## Features

- **Synthesis**: Sine/Pulse/Triangle/Saw oscillator + exponential pitch envelope + ADSR amp envelope
- **Filter**: 2-pole State Variable Filter (Lowpass/Highpass/Bandpass) with frequency modulation
- **Noise**: White/Pink noise generator with dedicated envelope
- **Safety Guard (Dense-Armor)**: DC block, soft clip, HealthMonitor (RMS drift detection), AnomalyGate
- **8 Presets**: 808, 909, Acoustic, Hard, Soft, Long, Clicky, Sub
- **MIDI**: Note-on triggers kick with pitch tracking + velocity sensitivity
- **Formats**: VST3, CLAP, Standalone (Linux/Windows/macOS)

## Quick Start (Download Binaries)

**No compilation needed** — download from [Releases](https://github.com/TUO-USERNAME/DenseKick/releases):

| Platform | Files |
|----------|-------|
| **Windows** | `DenseKick.vst3/`, `DenseKick.clap/`, `DenseKick.exe` |
| **Linux** | `DenseKick.vst3/`, `DenseKick.clap/`, `DenseKick-standalone` |
| **macOS** | `DenseKick.vst3/`, `DenseKick.clap/`, `DenseKick-standalone` |

### Install

- **VST3**: Copy `DenseKick.vst3` to your VST3 folder
  - Windows: `C:\Program Files\Common Files\VST3\`
  - Linux: `~/.vst3/` or `/usr/lib/vst3/`
  - macOS: `/Library/Audio/Plug-Ins/VST3/`
- **CLAP**: Copy `DenseKick.clap` to your CLAP folder
  - Windows: `C:\Program Files\Common Files\CLAP\`
  - Linux: `~/.clap/` or `/usr/lib/clap/`
  - macOS: `/Library/Audio/Plug-Ins/CLAP/`
- **Standalone**: Run the executable directly

## Build from Source

### Requirements

- Rust 1.75+ (`rustup`)
- **Linux**: `libasound2-dev libwebkit2gtk-4.0-dev libgtk-3-dev libx11-dev libxrandr-dev libxinerama-dev libxcursor-dev libxi-dev libgl1-mesa-dev clang lld llvm`
- **Windows**: Visual Studio 2022 + Windows 10 SDK (MSVC toolchain)
- **macOS**: Xcode Command Line Tools

### Build

```bash
git clone https://github.com/TUO-USERNAME/DenseKick.git
cd DenseKick
cargo build --release --features vst3,clap,standalone
```

### Output

```
target/release/vst3/DenseKick.vst3/      # VST3 plugin
target/release/clap/DenseKick.clap/      # CLAP plugin
target/release/dense_kick                # Standalone (Linux/macOS)
target/release/dense_kick.exe            # Standalone (Windows)
```

## Parameters

| Section | Parameter | Range | Default |
|---------|-----------|-------|---------|
| **Pitch** | Start Freq | 20–200 Hz | 110 |
| | Drop | 0–48 st | 24 |
| | Pitch Decay | 1–500 ms | 8 |
| **Amp Env** | Attack | 0.01–20 ms | 1 |
| | Decay | 20–2000 ms | 300 |
| | Release | 5–500 ms | 50 |
| **Filter** | Frequency | 50–10000 Hz | 3000 |
| | Q | 0.1–10 | 2.5 |
| | Env Amount | 0–100% | 60% |
| **Noise** | Type | White/Pink | White |
| | Mix | 0–50% | 15% |
| | Decay | 10–1000 ms | 80 |
| **Output** | Drive | -24 to +24 dB | +3 dB |
| | Output Gain | -24 to +12 dB | -2 dB |
| **Safety** | Enabled | On/Off | On |

## Dense-Armor Safety Primitives

Ported from Python `dense_armor.roles.safety`:

- **HealthMonitor**: Tracks RMS moving average over window (default 100 samples), classifies state:
  - `WarmingUp` (first 20 samples)
  - `Nominal` (within 2× baseline)
  - `Drifting` (2–5× baseline)
  - `Degraded` (>5× baseline)
- **SafetyGuard**: Per-sample processing chain:
  1. DC block (1-pole highpass, α=0.995)
  2. Soft clip (tanh) at max_peak (default 0.99)
  3. HealthMonitor update
  4. AnomalyGate: sudden jump >3.0 → fallback to last good sample
- **Stats exposed**: Health state, clipped count, anomaly count

## Presets

| Preset | Character |
|--------|-----------|
| **808** | Long sub, slow pitch drop, no noise |
| **909** | Classic punchy, clicky attack, filtered noise |
| **Acoustic** | Natural kick, pink noise body |
| **Hard** | Distorted, fast pitch, high drive |
| **Soft** | Round, gentle, low freq |
| **Long** | Extended tail, sub-heavy |
| **Clicky** | Sharp attack, high freq click |
| **Sub** | Pure sine sub-bass |

## License

MIT — see [LICENSE](LICENSE)

## Credits

- DSP framework: [`fundsp`](https://github.com/ocharles/fundsp)
- Plugin framework: [`nih-plug`](https://github.com/robbert-vdh/nih-plug)
- Safety primitives: [Dense-Armor](https://github.com/tatopenn-cell/Dense-Armor)
- GUI: [`vizia`](https://github.com/vizia/vizia) via `nih-plug-vizia`

---

**Made for REAPER, Bitwig, Ableton, and any VST3/CLAP host.**