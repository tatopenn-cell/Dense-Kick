// examples/standalone_test.rs
// Example per testare DenseKick standalone (senza GUI)
// Esegui: cargo run --example standalone_test --features standalone

use dense_kick::dsp::KickEngine;
use hound::{WavSpec, WavWriter, SampleFormat};
use std::fs::File;
use std::io::BufWriter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sample_rate = 44100;
    let duration_s = 2.0;
    let n_samples = (duration_s * sample_rate as f32) as usize;
    
    println!("🎛️  DenseKick Standalone Test");
    println!("   Sample rate: {} Hz", sample_rate);
    println!("   Duration: {} s", duration_s);
    println!("   Samples: {}", n_samples);
    
    let mut engine = KickEngine::new(sample_rate as f32);
    
    // Test preset 909
    engine.set_pitch_start(110.0);
    engine.set_pitch_drop(24.0);
    engine.set_pitch_decay(8.0);
    engine.set_attack(0.1);
    engine.set_decay(250.0);
    engine.set_release(30.0);
    engine.set_filter_freq(3000.0);
    engine.set_filter_q(2.5);
    engine.set_filter_env_amount(0.6);
    engine.set_noise_mix(0.15);
    engine.set_noise_decay(80.0);
    engine.set_drive_db(3.0);
    engine.set_output_gain_db(-2.0);
    
    println!("\n🎹 Triggering kick (velocity=1.0)...");
    engine.trigger(1.0);
    
    let mut output = vec![0.0f32; n_samples];
    engine.process_block(&mut output);
    
    // Stats
    let peak = output.iter().map(|x| x.abs()).fold(0.0f32, |a, b| a.max(b));
    let rms = (output.iter().map(|x| x * x).sum::<f32>() / n_samples as f32).sqrt();
    
    println!("   Peak: {:.3} ({:.1} dBFS)", peak, 20.0 * peak.log10());
    println!("   RMS:  {:.4} ({:.1} dBFS)", rms, 20.0 * rms.log10());
    println!("   Safety: health={:?} clipped={} anomalies={}", 
             engine.safety_health(), engine.safety_clipped(), engine.safety_anomalies());
    
    // Scrivi WAV
    let spec = WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };
    let mut writer = WavWriter::create("densekick_test.wav", spec)?;
    for &s in &output {
        writer.write_sample(s)?;
    }
    writer.finalize()?;
    
    println!("\n✅ Scritto: densekick_test.wav");
    println!("   Apri in REAPER/Audacity per ascoltare");
    
    // Test velocity layers
    println!("\n🎚️  Velocity layers test:");
    for vel in [0.3, 0.5, 0.7, 1.0] {
        let mut eng = KickEngine::new(sample_rate as f32);
        eng.set_pitch_start(110.0);
        eng.set_pitch_drop(24.0);
        eng.set_pitch_decay(8.0);
        eng.set_attack(0.1);
        eng.set_decay(250.0);
        eng.set_release(30.0);
        eng.set_filter_freq(3000.0);
        eng.set_filter_q(2.5);
        eng.set_filter_env_amount(0.6);
        eng.set_noise_mix(0.15);
        eng.set_noise_decay(80.0);
        eng.set_drive_db(3.0);
        eng.set_output_gain_db(-2.0);
        
        eng.trigger(vel);
        let mut buf = vec![0.0; 44100];
        eng.process_block(&mut buf);
        let rms = (buf.iter().map(|x| x*x).sum::<f32>() / buf.len() as f32).sqrt();
        println!("   vel={:.1}: RMS={:.4}", vel, rms);
    }
    
    Ok(())
}