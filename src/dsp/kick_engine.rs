// src/dsp/kick_engine.rs
// Catena completa: Osc → PitchEnv → AmpEnv → Filter (freq modulata) → Noise → Safety → Output

use crate::dsp::{
    AdsrEnvelope, FilterType, Health, NoiseEnvelope, NoiseGenerator, NoiseType, OscType,
    Oscillator, SafetyGuard, SvFilter,
};

pub struct KickEngine {
    sample_rate: f32,
    // Componenti DSP
    osc: Oscillator,
    pitch_env: AdsrEnvelope,
    amp_env: AdsrEnvelope,
    filter: SvFilter,
    noise_gen: NoiseGenerator,
    noise_env: NoiseEnvelope,
    safety: SafetyGuard,
    // Parametri (aggiornabili real-time)
    pitch_start_hz: f32,
    pitch_drop_semitones: f32,
    pitch_decay_ms: f32,
    filter_freq_hz: f32,
    filter_q: f32,
    filter_env_amount: f32,
    noise_mix: f32,
    noise_decay_ms: f32,
    noise_type: NoiseType,
    drive_gain: f32,
    output_gain: f32,
    enable_safety: bool,
    // Stato per pitch curve
    pitch_curve: Vec<f32>,
    pitch_curve_pos: usize,
    // Velocity corrente
    velocity: f32,
}

impl KickEngine {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            osc: Oscillator::new(OscType::Sine, sample_rate),
            pitch_env: AdsrEnvelope::new(0.5, 10.0, 0.0, 5.0, sample_rate),
            amp_env: AdsrEnvelope::new(1.0, 300.0, 0.0, 50.0, sample_rate),
            filter: SvFilter::new(FilterType::Lowpass, 2000.0, 1.0, sample_rate),
            noise_gen: NoiseGenerator::new(NoiseType::White, sample_rate),
            noise_env: NoiseEnvelope::new(0.1, 100.0, sample_rate),
            safety: SafetyGuard::new(sample_rate),
            // Default params (909-ish)
            pitch_start_hz: 110.0,
            pitch_drop_semitones: 24.0,
            pitch_decay_ms: 8.0,
            filter_freq_hz: 3000.0,
            filter_q: 2.5,
            filter_env_amount: 0.6,
            noise_mix: 0.15,
            noise_decay_ms: 80.0,
            noise_type: NoiseType::White,
            drive_gain: 10_f32.powf(3.0 / 20.0),   // 3 dB
            output_gain: 10_f32.powf(-2.0 / 20.0), // -2 dB
            enable_safety: true,
            pitch_curve: Vec::new(),
            pitch_curve_pos: 0,
            velocity: 1.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.osc.set_sample_rate(sr);
        self.pitch_env.set_sample_rate(sr);
        self.amp_env.set_sample_rate(sr);
        self.filter.set_sample_rate(sr);
        self.noise_gen.set_sample_rate(sr);
        self.noise_env.set_sample_rate(sr);
        // SafetyGuard non ha sample_rate nei parametri, ma se serve si può aggiungere
        self.rebuild_pitch_curve();
    }

    // --- Parametri runtime (chiamati da Plugin params) ---
    pub fn set_pitch_start(&mut self, hz: f32) {
        self.pitch_start_hz = hz.clamp(20.0, 200.0);
        self.rebuild_pitch_curve();
    }
    pub fn set_pitch_drop(&mut self, semitones: f32) {
        self.pitch_drop_semitones = semitones.clamp(0.0, 48.0);
        self.rebuild_pitch_curve();
    }
    pub fn set_pitch_decay(&mut self, ms: f32) {
        self.pitch_decay_ms = ms.clamp(1.0, 500.0);
        self.pitch_env.set_decay_ms(ms);
        self.rebuild_pitch_curve();
    }
    pub fn set_attack(&mut self, ms: f32) {
        self.amp_env.set_attack_ms(ms);
    }
    pub fn set_decay(&mut self, ms: f32) {
        self.amp_env.set_decay_ms(ms);
    }
    pub fn set_release(&mut self, ms: f32) {
        self.amp_env.set_release_ms(ms);
    }
    pub fn set_filter_freq(&mut self, hz: f32) {
        self.filter_freq_hz = hz.clamp(50.0, 10000.0);
        self.filter.set_freq(hz);
    }
    pub fn set_filter_q(&mut self, q: f32) {
        self.filter_q = q.clamp(0.1, 10.0);
        self.filter.set_q(q);
    }
    pub fn set_filter_env_amount(&mut self, amt: f32) {
        self.filter_env_amount = amt.clamp(0.0, 1.0);
    }
    pub fn set_noise_mix(&mut self, mix: f32) {
        self.noise_mix = mix.clamp(0.0, 1.0);
    }
    pub fn set_noise_decay(&mut self, ms: f32) {
        self.noise_decay_ms = ms.clamp(1.0, 2000.0);
        self.noise_env.set_decay_ms(ms);
    }
    pub fn set_noise_type(&mut self, t: NoiseType) {
        self.noise_type = t;
        self.noise_gen.set_type(t);
    }
    pub fn set_drive_db(&mut self, db: f32) {
        self.drive_gain = 10_f32.powf(db.clamp(-24.0, 24.0) / 20.0);
    }
    pub fn set_output_gain_db(&mut self, db: f32) {
        self.output_gain = 10_f32.powf(db.clamp(-24.0, 12.0) / 20.0);
    }
    pub fn set_safety_enabled(&mut self, enabled: bool) {
        self.enable_safety = enabled;
    }

    fn rebuild_pitch_curve(&mut self) {
        // Pre-calcola curva pitch per 2 secondi max
        let max_samples = (2.0 * self.sample_rate) as usize;
        self.pitch_curve = self.osc.pitch_curve(
            self.pitch_start_hz,
            self.pitch_drop_semitones,
            self.pitch_decay_ms,
            max_samples,
        );
    }

    /// Trigger nuovo kick (chiamato su note-on MIDI)
    pub fn trigger(&mut self, velocity: f32) {
        self.velocity = velocity.clamp(0.0, 1.0);
        self.pitch_curve_pos = 0;
        self.pitch_env.trigger();
        self.amp_env.trigger();
        self.noise_env.trigger();
    }

    /// Processa un campione (chiamato in process() per-sample)
    pub fn process_sample(&mut self) -> f32 {
        // Pitch envelope value (0..1)
        let pitch_env_val = self.pitch_env.next_sample();

        // Frequenza corrente dalla curva precalcolata
        let freq = if self.pitch_curve_pos < self.pitch_curve.len() {
            self.pitch_curve[self.pitch_curve_pos]
        } else {
            // Dopo la curva: frequenza finale
            self.pitch_start_hz * 2.0_f32.powf(-self.pitch_drop_semitones / 12.0)
        };
        self.pitch_curve_pos += 1;

        // Oscillatore
        let osc_out = self.osc.next_sample(freq);

        // Amp envelope
        let amp = self.amp_env.next_sample() * self.velocity;

        // Filter con freq modulata da pitch envelope
        let filter_freq = self.filter_freq_hz * (1.0 + self.filter_env_amount * pitch_env_val);
        self.filter.set_freq(filter_freq);
        let filtered = self.filter.process(osc_out * amp);

        // Noise
        let noise_amp = self.noise_env.next_sample() * self.velocity * self.noise_mix;
        let noise_out = self.noise_gen.next_sample() * noise_amp;

        // Mix
        let mut mixed = filtered + noise_out;

        // Drive
        mixed *= self.drive_gain;

        // Safety guard
        if self.enable_safety {
            mixed = self.safety.process(mixed);
        }

        // Output gain
        mixed * self.output_gain
    }

    /// Processa blocco (per efficienza, chiama process_sample in loop)
    pub fn process_block(&mut self, output: &mut [f32]) {
        for x in output.iter_mut() {
            *x = self.process_sample();
        }
    }

    pub fn reset(&mut self) {
        self.osc.reset();
        self.pitch_env.reset();
        self.amp_env.reset();
        self.filter.reset();
        self.noise_gen.reset();
        self.noise_env.reset();
        self.safety.reset();
        self.pitch_curve_pos = 0;
        self.velocity = 1.0;
    }

    // --- Getter per UI/debug ---
    pub fn safety_health(&self) -> Health {
        self.safety.health()
    }
    pub fn safety_clipped(&self) -> u32 {
        self.safety.n_clipped()
    }
    pub fn safety_anomalies(&self) -> u32 {
        self.safety.n_anomalies()
    }
    pub fn is_active(&self) -> bool {
        self.amp_env.is_active() || self.noise_env.is_active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kick_engine_trigger_process() {
        let mut eng = KickEngine::new(44100.0);
        eng.trigger(1.0);
        let mut buf = [0.0; 100];
        eng.process_block(&mut buf);
        assert!(buf.iter().any(|&x| x != 0.0));
    }

    #[test]
    fn kick_engine_velocity_scaling() {
        let mut eng = KickEngine::new(44100.0);
        eng.trigger(0.5);
        let mut buf1 = [0.0; 100];
        eng.process_block(&mut buf1);

        eng.trigger(1.0);
        let mut buf2 = [0.0; 100];
        eng.process_block(&mut buf2);

        let rms1: f32 = buf1.iter().map(|x| x * x).sum::<f32>().sqrt();
        let rms2: f32 = buf2.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!(rms2 > rms1); // velocity 1.0 > 0.5
    }
}
