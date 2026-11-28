// src/lib.rs
// DenseKick: Kick drum synthesizer con primitive Dense-Armor (HealthMonitor, SafetyGuard)
// Compila come VST3, CLAP, Standalone

use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use std::sync::Arc;

mod dsp;
mod gui;
mod params;

use crate::dsp::{Health, KickEngine, NoiseType};
use crate::gui::DenseKickGui;
use crate::params::{KickParams, NoiseTypeParam, PresetParam};

/// Struttura principale del plugin
pub struct DenseKick {
    params: Arc<KickParams>,
    engine: KickEngine,
    // Per gestione preset change
    last_preset: PresetParam,
}

impl Default for DenseKick {
    fn default() -> Self {
        Self::new(Arc::new(KickParams::default()))
    }
}

impl Plugin for DenseKick {
    const NAME: &'static str = \"DenseKick\";
    const VENDOR: &'static str = \"DenseArmor\";
    const URL: &'static str = \"https://github.com/tatopenn-cell/Dense-Armor\";
    const EMAIL: &'static str = \"densearmor@example.com\";
    const VERSION: &'static str = \"0.1.0\";
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(2), // Stereo out (mono kick duplicato)
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(0),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
    ];
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn new(params: Arc<KickParams>) -> Self {
        let sample_rate = 44100.0; // Verra aggiornato in initialize
        let engine = KickEngine::new(sample_rate);
        // Applica preset default
        params.apply_preset(PresetParam::Kick909);
        Self {
            params: params.clone(),
            engine,
            last_preset: PresetParam::Kick909,
        }
    }

    fn initialize(&mut self, _audio_io: &AudioIO<Self>, buffer_config: &BufferConfig) {
        self.engine.set_sample_rate(buffer_config.sample_rate);
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut ProcessContext<Self::SysExMessage>,
    ) {
        // Gestione preset change
        let current_preset = self.params.preset.value();
        if current_preset != self.last_preset {
            self.params.apply_preset(current_preset);
            self.sync_engine_from_params();
            self.last_preset = current_preset;
        }

        // Sincronizza parametri che cambiano per-sample (automation)
        self.sync_engine_from_params();

        // Processa MIDI
        for event in context.transport().incoming_midi.iter() {
            match event.message {
                NoteEvent::NoteOn { note, velocity, .. } if velocity > 0 => {
                    // Scala pitch per nota MIDI (C1=36 -> ~65Hz, C2=48 -> ~130Hz)
                    let base_freq = 440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0);
                    self.engine.set_pitch_start(base_freq);
                    self.engine.trigger(velocity as f32 / 127.0);
                }
                NoteEvent::NoteOff { .. } => {
                    // Opzionale: release su note-off
                }
                _ => {}
            }
        }

        // Processa audio - usa channel 0 come output principale
        let num_channels = buffer.channels();
        if num_channels > 0 {
            let output = buffer.channel(0);
            self.engine.process_block(output);

            // Duplica a canale 2 (stereo)
            if num_channels > 1 {
                let ch1 = buffer.channel(0);
                let ch2 = buffer.channel(1);
                for (a, b) in ch1.iter().zip(ch2.iter_mut()) {
                    *b = *a;
                }
            }
        }

        // Clear input se presente (siamo synth)
        for channel_idx in 0..buffer.channels() {
            if let Some(channel) = buffer.channel(channel_idx) {
                for sample in channel.iter_mut() {
                    *sample = 0.0; // Ignora input
                }
            }
        }
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        Some(Box::new(DenseKickGui::new(self.params.clone())))
    }
}

impl DenseKick {
    /// Sincronizza engine dai parametri (chiamato ogni process block per automation)
    fn sync_engine_from_params(&mut self) {
        let p = &self.params;
        self.engine.set_pitch_start(p.pitch_start.value());
        self.engine.set_pitch_drop(p.pitch_drop.value());
        self.engine.set_pitch_decay(p.pitch_decay.value());
        self.engine.set_attack(p.attack.value());
        self.engine.set_decay(p.decay.value());
        self.engine.set_release(p.release.value());
        self.engine.set_filter_freq(p.filter_freq.value());
        self.engine.set_filter_q(p.filter_q.value());
        self.engine.set_filter_env_amount(p.filter_env_amt.value());
        self.engine.set_noise_mix(p.noise_mix.value());
        self.engine.set_noise_decay(p.noise_decay.value());
        self.engine.set_noise_type(p.noise_type.value().into());
        self.engine.set_drive_db(p.drive.value());
        self.engine.set_output_gain_db(p.output_gain.value());
        self.engine.set_safety_enabled(p.safety_enabled.value());
    }
}

// --- Entry points per formati ---
impl ClapPlugin for DenseKick {
    const CLAP_ID: &'static str = \"com.densearmor.densekick\";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some(\"Kick drum synthesizer with Dense-Armor safety primitives\");
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Drum,
        ClapFeature::Synthesizer,
    ];
}

impl Vst3Plugin for DenseKick {
    const VST3_CLASS_ID: [u8; 16] = *b\"DenseKickPlugin\"; // 16 bytes
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Drum,
        Vst3SubCategory::Synth,
    ];
}

nih_export_clap!(DenseKick);
nih_export_vst3!(DenseKick);
nih_export_standalone!(DenseKick);
