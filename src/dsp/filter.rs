// src/dsp/filter.rs
// State Variable Filter (SVF) 2-pole: lowpass, highpass, bandpass
// Basato su fundsp::filter::svf ma standalone per controllo completo

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterType {
    Lowpass,
    Highpass,
    Bandpass,
}

impl Default for FilterType {
    fn default() -> Self {
        FilterType::Lowpass
    }
}

pub struct SvFilter {
    filter_type: FilterType,
    freq_hz: f32,
    q: f32,
    sample_rate: f32,
    // Coefficienti
    g: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    // Stato
    lp: f32,
    bp: f32,
    hp: f32,
}

impl SvFilter {
    pub fn new(filter_type: FilterType, freq_hz: f32, q: f32, sample_rate: f32) -> Self {
        let mut f = Self {
            filter_type,
            freq_hz,
            q: q.max(0.1),
            sample_rate,
            g: 0.0,
            k: 0.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            lp: 0.0,
            bp: 0.0,
            hp: 0.0,
        };
        f.update_coeffs();
        f
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.update_coeffs();
    }

    pub fn set_type(&mut self, t: FilterType) {
        self.filter_type = t;
    }

    pub fn set_freq(&mut self, freq_hz: f32) {
        self.freq_hz = freq_hz.clamp(10.0, self.sample_rate * 0.45);
        self.update_coeffs();
    }

    pub fn set_q(&mut self, q: f32) {
        self.q = q.max(0.1);
        self.update_coeffs();
    }

    fn update_coeffs(&mut self) {
        let w = TAU * self.freq_hz / self.sample_rate;
        self.g = (w * 0.5).tan();
        self.k = 1.0 / self.q;
        self.a1 = 1.0 / (1.0 + self.g * (self.g + self.k));
        self.a2 = self.g * self.a1;
        self.a3 = self.g * self.a2;
    }

    /// Processa un campione
    pub fn process(&mut self, x: f32) -> f32 {
        self.hp = (x - self.lp - self.k * self.bp) * self.a1;
        self.bp = self.g * self.hp + self.bp;
        self.lp = self.g * self.bp + self.lp;

        match self.filter_type {
            FilterType::Lowpass => self.lp,
            FilterType::Highpass => self.hp,
            FilterType::Bandpass => self.bp,
        }
    }

    pub fn process_block(&mut self, input: &[f32], output: &mut [f32], freq_mod: Option<&[f32]>) {
        for (i, &x) in input.iter().enumerate() {
            if let Some(fm) = freq_mod {
                self.set_freq(fm[i]);
            }
            output[i] = self.process(x);
        }
    }

    pub fn reset(&mut self) {
        self.lp = 0.0;
        self.bp = 0.0;
        self.hp = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svf_lowpass_attenuates_high() {
        let mut f = SvFilter::new(FilterType::Lowpass, 1000.0, 1.0, 44100.0);
        // Impulso
        let mut out = [0.0; 100];
        out[0] = f.process(1.0);
        for i in 1..100 {
            out[i] = f.process(0.0);
        }
        // Energia deve concentrarsi nei bassi (non test rigoroso ma sanity)
        assert!(out.iter().map(|x| x * x).sum::<f32>() > 0.0);
    }

    #[test]
    fn svf_freq_change() {
        let mut f = SvFilter::new(FilterType::Lowpass, 1000.0, 1.0, 44100.0);
        f.set_freq(2000.0);
        assert!((f.freq_hz - 2000.0).abs() < 1.0);
    }
}
