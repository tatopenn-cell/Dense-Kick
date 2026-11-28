// src/params.rs
// Parametri per nih-plug: FloatParam, EnumParam, BoolParam con range e smoothing

use crate::dsp::{FilterType, NoiseType, OscType};
use nih_plug::prelude::*;

#[derive(Params)]
pub struct KickParams {
    // --- Pitch ---
    #[id = "pitch_start"]
    pub pitch_start: FloatParam,

    #[id = "pitch_drop"]
    pub pitch_drop: FloatParam,

    #[id = "pitch_decay"]
    pub pitch_decay: FloatParam,

    // --- Amp Envelope ---
    #[id = "attack"]
    pub attack: FloatParam,

    #[id = "decay"]
    pub decay: FloatParam,

    #[id = "release"]
    pub release: FloatParam,

    // --- Filter ---
    #[id = "filter_freq"]
    pub filter_freq: FloatParam,

    #[id = "filter_q"]
    pub filter_q: FloatParam,

    #[id = "filter_env_amt"]
    pub filter_env_amt: FloatParam,

    // --- Noise ---
    #[id = "noise_mix"]
    pub noise_mix: FloatParam,

    #[id = "noise_decay"]
    pub noise_decay: FloatParam,

    #[id = "noise_type"]
    pub noise_type: EnumParam<NoiseTypeParam>,

    // --- Output ---
    #[id = "drive"]
    pub drive: FloatParam,

    #[id = "output_gain"]
    pub output_gain: FloatParam,

    // --- Safety ---
    #[id = "safety_enabled"]
    pub safety_enabled: BoolParam,

    // --- Preset ---
    #[id = "preset"]
    pub preset: EnumParam<PresetParam>,
}

// Wrapper per EnumParam (nih-plug richiede tipi che implementano Enum)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum NoiseTypeParam {
    #[name = "White"]
    White,
    #[name = "Pink"]
    Pink,
}

impl From<NoiseTypeParam> for NoiseType {
    fn from(p: NoiseTypeParam) -> Self {
        match p {
            NoiseTypeParam::White => NoiseType::White,
            NoiseTypeParam::Pink => NoiseType::Pink,
        }
    }
}

impl From<NoiseType> for NoiseTypeParam {
    fn from(t: NoiseType) -> Self {
        match t {
            NoiseType::White => NoiseTypeParam::White,
            NoiseType::Pink => NoiseTypeParam::Pink,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum PresetParam {
    #[name = "808"]
    Kick808,
    #[name = "909"]
    Kick909,
    #[name = "Acoustic"]
    Acoustic,
    #[name = "Hard"]
    Hard,
    #[name = "Soft"]
    Soft,
    #[name = "Long"]
    Long,
    #[name = "Clicky"]
    Clicky,
    #[name = "Sub"]
    Sub,
    #[name = "Custom"]
    Custom,
}

impl Default for KickParams {
    fn default() -> Self {
        Self {
            // Pitch
            pitch_start: FloatParam::new(
                "Pitch Start",
                110.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 200.0,
                    factor: 1.0,
                },
            )
            .with_unit(" Hz")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            pitch_drop: FloatParam::new(
                "Pitch Drop",
                24.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 48.0,
                },
            )
            .with_unit(" st")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            pitch_decay: FloatParam::new(
                "Pitch Decay",
                8.0,
                FloatRange::Skewed {
                    min: 1.0,
                    max: 500.0,
                    factor: 0.3,
                },
            )
            .with_unit(" ms")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            // Amp Env
            attack: FloatParam::new(
                "Attack",
                1.0,
                FloatRange::Skewed {
                    min: 0.01,
                    max: 20.0,
                    factor: 0.3,
                },
            )
            .with_unit(" ms")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            decay: FloatParam::new(
                "Decay",
                300.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 2000.0,
                    factor: 0.3,
                },
            )
            .with_unit(" ms")
            .with_smoother(SmoothingStyle::Linear(100.0)),

            release: FloatParam::new(
                "Release",
                50.0,
                FloatRange::Skewed {
                    min: 5.0,
                    max: 500.0,
                    factor: 0.3,
                },
            )
            .with_unit(" ms")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            // Filter
            filter_freq: FloatParam::new(
                "Filter Freq",
                3000.0,
                FloatRange::Skewed {
                    min: 50.0,
                    max: 10000.0,
                    factor: 0.3,
                },
            )
            .with_unit(" Hz")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            filter_q: FloatParam::new(
                "Filter Q",
                2.5,
                FloatRange::Linear {
                    min: 0.1,
                    max: 10.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(50.0)),

            filter_env_amt: FloatParam::new(
                "Filter Env Amt",
                0.6,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(50.0)),

            // Noise
            noise_mix: FloatParam::new(
                "Noise Mix",
                0.15,
                FloatRange::Linear { min: 0.0, max: 0.5 },
            )
            .with_smoother(SmoothingStyle::Linear(50.0)),

            noise_decay: FloatParam::new(
                "Noise Decay",
                80.0,
                FloatRange::Skewed {
                    min: 10.0,
                    max: 1000.0,
                    factor: 0.3,
                },
            )
            .with_unit(" ms")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            noise_type: EnumParam::new("Noise Type", NoiseTypeParam::White),

            // Output
            drive: FloatParam::new(
                "Drive",
                3.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            output_gain: FloatParam::new(
                "Output Gain",
                -2.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 12.0,
                },
            )
            .with_unit(" dB")
            .with_smoother(SmoothingStyle::Linear(50.0)),

            // Safety
            safety_enabled: BoolParam::new("Safety", true),

            // Preset
            preset: EnumParam::new("Preset", PresetParam::Kick909),
        }
    }
}

impl KickParams {
    /// Applica preset ai parametri (chiamato quando preset cambia)
    pub fn apply_preset(&self, preset: PresetParam) {
        match preset {
            PresetParam::Kick808 => {
                self.pitch_start.set_normalized(0.2); // ~60 Hz
                self.pitch_drop.set_normalized(0.75); // 36 st
                self.pitch_decay.set_normalized(0.1); // 50 ms
                self.attack.set_normalized(0.05); // 0.5 ms
                self.decay.set_normalized(0.4); // 800 ms
                self.release.set_normalized(0.2); // 100 ms
                self.filter_freq.set_normalized(0.01); // 150 Hz
                self.filter_q.set_normalized(0.06); // 0.7
                self.filter_env_amt.set_normalized(0.3);
                self.noise_mix.set_normalized(0.0);
                self.drive.set_normalized(0.56); // 6 dB
                self.output_gain.set_normalized(0.39); // -3 dB
            }
            PresetParam::Kick909 => {
                self.pitch_start.set_normalized(0.45); // 110 Hz
                self.pitch_drop.set_normalized(0.5); // 24 st
                self.pitch_decay.set_normalized(0.014); // 8 ms
                self.attack.set_normalized(0.001); // 0.1 ms
                self.decay.set_normalized(0.14); // 250 ms
                self.release.set_normalized(0.09); // 30 ms
                self.filter_freq.set_normalized(0.3); // 3000 Hz
                self.filter_q.set_normalized(0.25); // 2.5
                self.filter_env_amt.set_normalized(0.6);
                self.noise_mix.set_normalized(0.3); // 0.15
                self.noise_decay.set_normalized(0.07); // 80 ms
                self.drive.set_normalized(0.45); // 3 dB
                self.output_gain.set_normalized(0.42); // -2 dB
            }
            PresetParam::Acoustic => {
                self.pitch_start.set_normalized(0.3); // 80 Hz
                self.pitch_drop.set_normalized(0.25); // 12 st
                self.pitch_decay.set_normalized(0.058); // 30 ms
                self.attack.set_normalized(0.15); // 3 ms
                self.decay.set_normalized(0.19); // 400 ms
                self.release.set_normalized(0.15); // 80 ms
                self.filter_freq.set_normalized(0.075); // 800 Hz
                self.filter_q.set_normalized(0.09); // 1.0
                self.filter_env_amt.set_normalized(0.4);
                self.noise_mix.set_normalized(0.1); // 0.05
                self.noise_decay.set_normalized(0.19); // 200 ms
                self.noise_type.set_value(NoiseTypeParam::Pink);
            }
            PresetParam::Hard => {
                self.pitch_start.set_normalized(0.5); // 120 Hz
                self.pitch_drop.set_normalized(0.625); // 30 st
                self.pitch_decay.set_normalized(0.008); // 5 ms
                self.attack.set_normalized(0.0005); // 0.05 ms
                self.decay.set_normalized(0.065); // 150 ms
                self.release.set_normalized(0.03); // 20 ms
                self.filter_freq.set_normalized(0.4); // 4000 Hz
                self.filter_q.set_normalized(0.3); // 3.0
                self.filter_env_amt.set_normalized(0.8);
                self.noise_mix.set_normalized(0.4); // 0.2
                self.noise_decay.set_normalized(0.04); // 50 ms
                self.drive.set_normalized(0.75); // 12 dB
                self.output_gain.set_normalized(0.25); // -6 dB
            }
            PresetParam::Soft => {
                self.pitch_start.set_normalized(0.15); // 50 Hz
                self.pitch_drop.set_normalized(0.375); // 18 st
                self.pitch_decay.set_normalized(0.158); // 80 ms
                self.attack.set_normalized(0.25); // 5 ms
                self.decay.set_normalized(0.3); // 600 ms
                self.release.set_normalized(0.29); // 150 ms
                self.filter_freq.set_normalized(0.035); // 400 Hz
                self.filter_q.set_normalized(0.04); // 0.5
                self.filter_env_amt.set_normalized(0.2);
                self.noise_mix.set_normalized(0.0);
                self.drive.set_normalized(0.15); // -3 dB
            }
            PresetParam::Long => {
                self.pitch_start.set_normalized(0.175); // 55 Hz
                self.pitch_drop.set_normalized(0.5); // 24 st
                self.pitch_decay.set_normalized(0.4); // 200 ms
                self.attack.set_normalized(0.1); // 2 ms
                self.decay.set_normalized(0.75); // 1500 ms
                self.release.set_normalized(0.58); // 300 ms
                self.filter_freq.set_normalized(0.055); // 600 Hz
                self.filter_q.set_normalized(0.07); // 0.8
                self.filter_env_amt.set_normalized(0.3);
                self.noise_mix.set_normalized(0.06); // 0.03
                self.noise_decay.set_normalized(0.49); // 500 ms
                self.noise_type.set_value(NoiseTypeParam::Pink);
            }
            PresetParam::Clicky => {
                self.pitch_start.set_normalized(0.65); // 150 Hz
                self.pitch_drop.set_normalized(0.375); // 18 st
                self.pitch_decay.set_normalized(0.004); // 3 ms
                self.attack.set_normalized(0.0001); // 0.01 ms
                self.decay.set_normalized(0.03); // 80 ms
                self.release.set_normalized(0.01); // 10 ms
                self.filter_freq.set_normalized(0.6); // 6000 Hz
                self.filter_q.set_normalized(0.4); // 4.0
                self.filter_env_amt.set_normalized(0.9);
                self.noise_mix.set_normalized(0.6); // 0.3
                self.noise_decay.set_normalized(0.02); // 30 ms
                self.drive.set_normalized(0.56); // 6 dB
                self.output_gain.set_normalized(0.33); // -4 dB
            }
            PresetParam::Sub => {
                self.pitch_start.set_normalized(0.075); // 35 Hz
                self.pitch_drop.set_normalized(0.25); // 12 st
                self.pitch_decay.set_normalized(0.2); // 100 ms
                self.attack.set_normalized(0.05); // 1 ms
                self.decay.set_normalized(0.5); // 1000 ms
                self.release.set_normalized(0.39); // 200 ms
                self.filter_freq.set_normalized(0.005); // 100 Hz
                self.filter_q.set_normalized(0.04); // 0.5
                self.filter_env_amt.set_normalized(0.1);
                self.noise_mix.set_normalized(0.0);
            }
            PresetParam::Custom => {
                // Non fare nulla - utente ha parametri custom
            }
        }
    }
}
