// tests/audio_verification.rs
// Test di verifica audio: genera WAV e verifica caratteristiche base
// Esegui con: cargo test --features vst3,clap,standalone --test audio_verification

use dense_kick::dsp::{KickEngine, KickParams, PresetParam};
use std::fs::File;
use std::io::BufWriter;

fn write_wav(path: &str, samples: &[f32], sample_rate: u32) -> std::io::Result<()> {
    use hound::{WavSpec, WavWriter};
    let spec = WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = WavWriter::create(path, spec)?;
    for &s in samples {
        writer.write_sample(s)?;
    }
    writer.finalize()?;
    Ok(())
}

#[test]
fn test_all_presets_generate_audio() {
    let sample_rate = 44100;
    let duration_s = 1.0;
    let n_samples = (duration_s * sample_rate as f32) as usize;

    let presets = [
        PresetParam::Kick808,
        PresetParam::Kick909,
        PresetParam::Acoustic,
        PresetParam::Hard,
        PresetParam::Soft,
        PresetParam::Long,
        PresetParam::Clicky,
        PresetParam::Sub,
    ];

    for preset in presets {
        let mut engine = KickEngine::new(sample_rate as f32);

        // Applica preset tramite params
        let params = KickParams::default();
        params.apply_preset(preset);

        // Sync engine from params
        engine.set_pitch_start(params.pitch_start.value());
        engine.set_pitch_drop(params.pitch_drop.value());
        engine.set_pitch_decay(params.pitch_decay.value());
        engine.set_attack(params.attack.value());
        engine.set_decay(params.decay.value());
        engine.set_release(params.release.value());
        engine.set_filter_freq(params.filter_freq.value());
        engine.set_filter_q(params.filter_q.value());
        engine.set_filter_env_amount(params.filter_env_amt.value());
        engine.set_noise_mix(params.noise_mix.value());
        engine.set_noise_decay(params.noise_decay.value());
        engine.set_noise_type(params.noise_type.value().into());
        engine.set_drive_db(params.drive.value());
        engine.set_output_gain_db(params.output_gain.value());
        engine.set_safety_enabled(params.safety_enabled.value());

        engine.trigger(1.0);

        let mut output = vec![0.0f32; n_samples];
        engine.process_block(&mut output);

        // Verifiche base
        let peak = output.iter().map(|x| x.abs()).fold(0.0f32, |a, b| a.max(b));
        let rms = (output.iter().map(|x| x * x).sum::<f32>() / n_samples as f32).sqrt();

        assert!(peak > 0.0, "Preset {:?}: peak è 0", preset);
        assert!(peak <= 1.0, "Preset {:?}: peak > 1.0 ({})", preset, peak);
        assert!(rms > 0.0, "Preset {:?}: RMS è 0", preset);
        assert!(rms <= 1.0, "Preset {:?}: RMS > 1.0", preset);

        // Verifica safety stats
        assert!(
            engine.safety_clipped() < n_samples as u32 / 2,
            "Troppi clip"
        );

        println!(
            "✅ {:?}: peak={:.3} rms={:.4} clipped={} anomalies={}",
            preset,
            peak,
            rms,
            engine.safety_clipped(),
            engine.safety_anomalies()
        );
    }
}

#[test]
fn test_velocity_scaling() {
    let mut engine = KickEngine::new(44100.0);
    let n = 44100;

    engine.trigger(0.5);
    let mut out_low = vec![0.0; n];
    engine.process_block(&mut out_low);
    let rms_low: f32 = (out_low.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();

    engine.trigger(1.0);
    let mut out_high = vec![0.0; n];
    engine.process_block(&mut out_high);
    let rms_high: f32 = (out_high.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();

    assert!(
        rms_high > rms_low * 1.5,
        "Velocity scaling non funziona: {} vs {}",
        rms_high,
        rms_low
    );
    println!(
        "✅ Velocity scaling: low={:.4} high={:.4} ratio={:.1}x",
        rms_low,
        rms_high,
        rms_high / rms_low
    );
}

#[test]
fn test_midi_pitch_tracking() {
    let mut engine = KickEngine::new(44100.0);
    let n = 44100;

    // C1 (note 36) ~ 65 Hz
    engine.set_pitch_start(65.0);
    engine.trigger(1.0);
    let mut out_c1 = vec![0.0; n];
    engine.process_block(&mut out_c1);

    // C2 (note 48) ~ 130 Hz
    engine.set_pitch_start(130.0);
    engine.trigger(1.0);
    let mut out_c2 = vec![0.0; n];
    engine.process_block(&mut out_c2);

    // Verifica che C2 abbia frequenza fondamentale più alta (zero crossing rate)
    let zcr_c1 = count_zero_crossings(&out_c1);
    let zcr_c2 = count_zero_crossings(&out_c2);

    assert!(
        zcr_c2 > zcr_c1,
        "Pitch tracking non funziona: C1 zcr={} C2 zcr={}",
        zcr_c1,
        zcr_c2
    );
    println!("✅ Pitch tracking: C1 zcr={} C2 zcr={}", zcr_c1, zcr_c2);
}

fn count_zero_crossings(samples: &[f32]) -> usize {
    let mut count = 0;
    for i in 1..samples.len() {
        if (samples[i - 1] >= 0.0 && samples[i] < 0.0)
            || (samples[i - 1] < 0.0 && samples[i] >= 0.0)
        {
            count += 1;
        }
    }
    count
}

#[test]
fn test_safety_guard_blocks_extreme() {
    let mut engine = KickEngine::new(44100.0);
    engine.set_drive_db(48.0); // Drive estremo
    engine.set_output_gain_db(24.0);
    engine.trigger(1.0);

    let mut output = vec![0.0; 44100];
    engine.process_block(&mut output);

    let peak = output.iter().map(|x| x.abs()).fold(0.0f32, |a, b| a.max(b));
    assert!(peak <= 1.0, "Safety guard non limita: peak={}", peak);
    assert!(engine.safety_clipped() > 0, "Safety guard non ha clippato");
    println!(
        "✅ Safety guard: peak={:.3} clipped={}",
        peak,
        engine.safety_clipped()
    );
}
