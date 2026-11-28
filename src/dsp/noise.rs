// src/dsp/noise.rs
// Generatore rumore bianco/rosa con envelope dedicato

use rand::Rng;
use rand_distr::{Distribution, Normal};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseType {
    White,
    Pink,
}

impl Default for NoiseType {
    fn default() -> Self {
        NoiseType::White
    }
}

pub struct NoiseGenerator {
    noise_type: NoiseType,
    sample_rate: f32,
    // Stato per pink noise (Paul Kellet approx)
    pink_state: [f32; 7],
    // RNG
    rng: rand::rngs::ThreadRng,
}

impl NoiseGenerator {
    pub fn new(noise_type: NoiseType, sample_rate: f32) -> Self {
        Self {
            noise_type,
            sample_rate,
            pink_state: [0.0; 7],
            rng: rand::thread_rng(),
        }
    }

    pub fn set_type(&mut self, t: NoiseType) {
        self.noise_type = t;
    }
    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
    }

    pub fn next_sample(&mut self) -> f32 {
        match self.noise_type {
            NoiseType::White => self.rng.gen_range(-1.0..1.0),
            NoiseType::Pink => {
                let w = self.rng.gen_range(-1.0..1.0);
                self.pink_state[0] = 0.99886 * self.pink_state[0] + w * 0.0555179;
                self.pink_state[1] = 0.99332 * self.pink_state[1] + w * 0.0750759;
                self.pink_state[2] = 0.96900 * self.pink_state[2] + w * 0.1538520;
                self.pink_state[3] = 0.86650 * self.pink_state[3] + w * 0.3104856;
                self.pink_state[4] = 0.55000 * self.pink_state[4] + w * 0.5329522;
                self.pink_state[5] = -0.7616 * self.pink_state[5] - w * 0.0168980;
                // Output scalato per unità approssimativa
                (self.pink_state.iter().sum::<f32>() + w * 0.5362) * 0.11
            }
        }
    }

    pub fn reset(&mut self) {
        self.pink_state = [0.0; 7];
    }
}

// Envelope dedicato per noise (più semplice, solo attack/decay)
pub struct NoiseEnvelope {
    attack_ms: f32,
    decay_ms: f32,
    sample_rate: f32,
    level: f32,
    attack_rate: f32,
    decay_rate: f32,
    active: bool,
}

impl NoiseEnvelope {
    pub fn new(attack_ms: f32, decay_ms: f32, sample_rate: f32) -> Self {
        let mut e = Self {
            attack_ms,
            decay_ms,
            sample_rate,
            level: 0.0,
            attack_rate: 0.0,
            decay_rate: 0.0,
            active: false,
        };
        e.recalc_rates();
        e
    }

    fn recalc_rates(&mut self) {
        let sr = self.sample_rate;
        self.attack_rate = 1.0 / (self.attack_ms * sr / 1000.0).max(1.0);
        self.decay_rate = 1.0 / (self.decay_ms * sr / 1000.0).max(1.0);
    }

    pub fn set_attack_ms(&mut self, ms: f32) {
        self.attack_ms = ms.max(0.0);
        self.recalc_rates();
    }
    pub fn set_decay_ms(&mut self, ms: f32) {
        self.decay_ms = ms.max(1.0);
        self.recalc_rates();
    }
    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.recalc_rates();
    }

    pub fn trigger(&mut self) {
        self.active = true;
        self.level = 0.0;
    }
    pub fn release(&mut self) {
        self.active = false;
    }

    pub fn next_sample(&mut self) -> f32 {
        if !self.active {
            return 0.0;
        }
        if self.level < 1.0 {
            self.level += self.attack_rate * (1.0 - self.level);
            if self.level >= 0.999 {
                self.level = 1.0;
            }
        } else {
            self.level -= self.decay_rate * self.level;
            if self.level <= 0.001 {
                self.level = 0.0;
                self.active = false;
            }
        }
        self.level
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
    pub fn reset(&mut self) {
        self.level = 0.0;
        self.active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_noise_range() {
        let mut ng = NoiseGenerator::new(NoiseType::White, 44100.0);
        for _ in 0..1000 {
            let s = ng.next_sample();
            assert!(s >= -1.0 && s <= 1.0);
        }
    }

    #[test]
    fn pink_noise_stable() {
        let mut ng = NoiseGenerator::new(NoiseType::Pink, 44100.0);
        for _ in 0..1000 {
            let s = ng.next_sample();
            assert!(s.is_finite());
        }
    }

    #[test]
    fn noise_env_trigger() {
        let mut env = NoiseEnvelope::new(1.0, 100.0, 44100.0);
        env.trigger();
        assert!(env.next_sample() > 0.0);
        assert!(env.is_active());
    }
}
