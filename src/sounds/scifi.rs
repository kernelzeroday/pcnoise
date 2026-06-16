use super::SoundDef;
use crate::dsp::effects::{Bitcrusher, FeedbackDelay, SchroederReverb, SoftClip};
use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::dsp::chorus::Chorus;
use crate::synth;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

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

fn access_granted(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(0.4..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut reverb = SchroederReverb::new(rng.gen_range(0.3..0.7), 0.6, rng.gen_range(0.2..0.4), sr);

    let base = rng.gen_range(700.0..1000.0);
    let interval = rng.gen_range(1.3..1.6);
    let tones: [(f32, f32, f32); 2] = [
        (0.0, rng.gen_range(0.1..0.2), base),
        (rng.gen_range(0.12..0.22), rng.gen_range(0.15..0.3), base * interval),
    ];
    let sq_mix = rng.gen_range(0.05..0.2);

    for &(start, len, freq) in &tones {
        let mut osc = Oscillator::new(Waveform::Sine, freq, sr);
        let mut osc2 = Oscillator::new(Waveform::Square, freq, sr);
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.005 { t / 0.005 } else { (1.0 - t / len).max(0.0).powf(0.5) };
            let wave = osc.tick() * (1.0 - sq_mix) + osc2.tick() * sq_mix;
            buf[s + j] = reverb.tick(wave * env * 0.6);
        }
    }

    buf
}

fn access_denied(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let reps = rng.gen_range(2..4);
    let buzz_dur = rng.gen_range(0.2..0.4);
    let gap = rng.gen_range(0.05..0.15);
    let duration = reps as f32 * (buzz_dur + gap);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let drive = rng.gen_range(2.0..5.0);
    let clip = SoftClip::new(drive);
    let start_freq = rng.gen_range(350.0..550.0);
    let drop = rng.gen_range(150.0..300.0);

    for rep in 0..reps {
        let offset = (rep as f32 * (buzz_dur + gap) * sr) as usize;
        let mut osc = Oscillator::new(Waveform::Square, start_freq, sr);
        let n = (buzz_dur * sr) as usize;
        for j in 0..n {
            let idx = offset + j;
            if idx >= total { break; }
            let t = j as f32 / sr;
            let freq = start_freq - drop * (t / buzz_dur);
            osc.set_freq(freq);
            let env = (1.0 - t / buzz_dur).max(0.0);
            buf[idx] = clip.tick(osc.tick() * env * 0.5);
        }
    }

    buf
}

fn typing(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let hum_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum_osc = Oscillator::new(Waveform::Sine, hum_freq, sr);

    let mut t = rng.gen_range(0.02..0.08);
    let mut keystrokes: Vec<(f32, f32)> = Vec::new();
    while t < duration - 0.1 {
        let freq = rng.gen_range(2500.0..7000.0);
        keystrokes.push((t, freq));
        let gap = rng.gen_range(0.03..0.14);
        t += if rng.gen_range(0..12) == 0 { gap + rng.gen_range(0.15..0.6) } else { gap };
    }

    let click_dur = rng.gen_range(0.002..0.006);

    for i in 0..total {
        let t = i as f32 / sr;

        let hum = hum_osc.tick() * rng.gen_range(0.02..0.04);

        let mut click = 0.0_f32;
        for &(kt, freq) in &keystrokes {
            let dt = t - kt;
            if dt >= 0.0 && dt < click_dur {
                let noise: f32 = rng.gen_range(-1.0..1.0);
                let env = (1.0 - dt / click_dur).powf(2.0);
                click += noise * env * 0.4 * (dt * freq * std::f32::consts::TAU).sin().abs();
            }
        }

        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = (hum + click) * env;
    }

    buf
}

fn scroll(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut noise_osc = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);

    let mut freq_target = rng.gen_range(1000.0..2000.0);
    let mut freq_current = freq_target;
    let mut phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    let pip_rate = rng.gen_range(0.005..0.012);
    let freq_lo = rng.gen_range(600.0..1200.0);
    let freq_hi = rng.gen_range(2500.0..5000.0);
    let smooth = rng.gen_range(0.005..0.02);

    for i in 0..total {
        let t = i as f32 / sr;
        pip_timer += 1.0 / sr;

        if pip_timer > pip_rate {
            pip_timer = 0.0;
            freq_target = rng.gen_range(freq_lo..freq_hi);
        }

        freq_current += (freq_target - freq_current) * smooth;
        phase += freq_current / sr;

        let pip_env = (1.0 - pip_timer / (pip_rate * 0.8)).max(0.0);
        let pip = synth::sine(phase) * pip_env * 0.3;
        let noise = noise_osc.tick() * 0.02;

        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = (pip + noise) * env;
    }

    buf
}

fn download(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let carrier_freq = rng.gen_range(900.0..1500.0);
    let pip_freq = rng.gen_range(1500.0..2200.0);
    let mark_freq = pip_freq * rng.gen_range(1.05..1.15);
    let pip_interval = rng.gen_range(0.15..0.3);
    let mark_every = rng.gen_range(4..7);
    let crush_bits = rng.gen_range(7..11);
    let mut crusher = Bitcrusher::new(crush_bits, 1);
    let mut carrier = Oscillator::new(Waveform::Sine, carrier_freq, sr);
    let mut osc = Oscillator::new(Waveform::Sine, pip_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let car = carrier.tick() * 0.05;

        let pip_idx = (t / pip_interval) as u32;
        let pip_phase = (t % pip_interval) / pip_interval;
        let freq = if pip_idx % mark_every as u32 == mark_every as u32 - 1 { mark_freq } else { pip_freq };
        osc.set_freq(freq);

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

fn hack(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(3.5..5.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let crush_bits = rng.gen_range(6..10);
    let mut crusher = Bitcrusher::new(crush_bits, 1);

    // Phase 1: typing
    let hum_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum = Oscillator::new(Waveform::Sine, hum_freq, sr);
    let type_end = rng.gen_range(1.2..2.0);
    let mut t_key = 0.05_f32;
    let mut keys: Vec<f32> = Vec::new();
    while t_key < type_end {
        keys.push(t_key);
        t_key += rng.gen_range(0.02..0.09);
    }

    let pip_start = type_end - 0.3;
    let pip_end = duration - rng.gen_range(0.8..1.5);
    let burst_start = pip_end - 0.3;
    let burst_end = pip_end + rng.gen_range(0.3..0.6);
    let success_start = burst_end;

    let mut pip_phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    let mut burst_phase = 0.0_f32;
    let burst_hash = rng.r#gen::<u32>();
    let success_freqs = [rng.gen_range(700.0..1000.0), rng.gen_range(1100.0..1500.0)];

    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;

        // Typing
        if t < type_end + 0.3 {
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
            let fade = if t > type_end { ((type_end + 0.3 - t) / 0.3).max(0.0) } else { 1.0 };
            sample += (hum_s + click) * fade;
        }

        // Accelerating pips
        if t >= pip_start && t < pip_end {
            let pt = t - pip_start;
            let frac = pt / (pip_end - pip_start);
            let interval = 0.12 * (1.0 - frac * 0.85);
            pip_timer += 1.0 / sr;
            if pip_timer >= interval { pip_timer = 0.0; }
            if pip_timer < 0.015 {
                let freq = rng.gen_range(600.0..3500.0);
                pip_phase += freq / sr;
                let env = (1.0 - pip_timer / 0.015).powf(1.5);
                let fade_in = (pt / 0.3).min(1.0);
                sample += synth::sine(pip_phase) * env * 0.35 * fade_in;
            }
        }

        // Data burst
        if t >= burst_start && t < burst_end {
            let bt = t - burst_start;
            let bit_idx = (bt * rng.gen_range(60.0..100.0)) as u32;
            let freq = match (bit_idx.wrapping_mul(burst_hash)) % 3 {
                0 => 1200.0, 1 => 2400.0, _ => 1800.0,
            };
            burst_phase += freq / sr;
            let env = if bt < 0.1 { bt / 0.1 } else if bt > (burst_end - burst_start) - 0.1 { ((burst_end - burst_start - bt) / 0.1).max(0.0) } else { 1.0 };
            sample += crusher.tick(synth::square(burst_phase) * 0.25 + synth::sine(burst_phase) * 0.2) * env;
        }

        // Success tone
        if t >= success_start {
            let st = t - success_start;
            let env = (1.0 - st / 0.5).max(0.0);
            for &f in &success_freqs {
                sample += synth::sine(f * st) * env * 0.2;
            }
        }

        buf[i] = sample;
    }

    buf
}

fn alert_red(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 523.0, sr);
    let clip = SoftClip::new(1.0);

    let num_notes = rng.gen_range(2..4);
    let pattern: Vec<f32> = (0..num_notes).map(|_| rng.gen_range(200.0..600.0)).collect();
    let note_len = rng.gen_range(0.1..0.2);
    let cycle_len = pattern.len() as f32 * note_len + rng.gen_range(0.03..0.08);
    let max_drive = rng.gen_range(3.0..6.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let cycle_pos = t % cycle_len;
        let note_idx = (cycle_pos / note_len) as usize;

        if note_idx < pattern.len() {
            let note_t = cycle_pos - note_idx as f32 * note_len;
            osc.set_freq(pattern[note_idx]);
            let wave = osc.tick();
            let drive = 1.0 + (t / duration) * max_drive;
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

fn incoming(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let delay_time = rng.gen_range(0.1..0.2);
    let mut delay = FeedbackDelay::new(delay_time, rng.gen_range(0.3..0.5), rng.gen_range(0.3..0.5), 6000.0, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.4..0.6), 0.5, rng.gen_range(0.2..0.4), sr);

    let base = rng.gen_range(500.0..800.0);
    let num_pips = rng.gen_range(3..5);
    let pips: Vec<(f32, f32)> = (0..num_pips)
        .map(|i| (i as f32 * rng.gen_range(0.15..0.25), base * (1.0 + i as f32 * rng.gen_range(0.2..0.4))))
        .collect();

    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;

        for &(start, freq) in &pips {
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

fn lock_on(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.2..2.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let sweep_start = rng.gen_range(150.0..300.0);
    let sweep_end = rng.gen_range(3000.0..5000.0);
    let sweep_dur = rng.gen_range(0.03..0.07);
    let lock_freq = rng.gen_range(1500.0..2500.0);
    let mut osc = Oscillator::new(Waveform::Sine, sweep_start, sr);
    let mut fm = FmPair::new(lock_freq, rng.gen_range(3.0..8.0), rng.gen_range(0.3..0.8), sr);
    let stabilize_rate = rng.gen_range(3.0..6.0);

    for i in 0..total {
        let t = i as f32 / sr;

        if t < sweep_dur {
            let freq = sweep_start * (sweep_end / sweep_start).powf(t / sweep_dur);
            osc.set_freq(freq);
            let env = (1.0 - t / sweep_dur).powf(0.3);
            buf[i] = osc.tick() * env * 0.6;
        } else if t < sweep_dur + 0.03 {
            let ct = t - sweep_dur;
            let env = (1.0 - ct / 0.03).max(0.0);
            buf[i] = synth::square(ct * rng.gen_range(3000.0..5000.0)) * env * 0.4;
        } else {
            let st = t - sweep_dur - 0.03;
            let wobble = (-st * stabilize_rate).exp();
            fm.set_mod_index(rng.gen_range(0.3..0.8) * wobble);
            let env = if st < 0.1 { st / 0.1 } else { (1.0 - (st / (duration - sweep_dur - 0.03))).max(0.0).powf(0.3) };
            buf[i] = fm.tick() * env * 0.5;
        }
    }

    buf
}

fn charge_beam(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let start_freq = rng.gen_range(60.0..150.0);
    let end_freq = rng.gen_range(5000.0..10000.0);
    let mut osc_sine = Oscillator::new(Waveform::Sine, start_freq, sr);
    let mut osc_saw = Oscillator::new(Waveform::Saw, start_freq, sr);
    let fm_carrier_mult = rng.gen_range(1.5..3.0);
    let fm_mod_freq = rng.gen_range(200.0..500.0);
    let mut fm = FmPair::new(start_freq * fm_carrier_mult, fm_mod_freq, 0.0, sr);
    let chorus_rate = rng.gen_range(0.8..2.5);
    let mut chorus = Chorus::new(chorus_rate, rng.gen_range(3.0..8.0), rng.gen_range(5.0..15.0), rng.gen_range(0.3..0.5), 0.0, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.4..0.7), 0.5, rng.gen_range(0.3..0.5), sr);
    let max_fm_idx = rng.gen_range(1.5..3.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        let freq = start_freq * (end_freq / start_freq).powf(frac);
        osc_sine.set_freq(freq);
        osc_saw.set_freq(freq);

        let sine_val = osc_sine.tick();
        let saw_val = osc_saw.tick();
        let wave = sine_val * (1.0 - frac) + saw_val * frac;

        fm.set_mod_index(frac * max_fm_idx);
        fm.set_carrier_freq(freq * fm_carrier_mult);
        let fm_val = fm.tick() * frac * 0.3;

        let env = if t < 0.1 { t / 0.1 } else { frac.powf(0.5) };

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
