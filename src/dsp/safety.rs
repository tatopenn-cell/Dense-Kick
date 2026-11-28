// src/dsp/safety.rs
// Porting diretto di dense_armor.roles.safety.HealthMonitor + SafeEstimator concepts

use atomic_float::AtomicF32;
use std::sync::atomic::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    WarmingUp,
    Nominal,
    Drifting,
    Degraded,
}

impl Default for Health {
    fn default() -> Self {
        Health::WarmingUp
    }
}

pub struct HealthMonitor {
    window: usize,
    warmup: usize,
    drift_mult: f32,
    degraded_mult: f32,
    // Stato interno
    n: usize,
    recent_mean: f32,
    baseline: f32,
    state: Health,
}

impl HealthMonitor {
    pub fn new(window: usize, warmup: usize, drift_mult: f32, degraded_mult: f32) -> Self {
        Self {
            window,
            warmup,
            drift_mult,
            degraded_mult,
            n: 0,
            recent_mean: 0.0,
            baseline: 0.0,
            state: Health::WarmingUp,
        }
    }

    pub fn update(&mut self, abs_sample: f32) {
        self.n += 1;
        // Media mobile semplice (come in Python)
        self.recent_mean = (self.recent_mean * (self.n - 1) as f32 + abs_sample) / self.n as f32;

        if self.n <= self.warmup {
            self.state = Health::WarmingUp;
            return;
        }

        if self.baseline == 0.0 {
            self.baseline = self.recent_mean.max(1e-9);
        }

        let base = self.baseline.max(1e-9);
        self.state = if self.recent_mean > self.degraded_mult * base {
            Health::Degraded
        } else if self.recent_mean > self.drift_mult * base {
            Health::Drifting
        } else {
            Health::Nominal
        };
    }

    pub fn state(&self) -> Health {
        self.state
    }
    pub fn recent_mean(&self) -> f32 {
        self.recent_mean
    }
    pub fn baseline(&self) -> f32 {
        self.baseline
    }
    pub fn reset(&mut self) {
        self.n = 0;
        self.recent_mean = 0.0;
        self.baseline = 0.0;
        self.state = Health::WarmingUp;
    }
}

pub struct SafetyGuard {
    max_peak: f32,
    dc_alpha: f32,
    anomaly_threshold: f32,
    // Stato
    dc_state: f32,
    last_good: f32,
    health: HealthMonitor,
    n_clipped: u32,
    n_anomalies: u32,
}

impl SafetyGuard {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            max_peak: 0.99,
            dc_alpha: 0.995,
            anomaly_threshold: 3.0,
            dc_state: 0.0,
            last_good: 0.0,
            health: HealthMonitor::new(100, 20, 2.0, 5.0),
            n_clipped: 0,
            n_anomalies: 0,
        }
    }

    pub fn with_config(
        max_peak: f32,
        dc_alpha: f32,
        anomaly_threshold: f32,
        health_window: usize,
        health_warmup: usize,
        drift_mult: f32,
        degraded_mult: f32,
    ) -> Self {
        Self {
            max_peak,
            dc_alpha,
            anomaly_threshold,
            dc_state: 0.0,
            last_good: 0.0,
            health: HealthMonitor::new(health_window, health_warmup, drift_mult, degraded_mult),
            n_clipped: 0,
            n_anomalies: 0,
        }
    }

    /// Processa un campione: DC block → soft clip → health monitor → anomaly gate
    pub fn process(&mut self, x: f32) -> f32 {
        // 1. DC block (1-pole highpass)
        let x_dc = x - self.dc_state;
        self.dc_state = x * self.dc_alpha + self.dc_state * (1.0 - self.dc_alpha);

        // 2. Soft clip (tanh) se supera max_peak
        let x_clipped = if x_dc.abs() > self.max_peak {
            self.n_clipped += 1;
            (x_dc / self.max_peak).tanh() * self.max_peak
        } else {
            x_dc
        };

        // 3. Health monitor (traccia RMS mobile via valore assoluto)
        self.health.update(x_clipped.abs());

        // 4. Anomaly gate: salto improvviso > threshold → fallback a last_good
        if (x_clipped - self.last_good).abs() > self.anomaly_threshold {
            self.n_anomalies += 1;
            self.last_good
        } else {
            self.last_good = x_clipped;
            x_clipped
        }
    }

    pub fn process_block(&mut self, buffer: &mut [f32]) {
        for x in buffer.iter_mut() {
            *x = self.process(*x);
        }
    }

    pub fn health(&self) -> Health {
        self.health.state()
    }
    pub fn n_clipped(&self) -> u32 {
        self.n_clipped
    }
    pub fn n_anomalies(&self) -> u32 {
        self.n_anomalies
    }
    pub fn recent_mean(&self) -> f32 {
        self.health.recent_mean()
    }
    pub fn baseline(&self) -> f32 {
        self.health.baseline()
    }

    pub fn reset(&mut self) {
        self.dc_state = 0.0;
        self.last_good = 0.0;
        self.n_clipped = 0;
        self.n_anomalies = 0;
        self.health.reset();
    }

    // Parametri runtime (per automazione)
    pub fn set_max_peak(&mut self, v: f32) {
        self.max_peak = v.clamp(0.1, 10.0);
    }
    pub fn set_dc_alpha(&mut self, v: f32) {
        self.dc_alpha = v.clamp(0.0, 0.9999);
    }
    pub fn set_anomaly_threshold(&mut self, v: f32) {
        self.anomaly_threshold = v.max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_monitor_warmup() {
        let mut hm = HealthMonitor::new(10, 5, 2.0, 5.0);
        for _ in 0..5 {
            hm.update(0.1);
            assert_eq!(hm.state(), Health::WarmingUp);
        }
        hm.update(0.1); // 6° campione
        assert_eq!(hm.state(), Health::Nominal);
    }

    #[test]
    fn health_monitor_drift() {
        let mut hm = HealthMonitor::new(10, 2, 2.0, 5.0);
        hm.update(0.1);
        hm.update(0.1); // baseline = 0.1
        for _ in 0..10 {
            hm.update(0.25);
        } // 2.5x baseline → drifting
        assert_eq!(hm.state(), Health::Drifting);
    }

    #[test]
    fn safety_guard_clip() {
        let mut sg = SafetyGuard::new(44100.0);
        let out = sg.process(2.0); // sopra max_peak=0.99
        assert!(out.abs() <= 0.99);
        assert_eq!(sg.n_clipped(), 1);
    }

    #[test]
    fn safety_guard_anomaly() {
        let mut sg = SafetyGuard::new(44100.0);
        sg.process(0.1); // last_good = 0.1
        let out = sg.process(5.0); // salto > 3.0
        assert_eq!(out, 0.1); // fallback
        assert_eq!(sg.n_anomalies(), 1);
    }
}
