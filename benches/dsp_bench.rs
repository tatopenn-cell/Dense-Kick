// benches/dsp_bench.rs
// Benchmark performance del motore DSP
// Esegui con: cargo bench --features vst3,clap,standalone

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use dense_kick::dsp::KickEngine;

fn bench_kick_engine(c: &mut Criterion) {
    let mut engine = KickEngine::new(44100.0);
    engine.trigger(1.0);
    
    // Warmup
    let mut buf = [0.0f32; 512];
    engine.process_block(&mut buf);
    
    c.bench_function("kick_engine_process_block_512", |b| {
        b.iter(|| {
            engine.process_block(black_box(&mut buf));
        });
    });
    
    c.bench_function("kick_engine_process_block_64", |b| {
        let mut small_buf = [0.0f32; 64];
        b.iter(|| {
            engine.process_block(black_box(&mut small_buf));
        });
    });
}

fn bench_safety_guard(c: &mut Criterion) {
    use dense_kick::dsp::SafetyGuard;
    let mut guard = SafetyGuard::new(44100.0);
    
    c.bench_function("safety_guard_process", |b| {
        b.iter(|| {
            for i in 0..512 {
                let x = (i as f32 * 0.01).sin();
                black_box(guard.process(x));
            }
        });
    });
}

fn bench_health_monitor(c: &mut Criterion) {
    use dense_kick::dsp::HealthMonitor;
    let mut hm = HealthMonitor::new(100, 20, 2.0, 5.0);
    
    c.bench_function("health_monitor_update", |b| {
        b.iter(|| {
            for i in 0..1000 {
                hm.update(black_box(0.1 + (i as f32 * 0.001).sin().abs()));
            }
        });
    });
}

criterion_group!(benches, bench_kick_engine, bench_safety_guard, bench_health_monitor);
criterion_main!(benches);