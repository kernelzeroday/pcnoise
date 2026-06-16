use super::SoundDef;
use crate::dsp::effects::{Bitcrusher, FeedbackDelay, SchroederReverb, SoftClip};


use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::dsp::chorus::Chorus;
use crate::synth;
use rand::Rng;

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "access_granted", category: "scifi", description: "Authentication success — rising confirmation tones", render: access_granted },
    SoundDef { name: "access_denied", category: "scifi", description: "Authentication failure — harsh descending buzz", render: access_denied },
    SoundDef { name: "typing", category: "scifi", description: "Rapid CRT terminal keystrokes", render: typing },
    SoundDef { name: "scroll", category: "scifi", description: "Data lines scrolling past a terminal", render: scroll },
    SoundDef { name: "download", category: "scifi", description: "File transfer progress pips", render: download },
    SoundDef { name: "hack", category: "scifi", description: "Hacking the mainframe — typing to breach", render: hack },
    SoundDef { name: "alert_red", category: "scifi", description: "Critical system failure klaxon", render: alert_red },
    SoundDef { name: "incoming", category: "scifi", description: "Incoming transmission notification", render: incoming },
    SoundDef { name: "lock_on", category: "scifi", description: "Targeting acquisition lock", render: lock_on },
    SoundDef { name: "charge_beam", category: "scifi", description: "Energy weapon charging sequence", render: charge_beam },
];

fn access_granted(sr: f32) -> Vec<f32> {
    let duration = 0.6;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut reverb = SchroederReverb::new(0.5, 0.6, 0.3, sr);

    // Rising two-tone: 880Hz then 1320Hz (perfect fifth)
    let tones: &[(f32, f32, f32)] = &[(0.0, 0.15, 880.0), (0.15, 0.25, 1320.0)];
    for &(start, len, freq) in tones {
        let mut osc = Oscillator::new(Waveform::Sine, freq, sr);
        let mut osc2 = Oscillator::new(Waveform::Square, freq, sr);
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.005 { t / 0.005 } else { (1.0 - t / len).max(0.0).powf(0.5) };
            let wave = osc.tick() * 0.6 + osc2.tick() * 0.1;
            buf[s + j] = reverb.tick(wave * env * 0.6);
        }
    }

    buf
}

fn access_denied(sr: f32) -> Vec<f32> {
    let duration = 0.9;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let clip = SoftClip::new(3.0);

    // Two harsh descending buzzes
    for rep in 0..2 {
        let offset = (rep as f32 * 0.4 * sr) as usize;
        let mut osc = Oscillator::new(Waveform::Square, 440.0, sr);
        let buzz_len = (0.3 * sr) as usize;
        for j in 0..buzz_len {
            let idx = offset + j;
            if idx >= total { break; }
            let t = j as f32 / sr;
            let freq = 440.0 - 220.0 * (t / 0.3);
            osc.set_freq(freq);
            let env = (1.0 - t / 0.3).max(0.0);
            buf[idx] = clip.tick(osc.tick() * env * 0.5);
        }
    }

    buf
}

fn typing(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    // CRT hum undertone
    let mut hum_osc = Oscillator::new(Waveform::Sine, 60.0, sr);

    // Generate keystroke timings
    let mut t = 0.05_f32;
    let mut keystrokes: Vec<f32> = Vec::new();
    while t < duration - 0.1 {
        keystrokes.push(t);
        let gap = rng.gen_range(0.04..0.13);
        // Occasional pause for "thinking"
        t += if rng.gen_range(0..10) == 0 { gap + rng.gen_range(0.2..0.5) } else { gap };
    }

    for i in 0..total {
        let t = i as f32 / sr;

        // CRT hum
        let hum = hum_osc.tick() * 0.03;

        // Check if we're in a keystroke
        let mut click = 0.0_f32;
        for &kt in &keystrokes {
            let dt = t - kt;
            if dt >= 0.0 && dt < 0.004 {
                let center_freq = rng.gen_range(3000.0..6000.0);
                let noise: f32 = rng.gen_range(-1.0..1.0);
                let env = (1.0 - dt / 0.004).powf(2.0);
                click += noise * env * 0.4 * (dt * center_freq * std::f32::consts::TAU).sin().abs();
            }
        }

        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = (hum + click) * env;
    }

    buf
}

fn scroll(sr: f32) -> Vec<f32> {
    let duration = 2.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();
    let mut noise_osc = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);

    // Rapid pips with smoothly varying frequency
    let mut freq_target = 1500.0_f32;
    let mut freq_current = 1500.0_f32;
    let mut phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;
        pip_timer += 1.0 / sr;

        // New pip every ~8ms
        if pip_timer > 0.008 {
            pip_timer = 0.0;
            freq_target = rng.gen_range(800.0..4000.0);
        }

        freq_current += (freq_target - freq_current) * 0.01;
        phase += freq_current / sr;

        let pip_env = (1.0 - pip_timer / 0.006).max(0.0);
        let pip = synth::sine(phase) * pip_env * 0.3;

        let noise = noise_osc.tick() * 0.02;

        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = (pip + noise) * env;
    }

    buf
}

fn download(sr: f32) -> Vec<f32> {
    let duration = 2.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut crusher = Bitcrusher::new(9, 1);

    // Underlying carrier tone
    let mut carrier = Oscillator::new(Waveform::Sine, 1200.0, sr);

    // Progress pips
    let pip_interval = 0.2;
    let mut osc = Oscillator::new(Waveform::Sine, 1800.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        // Carrier undertone
        let car = carrier.tick() * 0.05;

        // Pip logic
        let pip_idx = (t / pip_interval) as u32;
        let pip_phase = (t % pip_interval) / pip_interval;
        let pip_freq = if pip_idx % 5 == 4 { 2000.0 } else { 1800.0 };
        osc.set_freq(pip_freq);

        let pip = if pip_phase < 0.1 {
            let pip_env = (1.0 - pip_phase / 0.1).powf(1.5);
            osc.tick() * pip_env * 0.4
        } else {
            osc.tick();
            0.0
        };

        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick((car + pip) * env);
    }

    buf
}

fn hack(sr: f32) -> Vec<f32> {
    let duration = 4.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();
    let mut crusher = Bitcrusher::new(8, 1);

    // Phase 1: typing (0-1.5s)
    let mut hum = Oscillator::new(Waveform::Sine, 60.0, sr);
    let mut t_key = 0.05_f32;
    let mut keys: Vec<f32> = Vec::new();
    while t_key < 1.5 {
        keys.push(t_key);
        t_key += rng.gen_range(0.03..0.08);
    }

    // Phase 2: accelerating pips (1.5-3.5s)
    // Phase 3: data burst (3.5-4.0s)
    // Phase 4: success tone (4.0-4.5s)

    let mut pip_phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    let mut burst_phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;

        // Typing phase
        if t < 1.8 {
            let hum_s = hum.tick() * 0.02;
            let mut click = 0.0_f32;
            for &kt in &keys {
                let dt = t - kt;
                if dt >= 0.0 && dt < 0.003 {
                    let noise: f32 = rng.gen_range(-1.0..1.0);
                    let env = (1.0 - dt / 0.003).powf(2.0);
                    click += noise * env * 0.35;
                }
            }
            let fade = if t > 1.3 { (1.8 - t) / 0.5 } else { 1.0 };
            sample += (hum_s + click) * fade.max(0.0);
        }

        // Accelerating pips
        if t >= 1.3 && t < 3.5 {
            let pt = t - 1.3;
            let frac = pt / 2.2;
            let interval = 0.12 * (1.0 - frac * 0.85);
            pip_timer += 1.0 / sr;
            if pip_timer >= interval {
                pip_timer = 0.0;
            }
            if pip_timer < 0.015 {
                let freq = rng.gen_range(800.0..3000.0);
                pip_phase += freq / sr;
                let env = (1.0 - pip_timer / 0.015).powf(1.5);
                let fade_in = (pt / 0.3).min(1.0);
                sample += synth::sine(pip_phase) * env * 0.35 * fade_in;
            }
        }

        // Data burst
        if t >= 3.3 && t < 4.0 {
            let bt = t - 3.3;
            let bit_idx = (bt * 80.0) as u32;
            let freq = match (bit_idx.wrapping_mul(2654435761)) % 3 {
                0 => 1200.0, 1 => 2400.0, _ => 1800.0,
            };
            burst_phase += freq / sr;
            let env = if bt < 0.1 { bt / 0.1 } else if bt > 0.6 { (0.7 - bt) / 0.1 } else { 1.0 };
            sample += crusher.tick(synth::square(burst_phase) * 0.25 + synth::sine(burst_phase) * 0.2) * env.max(0.0);
        }

        // Success tone
        if t >= 4.0 {
            let st = t - 4.0;
            let env = (1.0 - st / 0.5).max(0.0);
            let freqs = [880.0, 1320.0];
            for &f in &freqs {
                sample += synth::sine(f * st) * env * 0.2;
            }
        }

        buf[i] = sample;
    }

    buf
}

fn alert_red(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 523.0, sr);
    let clip = SoftClip::new(1.0);

    // Descending 3-tone pattern: C5 → G4 → C4, repeating with increasing distortion
    let pattern: &[f32] = &[523.25, 392.0, 261.63];
    let note_len = 0.15;
    let cycle_len = pattern.len() as f32 * note_len + 0.05;

    for i in 0..total {
        let t = i as f32 / sr;
        let cycle_pos = t % cycle_len;
        let note_idx = (cycle_pos / note_len) as usize;

        if note_idx < pattern.len() {
            let note_t = cycle_pos - note_idx as f32 * note_len;
            osc.set_freq(pattern[note_idx]);
            let wave = osc.tick();

            // Distortion increases over time
            let drive = 1.0 + (t / duration) * 4.0;
            let distorted = (wave * drive).tanh();

            let env = if note_t < 0.005 { note_t / 0.005 } else { (1.0 - note_t / note_len).max(0.0) };
            let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
            buf[i] = clip.tick(distorted * env * overall * 0.5);
        } else {
            osc.tick();
        }
    }

    buf
}

fn incoming(sr: f32) -> Vec<f32> {
    let duration = 1.8;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut delay = FeedbackDelay::new(0.15, 0.4, 0.4, 6000.0, sr);
    let mut reverb = SchroederReverb::new(0.5, 0.5, 0.3, sr);

    // Three ascending pips
    let pips: &[(f32, f32)] = &[(0.0, 660.0), (0.2, 880.0), (0.4, 1100.0)];

    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;

        for &(start, freq) in pips {
            let dt = t - start;
            if dt >= 0.0 && dt < 0.1 {
                let env = (1.0 - dt / 0.1).powf(0.7);
                sample += synth::sine(freq * dt) * env * 0.5;
            }
        }

        let delayed = delay.tick(sample);
        buf[i] = reverb.tick(delayed);
    }

    buf
}

fn lock_on(sr: f32) -> Vec<f32> {
    let duration = 1.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Sine, 200.0, sr);
    let mut fm = FmPair::new(2000.0, 5.0, 0.5, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        if t < 0.05 {
            // Fast sweep
            let freq = 200.0 * (4000.0 / 200.0_f32).powf(t / 0.05);
            osc.set_freq(freq);
            let env = (1.0 - t / 0.05).powf(0.3);
            buf[i] = osc.tick() * env * 0.6;
        } else if t < 0.08 {
            // Click
            let ct = t - 0.05;
            let env = (1.0 - ct / 0.03).max(0.0);
            buf[i] = synth::square(ct * 4000.0) * env * 0.4;
        } else {
            // Locking tone: FM wobble stabilizing
            let st = t - 0.08;
            let wobble = (-st * 4.0).exp();
            fm.set_mod_index(0.5 * wobble);
            let env = if st < 0.1 { st / 0.1 } else { (1.0 - (st / (duration - 0.08))).max(0.0).powf(0.3) };
            buf[i] = fm.tick() * env * 0.5;
        }
    }

    buf
}

fn charge_beam(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc_sine = Oscillator::new(Waveform::Sine, 100.0, sr);
    let mut osc_saw = Oscillator::new(Waveform::Saw, 100.0, sr);
    let mut fm = FmPair::new(2000.0, 300.0, 0.0, sr);
    let mut chorus = Chorus::new(1.5, 5.0, 10.0, 0.4, 0.0, sr);
    let mut reverb = SchroederReverb::new(0.6, 0.5, 0.4, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        // Rising frequency sweep (logarithmic)
        let freq = 100.0 * (8000.0 / 100.0_f32).powf(frac);
        osc_sine.set_freq(freq);
        osc_saw.set_freq(freq);

        // Crossfade sine → saw
        let sine_val = osc_sine.tick();
        let saw_val = osc_saw.tick();
        let wave = sine_val * (1.0 - frac) + saw_val * frac;

        // FM grows in
        fm.set_mod_index(frac * 2.0);
        fm.set_carrier_freq(freq * 2.0);
        let fm_val = fm.tick() * frac * 0.3;

        // Amplitude envelope: building
        let env = if t < 0.1 { t / 0.1 } else { frac.powf(0.5) };

        // Final burst
        let burst = if t > duration - 0.15 {
            let bt = t - (duration - 0.15);
            (1.0 - bt / 0.15) * 0.3
        } else {
            0.0
        };

        let raw = (wave * 0.4 + fm_val) * env + burst;
        let chorused = chorus.tick(raw);
        buf[i] = reverb.tick(chorused) * 0.6;
    }

    buf
}
