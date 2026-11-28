// src/dsp/envelope.rs
// ADSR envelope ottimizzato per kick: attack breve, decay lungo, sustain=0

#[derive(Clone, Copy, Debug, PartialEq)]
enum AdsrState {
    Idle,
    Attack,
    Decay,
    Release,
}

pub struct AdsrEnvelope {
    attack_ms: f32,
    decay_ms: f32,
    sustain_level: f32,
    release_ms: f32,
    sample_rate: f32,
    // Stato
    state: AdsrState,
    level: f32,
    target: f32,
    rate: f32,
    // Rate precalcolati
    attack_rate: f32,
    decay_rate: f32,
    release_rate: f32,
}

impl AdsrEnvelope {
    pub fn new(
        attack_ms: f32,
        decay_ms: f32,
        sustain_level: f32,
        release_ms: f32,
        sample_rate: f32,
    ) -> Self {
        let mut env = Self {
            attack_ms,
            decay_ms,
            sustain_level,
            release_ms,
            sample_rate,
            state: AdsrState::Idle,
            level: 0.0,
            target: 0.0,
            rate: 0.0,
            attack_rate: 0.0,
            decay_rate: 0.0,
            release_rate: 0.0,
        };
        env.recalc_rates();
        env
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.recalc_rates();
    }

    fn recalc_rates(&mut self) {
        let sr = self.sample_rate;
        self.attack_rate = 1.0 / (self.attack_ms * sr / 1000.0).max(1.0);
        self.decay_rate = 1.0 / (self.decay_ms * sr / 1000.0).max(1.0);
        self.release_rate = 1.0 / (self.release_ms * sr / 1000.0).max(1.0);
    }

    pub fn set_attack_ms(&mut self, ms: f32) {
        self.attack_ms = ms.max(0.0);
        self.recalc_rates();
    }
    pub fn set_decay_ms(&mut self, ms: f32) {
        self.decay_ms = ms.max(1.0);
        self.recalc_rates();
    }
    pub fn set_sustain(&mut self, level: f32) {
        self.sustain_level = level.clamp(0.0, 1.0);
    }
    pub fn set_release_ms(&mut self, ms: f32) {
        self.release_ms = ms.max(1.0);
        self.recalc_rates();
    }

    pub fn trigger(&mut self) {
        self.state = AdsrState::Attack;
        self.level = 0.0;
        self.target = 1.0;
        self.rate = self.attack_rate;
    }

    pub fn release(&mut self) {
        self.state = AdsrState::Release;
        self.target = 0.0;
        self.rate = self.release_rate;
    }

    pub fn next_sample(&mut self) -> f32 {
        match self.state {
            AdsrState::Idle => 0.0,
            AdsrState::Attack => {
                self.level += self.rate * (self.target - self.level);
                if self.level >= 0.999 {
                    self.state = AdsrState::Decay;
                    self.target = self.sustain_level;
                    self.rate = self.decay_rate;
                }
                self.level
            }
            AdsrState::Decay => {
                self.level += self.rate * (self.target - self.level);
                if self.sustain_level == 0.0 && self.level <= 0.001 {
                    self.state = AdsrState::Idle;
                    self.level = 0.0;
                }
                self.level
            }
            AdsrState::Release => {
                self.level += self.rate * (self.target - self.level);
                if self.level <= 0.001 {
                    self.state = AdsrState::Idle;
                    self.level = 0.0;
                }
                self.level
            }
        }
    }

    pub fn is_active(&self) -> bool {
        self.state != AdsrState::Idle
    }
    pub fn reset(&mut self) {
        self.state = AdsrState::Idle;
        self.level = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adsr_trigger_attack() {
        let mut env = AdsrEnvelope::new(10.0, 100.0, 0.0, 50.0, 44100.0);
        env.trigger();
        assert!(env.next_sample() > 0.0);
        assert!(env.is_active());
    }

    #[test]
    fn adsr_completes() {
        let mut env = AdsrEnvelope::new(1.0, 10.0, 0.0, 1.0, 44100.0);
        env.trigger();
        for _ in 0..5000 {
            env.next_sample();
        }
        assert!(!env.is_active());
        assert!((env.next_sample() - 0.0).abs() < 0.001);
    }
}
