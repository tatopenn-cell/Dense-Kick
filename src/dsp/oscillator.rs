// src/dsp/oscillator.rs
// Oscillatore per kick: sine/pulse/triangle/saw + pitch envelope esponenziale

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OscType {
    Sine,
    Pulse,
    Triangle,
    Saw,
}

impl Default for OscType {
    fn default() -> Self {
        OscType::Sine
    }
}

pub struct Oscillator {
    osc_type: OscType,
    sample_rate: f32,
    phase: f32,
}

impl Oscillator {
    pub fn new(osc_type: OscType, sample_rate: f32) -> Self {
        Self {
            osc_type,
            sample_rate,
            phase: 0.0,
        }
    }

    pub fn set_type(&mut self, t: OscType) {
        self.osc_type = t;
    }
    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
    }
    pub fn reset(&mut self) {
        self.phase = 0.0;
    }

    /// Genera un campione alla frequenza data (Hz)
    pub fn next_sample(&mut self, freq_hz: f32) -> f32 {
        self.phase += freq_hz / self.sample_rate;
        self.phase -= self.phase.floor(); // wrap [0,1)
        match self.osc_type {
            OscType::Sine => (TAU * self.phase).sin(),
            OscType::Pulse => {
                if self.phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            OscType::Triangle => 2.0 * (2.0 * self.phase - 1.0).abs() - 1.0,
            OscType::Saw => 2.0 * self.phase - 1.0,
        }
    }

    /// Pitch envelope esponenziale: start_hz -> end_hz in decay_ms
    /// Restituisce array di frequenze per block processing
    pub fn pitch_curve(
        &self,
        start_hz: f32,
        drop_semitones: f32,
        decay_ms: f32,
        n_samples: usize,
    ) -> Vec<f32> {
        let end_hz = start_hz * 2.0_f32.powf(-drop_semitones / 12.0);
        let decay_samples = (decay_ms * self.sample_rate / 1000.0).max(1.0) as usize;
        let mut curve = Vec::with_capacity(n_samples);
        for i in 0..n_samples {
            let t = (i as f32 / decay_samples as f32).min(1.0);
            // Curva esponenziale
            let freq = start_hz * (end_hz / start_hz).powf(t);
            curve.push(freq);
        }
        curve
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_sine_range() {
        let mut o = Oscillator::new(OscType::Sine, 44100.0);
        for _ in 0..1000 {
            let s = o.next_sample(440.0);
            assert!(s >= -1.0 && s <= 1.0);
        }
    }

    #[test]
    fn osc_pitch_curve_monotonic() {
        let o = Oscillator::new(OscType::Sine, 44100.0);
        let curve = o.pitch_curve(100.0, 24.0, 50.0, 100);
        assert!(curve[0] > curve[99]); // decade
        assert!((curve[0] - 100.0).abs() < 0.1);
    }
}
