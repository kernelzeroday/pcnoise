use super::{split_seed, apply_reverb, apply_delay, SoundDef};
use crate::dsp::effects::{Bitcrusher, FeedbackDelay, SchroederReverb, SoftClip, RingModulator};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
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

// ==================== access_granted ====================

fn access_granted(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => granted_sine_duo(&mut rng, sr),
        1 => granted_fm_chime(&mut rng, sr),
        2 => granted_sweep_confirm(&mut rng, sr),
        _ => granted_harmonic_bloom(&mut rng, sr),
    }
}

fn granted_sine_duo(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.4..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut reverb = SchroederReverb::new(rng.gen_range(0.4..0.7), 0.5, rng.gen_range(0.25..0.45), sr);
    let base = rng.gen_range(700.0..1000.0);
    let interval = rng.gen_range(1.25..1.6);
    let tones: [(f32, f32, f32); 2] = [
        (0.0, rng.gen_range(0.12..0.25), base),
        (rng.gen_range(0.1..0.2), rng.gen_range(0.15..0.35), base * interval),
    ];
    for &(start, len, freq) in &tones {
        let mut osc = Oscillator::new(Waveform::Sine, freq, sr);
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.005 { t / 0.005 } else { (1.0 - t / len).max(0.0).powf(0.5) };
            buf[s + j] += reverb.tick(osc.tick() * env * 0.6);
        }
    }
    buf
}

fn granted_fm_chime(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.5..0.9);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base = rng.gen_range(800.0..1200.0);
    let ratio = rng.gen_range(2.0..4.0);
    let idx = rng.gen_range(1.5..3.5);
    let interval = rng.gen_range(1.3..1.5);
    let notes: [(f32, f32, f32); 2] = [
        (0.0, rng.gen_range(0.15..0.3), base),
        (rng.gen_range(0.12..0.22), rng.gen_range(0.2..0.4), base * interval),
    ];
    for &(start, len, freq) in &notes {
        let mut fm = FmPair::new(freq, freq * ratio, idx, sr);
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / len).max(0.0).powf(0.6) };
            fm.set_mod_index(idx * (1.0 - t / len).max(0.0));
            buf[s + j] += fm.tick() * env * 0.5;
        }
    }
    apply_delay(&mut buf, rng, sr);
    apply_reverb(&mut buf, rng, sr);
    buf
}

fn granted_sweep_confirm(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.4..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let sweep_dur = rng.gen_range(0.08..0.15);
    let sweep_start = rng.gen_range(300.0..600.0);
    let target = rng.gen_range(1200.0..1800.0);
    let mut osc = Oscillator::new(Waveform::Sine, sweep_start, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 4000.0, rng.gen_range(0.2..0.5), sr);
    for i in 0..total {
        let t = i as f32 / sr;
        if t < sweep_dur {
            let frac = t / sweep_dur;
            let freq = sweep_start * (target / sweep_start).powf(frac);
            osc.set_freq(freq);
            filter.set_cutoff(freq * 2.0);
        } else {
            osc.set_freq(target);
            filter.set_cutoff(target * 1.5);
        }
        let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / duration).max(0.0).powf(0.4) };
        buf[i] = filter.tick(osc.tick() * env * 0.6);
    }
    buf
}

fn granted_harmonic_bloom(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.5..1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let fund = rng.gen_range(400.0..700.0);
    let bloom_time = rng.gen_range(0.05..0.15);
    let mut osc1 = Oscillator::new(Waveform::Sine, fund, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, fund * rng.gen_range(1.24..1.27), sr);
    let mut osc3 = Oscillator::new(Waveform::Sine, fund * rng.gen_range(1.49..1.52), sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.5..0.8), 0.4, rng.gen_range(0.3..0.5), sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < 0.005 { t / 0.005 } else { (1.0 - t / duration).max(0.0).powf(0.4) };
        let bloom = (t / bloom_time).min(1.0);
        let s = osc1.tick() * 0.5 + osc2.tick() * 0.3 * bloom + osc3.tick() * 0.2 * bloom;
        buf[i] = reverb.tick(s * env * 0.6);
    }
    buf
}

// ==================== access_denied ====================

fn access_denied(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => denied_descending_buzz(&mut rng, sr),
        1 => denied_fm_growl(&mut rng, sr),
        2 => denied_noise_drop(&mut rng, sr),
        _ => denied_ringmod_rejection(&mut rng, sr),
    }
}

fn denied_descending_buzz(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let reps = rng.gen_range(2..4);
    let buzz_dur = rng.gen_range(0.2..0.4);
    let gap = rng.gen_range(0.05..0.12);
    let duration = reps as f32 * (buzz_dur + gap);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let drive = rng.gen_range(2.5..5.0);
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
            osc.set_freq(start_freq - drop * (t / buzz_dur));
            let env = (1.0 - t / buzz_dur).max(0.0);
            buf[idx] = clip.tick(osc.tick() * env * 0.5);
        }
    }
    buf
}

fn denied_fm_growl(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.4..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mod_idx = rng.gen_range(5.0..12.0);
    let ratio = rng.gen_range(1.0..3.0);
    let start_freq = rng.gen_range(300.0..500.0);
    let end_freq = rng.gen_range(60.0..120.0);
    let mut fm = FmPair::new(start_freq, start_freq * ratio, mod_idx, sr);
    let clip = SoftClip::new(rng.gen_range(2.0..4.0));
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq + (end_freq - start_freq) * frac;
        fm.set_carrier_freq(freq);
        fm.set_mod_freq(freq * ratio);
        fm.set_mod_index(mod_idx * (1.0 + frac * 0.5));
        let env = if t < 0.01 { t / 0.01 } else { (1.0 - frac).powf(0.6) };
        buf[i] = clip.tick(fm.tick() * env * 0.5);
    }
    buf
}

fn denied_noise_drop(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let reps = 2;
    let rep_dur = rng.gen_range(0.25..0.4);
    let gap = rng.gen_range(0.05..0.1);
    let duration = reps as f32 * (rep_dur + gap);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let noise_dur = rng.gen_range(0.04..0.08);
    let start_freq = rng.gen_range(400.0..600.0);
    let end_freq = rng.gen_range(80.0..150.0);
    for rep in 0..reps {
        let offset = (rep as f32 * (rep_dur + gap) * sr) as usize;
        let n = (rep_dur * sr) as usize;
        let noise_n = (noise_dur * sr) as usize;
        let mut filter = StateVariableFilter::new(FilterMode::Lowpass, start_freq, rng.gen_range(0.3..0.6), sr);
        let mut osc = Oscillator::new(Waveform::Sine, start_freq, sr);
        for j in 0..n {
            let idx = offset + j;
            if idx >= total { break; }
            let t = j as f32 / sr;
            if j < noise_n {
                let noise: f32 = rng.gen_range(-1.0..1.0);
                let env = (1.0 - t / noise_dur).max(0.0);
                buf[idx] = noise * env * 0.5;
            } else {
                let st = (j - noise_n) as f32 / sr;
                let sine_dur = rep_dur - noise_dur;
                let frac = st / sine_dur;
                let freq = start_freq + (end_freq - start_freq) * frac;
                osc.set_freq(freq);
                filter.set_cutoff(freq * 2.0);
                let env = (1.0 - frac).max(0.0).powf(0.7);
                buf[idx] = filter.tick(osc.tick() * env * 0.5);
            }
        }
    }
    buf
}

fn denied_ringmod_rejection(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.5..0.9);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let f1_start = rng.gen_range(300.0..500.0);
    let f2_start = rng.gen_range(350.0..550.0);
    let drop_amt = rng.gen_range(0.3..0.6);
    let mut osc1 = Oscillator::new(Waveform::Square, f1_start, sr);
    let mut osc2 = Oscillator::new(Waveform::Square, f2_start, sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(6..10), rng.gen_range(1..3));
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        osc1.set_freq(f1_start * (1.0 - frac * drop_amt));
        osc2.set_freq(f2_start * (1.0 - frac * drop_amt * 0.8));
        let ring = osc1.tick() * osc2.tick();
        let env = if t < 0.005 { t / 0.005 } else { (1.0 - frac).powf(0.5) };
        buf[i] = crusher.tick(ring * env * 0.45);
    }
    buf
}

// ==================== typing ====================

fn typing(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => typing_noise_clicks_hum(&mut rng, sr),
        1 => typing_bandpass_click_variety(&mut rng, sr),
        2 => typing_fm_key_pops(&mut rng, sr),
        _ => typing_bitcrushed_taps(&mut rng, sr),
    }
}

fn typing_noise_clicks_hum(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let hum_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let hum_amp = rng.gen_range(0.02..0.05);
    let mut hum_osc = Oscillator::new(Waveform::Sine, hum_freq, sr);
    let click_dur = rng.gen_range(0.002..0.006);
    let mut t = rng.gen_range(0.02..0.08);
    let mut keys: Vec<(f32, f32)> = Vec::new();
    while t < duration - 0.1 {
        let freq = rng.gen_range(2500.0..7000.0);
        keys.push((t, freq));
        let gap = rng.gen_range(0.03..0.14);
        t += if rng.gen_range(0..10) == 0 { gap + rng.gen_range(0.15..0.5) } else { gap };
    }
    for i in 0..total {
        let t = i as f32 / sr;
        let hum = hum_osc.tick() * hum_amp;
        let mut click = 0.0_f32;
        for &(kt, freq) in &keys {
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

fn typing_bandpass_click_variety(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let click_dur = rng.gen_range(0.003..0.007);
    let mut t = rng.gen_range(0.02..0.06);
    let mut keys: Vec<(f32, f32)> = Vec::new();
    while t < duration - 0.1 {
        let center = rng.gen_range(1000.0..8000.0);
        keys.push((t, center));
        let gap = rng.gen_range(0.03..0.12);
        t += if rng.gen_range(0..8) == 0 { gap + rng.gen_range(0.1..0.4) } else { gap };
    }
    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;
        for &(kt, center) in &keys {
            let dt = t - kt;
            if dt >= 0.0 && dt < click_dur {
                let noise: f32 = rng.gen_range(-1.0..1.0);
                let env = (1.0 - dt / click_dur).powf(2.0);
                let bp_factor = (dt * center * std::f32::consts::TAU).sin();
                sample += noise * env * 0.45 * bp_factor;
            }
        }
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = sample * env;
    }
    buf
}

fn typing_fm_key_pops(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut t = rng.gen_range(0.02..0.06);
    let mut keys: Vec<(f32, f32, f32)> = Vec::new();
    while t < duration - 0.1 {
        let carrier = rng.gen_range(1500.0..4000.0);
        let mod_idx = rng.gen_range(3.0..8.0);
        keys.push((t, carrier, mod_idx));
        let gap = rng.gen_range(0.03..0.1);
        t += if rng.gen_range(0..10) == 0 { gap + rng.gen_range(0.12..0.4) } else { gap };
    }
    let pop_dur = rng.gen_range(0.001..0.003);
    let ratio = rng.gen_range(1.5..4.0);
    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;
        for &(kt, carrier, mod_idx) in &keys {
            let dt = t - kt;
            if dt >= 0.0 && dt < pop_dur {
                let phase = dt * carrier;
                let mod_phase = dt * carrier * ratio;
                let mod_sig = (mod_phase * std::f32::consts::TAU).sin() * mod_idx;
                let car_sig = (phase * std::f32::consts::TAU + mod_sig).sin();
                let env = (1.0 - dt / pop_dur).powf(1.5);
                sample += car_sig * env * 0.35;
            }
        }
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = sample * env;
    }
    buf
}

fn typing_bitcrushed_taps(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut crusher = Bitcrusher::new(rng.gen_range(6..10), rng.gen_range(1..3));
    let res_freq = rng.gen_range(80.0..200.0);
    let mut res_osc = Oscillator::new(Waveform::Sine, res_freq, sr);
    let tap_dur = rng.gen_range(0.003..0.008);
    let mut t = rng.gen_range(0.02..0.06);
    let mut keys: Vec<f32> = Vec::new();
    while t < duration - 0.1 {
        keys.push(t);
        let gap = rng.gen_range(0.03..0.12);
        t += if rng.gen_range(0..10) == 0 { gap + rng.gen_range(0.12..0.45) } else { gap };
    }
    for i in 0..total {
        let t = i as f32 / sr;
        let mut tap = 0.0_f32;
        for &kt in &keys {
            let dt = t - kt;
            if dt >= 0.0 && dt < tap_dur {
                let phase = dt * rng.gen_range(2000.0..5000.0);
                let env = (1.0 - dt / tap_dur).powf(2.0);
                tap += synth::triangle(phase) * env * 0.4;
            }
        }
        let crushed = crusher.tick(tap);
        let res = res_osc.tick() * 0.03 * if tap.abs() > 0.01 { 1.0 } else { 0.3 };
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = (crushed + res) * env;
    }
    buf
}

// ==================== scroll ====================

fn scroll(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => scroll_freq_hopping_pips(&mut rng, sr),
        1 => scroll_filtered_noise_burble(&mut rng, sr),
        2 => scroll_ringmod_data(&mut rng, sr),
        _ => scroll_fm_staccato(&mut rng, sr),
    }
}

fn scroll_freq_hopping_pips(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let freq_lo = rng.gen_range(600.0..1200.0);
    let freq_hi = rng.gen_range(2500.0..5000.0);
    let pip_rate = rng.gen_range(0.006..0.015);
    let smooth = rng.gen_range(0.008..0.025);
    let mut freq_target = rng.gen_range(freq_lo..freq_hi);
    let mut freq_current = freq_target;
    let mut phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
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
        let pip = synth::sine(phase) * pip_env * 0.35;
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = pip * env;
    }
    buf
}

fn scroll_filtered_noise_burble(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, 2000.0, rng.gen_range(0.6..0.85), sr);
    let step_rate = rng.gen_range(0.005..0.012);
    let lo = rng.gen_range(500.0..1500.0);
    let hi = rng.gen_range(3000.0..7000.0);
    let mut step_timer = 0.0_f32;
    let mut target_cutoff = rng.gen_range(lo..hi);
    for i in 0..total {
        let t = i as f32 / sr;
        step_timer += 1.0 / sr;
        if step_timer > step_rate {
            step_timer = 0.0;
            target_cutoff = rng.gen_range(lo..hi);
        }
        filter.set_cutoff(target_cutoff);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = filter.tick(noise) * env * 0.5;
    }
    buf
}

fn scroll_ringmod_data(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base_freq = rng.gen_range(300.0..600.0);
    let mut osc1 = Oscillator::new(Waveform::Sine, base_freq, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, base_freq * 1.5, sr);
    let step_rate = rng.gen_range(0.008..0.02);
    let mut step_timer = 0.0_f32;
    let semitone = 2.0_f32.powf(1.0 / 12.0);
    let mut note_offset: i32 = 0;
    for i in 0..total {
        let t = i as f32 / sr;
        step_timer += 1.0 / sr;
        if step_timer > step_rate {
            step_timer = 0.0;
            note_offset = rng.gen_range(-5..8);
        }
        let stepped_freq = base_freq * semitone.powi(note_offset);
        osc2.set_freq(stepped_freq);
        let ring = osc1.tick() * osc2.tick();
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = ring * env * 0.4;
    }
    buf
}

fn scroll_fm_staccato(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let tone_dur_ms = rng.gen_range(3.0..8.0);
    let tone_dur = tone_dur_ms / 1000.0;
    let gap = rng.gen_range(0.003..0.008);
    let cycle = tone_dur + gap;
    let ratio = rng.gen_range(1.5..4.0);
    let mod_idx = rng.gen_range(2.0..6.0);
    for i in 0..total {
        let t = i as f32 / sr;
        let pos = t % cycle;
        if pos < tone_dur {
            let freq = rng.gen_range(500.0..3000.0);
            let phase = pos * freq;
            let mod_phase = pos * freq * ratio;
            let mod_sig = (mod_phase * std::f32::consts::TAU).sin() * mod_idx;
            let sample = (phase * std::f32::consts::TAU + mod_sig).sin();
            let env = (1.0 - pos / tone_dur).powf(1.0);
            let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
            buf[i] = sample * env * overall * 0.35;
        }
    }
    buf
}

// ==================== download ====================

fn download(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => download_pip_sequence(&mut rng, sr),
        1 => download_pulse_train(&mut rng, sr),
        2 => download_fm_progress(&mut rng, sr),
        _ => download_noise_tone_interleave(&mut rng, sr),
    }
}

fn download_pip_sequence(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier_freq = rng.gen_range(900.0..1500.0);
    let pip_freq = rng.gen_range(1500.0..2200.0);
    let pip_interval = rng.gen_range(0.15..0.3);
    let mark_every = rng.gen_range(4..7) as u32;
    let mark_freq = pip_freq * rng.gen_range(1.05..1.15);
    let mut crusher = Bitcrusher::new(rng.gen_range(7..11), 1);
    let mut carrier = Oscillator::new(Waveform::Sine, carrier_freq, sr);
    let mut osc = Oscillator::new(Waveform::Sine, pip_freq, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let car = carrier.tick() * 0.05;
        let pip_idx = (t / pip_interval) as u32;
        let pip_phase = (t % pip_interval) / pip_interval;
        let freq = if pip_idx % mark_every == mark_every - 1 { mark_freq } else { pip_freq };
        osc.set_freq(freq);
        let pip = if pip_phase < 0.1 {
            osc.tick() * (1.0 - pip_phase / 0.1).powf(1.5) * 0.4
        } else { osc.tick(); 0.0 };
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick((car + pip) * env);
    }
    buf
}

fn download_pulse_train(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base_freq = rng.gen_range(800.0..1400.0);
    let burst_dur = rng.gen_range(0.01..0.03);
    let burst_gap = rng.gen_range(0.12..0.25);
    let milestones = rng.gen_range(3..6) as u32;
    let freq_step = rng.gen_range(100.0..300.0);
    for i in 0..total {
        let t = i as f32 / sr;
        let burst_idx = (t / burst_gap) as u32;
        let burst_pos = t % burst_gap;
        let milestone = burst_idx / milestones;
        let freq = base_freq + milestone as f32 * freq_step;
        let duty = 0.1 + (t / duration) * 0.4;
        if burst_pos < burst_dur {
            let phase = burst_pos * freq;
            let wave = if (phase.fract()) < duty { 1.0 } else { -1.0 };
            let env = (1.0 - burst_pos / burst_dur).powf(1.0);
            let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
            buf[i] = wave * env * overall * 0.35;
        }
    }
    buf
}

fn download_fm_progress(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier = rng.gen_range(1000.0..1800.0);
    let ratio = rng.gen_range(2.0..4.0);
    let max_idx = rng.gen_range(4.0..8.0);
    let pip_interval = rng.gen_range(0.12..0.22);
    let pip_dur = rng.gen_range(0.03..0.06);
    let mut fm = FmPair::new(carrier, carrier * ratio, max_idx, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let pip_pos = t % pip_interval;
        fm.set_mod_index(max_idx * (1.0 - frac));
        if pip_pos < pip_dur {
            let env = (1.0 - pip_pos / pip_dur).powf(1.2);
            let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
            buf[i] = fm.tick() * env * overall * 0.45;
        } else {
            fm.tick();
        }
    }
    buf
}

fn download_noise_tone_interleave(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let slot_dur = rng.gen_range(0.06..0.12);
    let ack_freq = rng.gen_range(1200.0..2000.0);
    let mut osc = Oscillator::new(Waveform::Sine, ack_freq, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, 3000.0, rng.gen_range(0.3..0.6), sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let slot_idx = (t / slot_dur) as u32;
        let slot_pos = t % slot_dur;
        let env = (1.0 - slot_pos / slot_dur).max(0.0).powf(0.8);
        let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        let sample = if slot_idx % 2 == 0 {
            let noise: f32 = rng.gen_range(-1.0..1.0);
            filter.set_cutoff(rng.gen_range(1500.0..5000.0));
            filter.tick(noise) * 0.4
        } else {
            osc.tick() * 0.35
        };
        buf[i] = sample * env * overall;
    }
    buf
}

// ==================== hack ====================

fn hack(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => hack_type_pip_burst_success(&mut rng, sr),
        1 => hack_fm_escalation(&mut rng, sr),
        2 => hack_filtered_noise_morphing(&mut rng, sr),
        _ => hack_bitcrushed_cascade(&mut rng, sr),
    }
}

fn hack_type_pip_burst_success(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let type_end = rng.gen_range(1.2..2.0);
    let pip_end = duration - rng.gen_range(0.8..1.5);
    let burst_start = pip_end - 0.3;
    let burst_end = pip_end + rng.gen_range(0.3..0.6);
    let success_start = burst_end;
    let hum_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum = Oscillator::new(Waveform::Sine, hum_freq, sr);
    let mut t_key = 0.05_f32;
    let mut keys: Vec<f32> = Vec::new();
    while t_key < type_end { keys.push(t_key); t_key += rng.gen_range(0.02..0.09); }
    let mut pip_phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    let mut crusher = Bitcrusher::new(rng.gen_range(6..10), 1);
    let success_freqs = [rng.gen_range(700.0..1000.0), rng.gen_range(1100.0..1500.0)];
    let mut burst_phase = 0.0_f32;
    let burst_hash = rng.r#gen::<u32>();
    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;
        if t < type_end + 0.3 {
            let hum_s = hum.tick() * 0.02;
            let mut click = 0.0_f32;
            for &kt in &keys {
                let dt = t - kt;
                if dt >= 0.0 && dt < 0.003 {
                    let noise: f32 = rng.gen_range(-1.0..1.0);
                    click += noise * (1.0 - dt / 0.003).powf(2.0) * 0.35;
                }
            }
            let fade = if t > type_end { ((type_end + 0.3 - t) / 0.3).max(0.0) } else { 1.0 };
            sample += (hum_s + click) * fade;
        }
        if t >= type_end - 0.3 && t < pip_end {
            let pt = t - (type_end - 0.3);
            let frac = pt / (pip_end - type_end + 0.3);
            let interval = 0.12 * (1.0 - frac * 0.85);
            pip_timer += 1.0 / sr;
            if pip_timer >= interval { pip_timer = 0.0; }
            if pip_timer < 0.015 {
                pip_phase += rng.gen_range(600.0..3500.0) / sr;
                let env = (1.0 - pip_timer / 0.015).powf(1.5) * (pt / 0.3).min(1.0);
                sample += synth::sine(pip_phase) * env * 0.35;
            }
        }
        if t >= burst_start && t < burst_end {
            let bt = t - burst_start;
            let bit_idx = (bt * rng.gen_range(60.0..100.0)) as u32;
            let freq = match bit_idx.wrapping_mul(burst_hash) % 3 { 0 => 1200.0, 1 => 2400.0, _ => 1800.0 };
            burst_phase += freq / sr;
            let env = if bt < 0.1 { bt / 0.1 } else { ((burst_end - burst_start - bt) / 0.1).max(0.0).min(1.0) };
            sample += crusher.tick(synth::square(burst_phase) * 0.25 + synth::sine(burst_phase) * 0.2) * env;
        }
        if t >= success_start {
            let st = t - success_start;
            let env = (1.0 - st / 0.5).max(0.0);
            for &f in &success_freqs { sample += synth::sine(f * st) * env * 0.2; }
        }
        buf[i] = sample;
    }
    buf
}

fn hack_fm_escalation(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let phase1_end = rng.gen_range(1.0..1.8);
    let phase2_end = duration - rng.gen_range(0.6..1.0);
    let phase3_end = duration;
    let click_carrier = rng.gen_range(2000.0..4000.0);
    let pip_base = rng.gen_range(600.0..1000.0);
    let resolve_freq = rng.gen_range(800.0..1200.0);
    let ratio = rng.gen_range(2.0..4.0);
    let mut fm = FmPair::new(click_carrier, click_carrier * ratio, 5.0, sr);
    let mut click_timer = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;
        if t < phase1_end {
            click_timer += 1.0 / sr;
            let interval = rng.gen_range(0.03..0.09);
            if click_timer >= interval { click_timer = 0.0; }
            if click_timer < 0.002 {
                fm.set_carrier_freq(click_carrier);
                fm.set_mod_index(rng.gen_range(4.0..8.0));
                let env = (1.0 - click_timer / 0.002).powf(2.0);
                sample += fm.tick() * env * 0.3;
            } else { fm.tick(); }
        }
        if t >= phase1_end * 0.8 && t < phase2_end {
            let pt = t - phase1_end * 0.8;
            let frac = pt / (phase2_end - phase1_end * 0.8);
            let interval = 0.1 * (1.0 - frac * 0.8);
            pip_timer += 1.0 / sr;
            if pip_timer >= interval { pip_timer = 0.0; }
            if pip_timer < 0.02 {
                let freq = pip_base * (1.0 + frac * 2.0);
                fm.set_carrier_freq(freq);
                fm.set_mod_index(3.0 + frac * 4.0);
                let env = (1.0 - pip_timer / 0.02).powf(1.2) * (pt / 0.3).min(1.0);
                sample += fm.tick() * env * 0.35;
            } else { fm.tick(); }
        }
        if t >= phase2_end {
            let st = t - phase2_end;
            let remain = phase3_end - phase2_end;
            fm.set_carrier_freq(resolve_freq);
            fm.set_mod_index(0.5 * (1.0 - st / remain).max(0.0));
            let env = (1.0 - st / remain).max(0.0).powf(0.4);
            sample += fm.tick() * env * 0.4;
        }
        buf[i] = sample;
    }
    buf
}

fn hack_filtered_noise_morphing(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let p1_end = duration * rng.gen_range(0.2..0.3);
    let p2_end = duration * rng.gen_range(0.5..0.65);
    let p3_end = duration * rng.gen_range(0.75..0.85);
    let target_freq = rng.gen_range(1000.0..2000.0);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, 3000.0, 0.3, sr);
    let mut osc = Oscillator::new(Waveform::Sine, target_freq, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        let sample = if t < p1_end {
            let noise: f32 = rng.gen_range(-1.0..1.0);
            filter.set_cutoff(rng.gen_range(500.0..8000.0));
            filter.set_resonance(0.3);
            filter.tick(noise) * 0.45
        } else if t < p2_end {
            let frac = (t - p1_end) / (p2_end - p1_end);
            let sweep_freq = 200.0 + frac * 4000.0;
            filter.set_cutoff(sweep_freq);
            filter.set_resonance(0.3 + frac * 0.4);
            let noise: f32 = rng.gen_range(-1.0..1.0);
            filter.tick(noise) * 0.45
        } else if t < p3_end {
            let frac = (t - p2_end) / (p3_end - p2_end);
            filter.set_cutoff(target_freq);
            filter.set_resonance(0.7 + frac * 0.25);
            let noise: f32 = rng.gen_range(-1.0..1.0);
            let filtered = filter.tick(noise);
            let tone = osc.tick() * frac;
            filtered * (1.0 - frac) * 0.45 + tone * 0.4
        } else {
            let frac = (t - p3_end) / (duration - p3_end);
            let env = (1.0 - frac).max(0.0).powf(0.5);
            osc.tick() * env * 0.45
        };
        buf[i] = sample * overall;
    }
    buf
}

fn hack_bitcrushed_cascade(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let p1_end = duration * rng.gen_range(0.25..0.35);
    let p2_end = duration * rng.gen_range(0.5..0.65);
    let p3_end = duration * rng.gen_range(0.75..0.85);
    let mut crusher12 = Bitcrusher::new(12, 1);
    let mut crusher8 = Bitcrusher::new(8, 2);
    let mut crusher4 = Bitcrusher::new(4, 3);
    let hum_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum = Oscillator::new(Waveform::Sine, hum_freq, sr);
    let success_freq = rng.gen_range(800.0..1200.0);
    let mut success_osc = Oscillator::new(Waveform::Sine, success_freq, sr);
    let mut click_timer = 0.0_f32;
    let mut scan_phase = 0.0_f32;
    for i in 0..total {
        let t = i as f32 / sr;
        let overall = if t < 0.08 { t / 0.08 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        let sample = if t < p1_end {
            click_timer += 1.0 / sr;
            let interval = rng.gen_range(0.03..0.1);
            if click_timer >= interval { click_timer = 0.0; }
            let raw = if click_timer < 0.003 {
                let noise: f32 = rng.gen_range(-1.0..1.0);
                noise * (1.0 - click_timer / 0.003).powf(2.0) * 0.4
            } else { hum.tick() * 0.02 };
            crusher12.tick(raw)
        } else if t < p2_end {
            scan_phase += rng.gen_range(800.0..3000.0) / sr;
            let pip_env = ((t - p1_end) * 30.0 % 1.0).powf(0.5) * 0.4;
            crusher8.tick(synth::sine(scan_phase) * pip_env)
        } else if t < p3_end {
            let frac = (t - p2_end) / (p3_end - p2_end);
            let noise: f32 = rng.gen_range(-1.0..1.0);
            let burst = noise * 0.5 * (1.0 - (frac * 10.0 % 1.0).powf(0.3));
            crusher4.tick(burst)
        } else {
            let st = t - p3_end;
            let remain = duration - p3_end;
            let env = (1.0 - st / remain).max(0.0).powf(0.4);
            success_osc.tick() * env * 0.45
        };
        buf[i] = sample * overall;
    }
    buf
}

// ==================== alert_red ====================

fn alert_red(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => alert_distorted_square(&mut rng, sr),
        1 => alert_fm_siren(&mut rng, sr),
        2 => alert_noise_gated(&mut rng, sr),
        _ => alert_ringmod_klaxon(&mut rng, sr),
    }
}

fn alert_distorted_square(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let num_notes = rng.gen_range(2..4);
    let pattern: Vec<f32> = (0..num_notes).map(|_| rng.gen_range(200.0..600.0)).collect();
    let note_len = rng.gen_range(0.1..0.2);
    let cycle_len = pattern.len() as f32 * note_len + rng.gen_range(0.03..0.08);
    let max_drive = rng.gen_range(3.0..6.0);
    let mut osc = Oscillator::new(Waveform::Square, 400.0, sr);
    let clip = SoftClip::new(1.0);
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
        } else { osc.tick(); }
    }
    buf
}

fn alert_fm_siren(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let center = rng.gen_range(400.0..700.0);
    let sweep_range = rng.gen_range(200.0..400.0);
    let lfo_rate = rng.gen_range(1.5..4.0);
    let mod_idx = rng.gen_range(3.0..7.0);
    let ratio = rng.gen_range(1.5..3.0);
    let mut fm = FmPair::new(center, center * ratio, mod_idx, sr);
    let mut lfo = Oscillator::new(Waveform::Triangle, lfo_rate, sr);
    let clip = SoftClip::new(rng.gen_range(2.0..4.0));
    for i in 0..total {
        let t = i as f32 / sr;
        let lfo_val = lfo.tick();
        let freq = center + lfo_val * sweep_range;
        fm.set_carrier_freq(freq);
        fm.set_mod_freq(freq * ratio);
        let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = clip.tick(fm.tick() * overall * 0.5);
    }
    buf
}

fn alert_noise_gated(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let gate_freq = rng.gen_range(3.0..8.0);
    let bp_center = rng.gen_range(800.0..2000.0);
    let bp_q = rng.gen_range(0.6..0.85);
    let mut gate_osc = Oscillator::new(Waveform::Square, gate_freq, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, bp_center, bp_q, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let gate = (gate_osc.tick() + 1.0) * 0.5;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let filtered = filter.tick(noise);
        let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = filtered * gate * overall * 0.5;
    }
    buf
}

fn alert_ringmod_klaxon(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let f1 = rng.gen_range(150.0..350.0);
    let f2 = rng.gen_range(180.0..400.0);
    let rate_increase = rng.gen_range(1.5..3.0);
    let mut osc1 = Oscillator::new(Waveform::Saw, f1, sr);
    let mut osc2 = Oscillator::new(Waveform::Saw, f2, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let rate_mult = 1.0 + frac * rate_increase;
        osc1.set_freq(f1 * rate_mult);
        osc2.set_freq(f2 * rate_mult * rng.gen_range(0.99..1.01));
        let ring = osc1.tick() * osc2.tick();
        let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = ring * overall * 0.4;
    }
    buf
}

// ==================== incoming ====================

fn incoming(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => incoming_rising_pips_delay(&mut rng, sr),
        1 => incoming_fm_notification(&mut rng, sr),
        2 => incoming_filtered_chirps(&mut rng, sr),
        _ => incoming_pulse_wave(&mut rng, sr),
    }
}

fn incoming_rising_pips_delay(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base = rng.gen_range(500.0..800.0);
    let num_pips = rng.gen_range(3..5);
    let pip_dur = 0.1;
    let pips: Vec<(f32, f32)> = (0..num_pips)
        .map(|i| {
            let start = i as f32 * rng.gen_range(0.15..0.25);
            let freq = base * (1.0 + i as f32 * rng.gen_range(0.2..0.4));
            (start, freq)
        })
        .collect();
    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;
        for &(start, freq) in &pips {
            let dt = t - start;
            if dt >= 0.0 && dt < pip_dur {
                let env = (1.0 - dt / pip_dur).powf(0.7);
                sample += synth::sine(freq * dt) * env * 0.5;
            }
        }
        buf[i] = sample;
    }
    apply_delay(&mut buf, rng, sr);
    apply_reverb(&mut buf, rng, sr);
    buf
}

fn incoming_fm_notification(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base = rng.gen_range(600.0..1000.0);
    let num_notes = rng.gen_range(3..5);
    let ratio = rng.gen_range(2.0..4.0);
    let max_idx = rng.gen_range(3.0..6.0);
    let note_dur = rng.gen_range(0.08..0.15);
    let note_gap = rng.gen_range(0.12..0.22);
    for n in 0..num_notes {
        let start = n as f32 * note_gap;
        let freq = base * (1.0 + n as f32 * rng.gen_range(0.15..0.3));
        let idx = max_idx * (1.0 - n as f32 / num_notes as f32 * 0.7);
        let mut fm = FmPair::new(freq, freq * ratio, idx, sr);
        let s = (start * sr) as usize;
        let len = (note_dur * sr) as usize;
        for j in 0..len {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / note_dur).max(0.0).powf(0.5) };
            fm.set_mod_index(idx * (1.0 - t / note_dur).max(0.0));
            buf[s + j] += fm.tick() * env * 0.45;
        }
    }
    apply_delay(&mut buf, rng, sr);
    buf
}

fn incoming_filtered_chirps(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let num_chirps = rng.gen_range(3..5);
    let chirp_dur = rng.gen_range(0.03..0.06);
    let chirp_gap = rng.gen_range(0.15..0.25);
    let base_start = rng.gen_range(400.0..800.0);
    let base_end = rng.gen_range(2000.0..4000.0);
    let q = rng.gen_range(0.4..0.7);
    for c in 0..num_chirps {
        let offset = c as f32 * chirp_gap;
        let height_mult = 1.0 + c as f32 * rng.gen_range(0.2..0.4);
        let start_f = base_start * height_mult;
        let end_f = base_end * height_mult;
        let s = (offset * sr) as usize;
        let n = (chirp_dur * sr) as usize;
        let mut osc = Oscillator::new(Waveform::Sine, start_f, sr);
        let mut filter = StateVariableFilter::new(FilterMode::Bandpass, start_f, q, sr);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let frac = t / chirp_dur;
            let freq = start_f * (end_f / start_f).powf(frac);
            osc.set_freq(freq);
            filter.set_cutoff(freq * 1.2);
            let env = (1.0 - frac).powf(0.5);
            buf[s + j] += filter.tick(osc.tick() * env * 0.5);
        }
    }
    apply_reverb(&mut buf, rng, sr);
    buf
}

fn incoming_pulse_wave(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base = rng.gen_range(500.0..800.0);
    let num_notes = rng.gen_range(3..5);
    let note_dur = rng.gen_range(0.08..0.15);
    let note_gap = rng.gen_range(0.15..0.25);
    let start_duty = rng.gen_range(0.4..0.5);
    let end_duty = rng.gen_range(0.1..0.2);
    for n in 0..num_notes {
        let start = n as f32 * note_gap;
        let freq = base * (1.0 + n as f32 * rng.gen_range(0.2..0.35));
        let duty = start_duty + (end_duty - start_duty) * (n as f32 / num_notes as f32);
        let mut osc = Oscillator::new(Waveform::Pulse(duty), freq, sr);
        let s = (start * sr) as usize;
        let len = (note_dur * sr) as usize;
        for j in 0..len {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / note_dur).max(0.0).powf(0.5) };
            buf[s + j] += osc.tick() * env * 0.4;
        }
    }
    let mut chorus = Chorus::new(rng.gen_range(1.0..2.5), rng.gen_range(3.0..6.0), rng.gen_range(5.0..12.0), rng.gen_range(0.3..0.5), 0.0, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.4..0.7), 0.5, rng.gen_range(0.25..0.45), sr);
    for s in buf.iter_mut() {
        *s = reverb.tick(chorus.tick(*s));
    }
    buf
}

// ==================== lock_on ====================

fn lock_on(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => lockon_sweep_click_fm(&mut rng, sr),
        1 => lockon_converging_sweeps(&mut rng, sr),
        2 => lockon_noise_narrowing(&mut rng, sr),
        _ => lockon_ringmod_convergence(&mut rng, sr),
    }
}

fn lockon_sweep_click_fm(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.2..2.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let sweep_start = rng.gen_range(150.0..300.0);
    let sweep_end = rng.gen_range(3000.0..5000.0);
    let sweep_dur = rng.gen_range(0.03..0.07);
    let click_dur = 0.03;
    let lock_freq = rng.gen_range(1500.0..2500.0);
    let stabilize_rate = rng.gen_range(3.0..6.0);
    let fm_idx = rng.gen_range(0.3..0.8);
    let mut osc = Oscillator::new(Waveform::Sine, sweep_start, sr);
    let mut fm = FmPair::new(lock_freq, rng.gen_range(3.0..8.0) * lock_freq, fm_idx, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        if t < sweep_dur {
            let freq = sweep_start * (sweep_end / sweep_start).powf(t / sweep_dur);
            osc.set_freq(freq);
            let env = (1.0 - t / sweep_dur).powf(0.3);
            buf[i] = osc.tick() * env * 0.6;
        } else if t < sweep_dur + click_dur {
            let ct = t - sweep_dur;
            let env = (1.0 - ct / click_dur).max(0.0);
            let noise: f32 = rng.gen_range(-1.0..1.0);
            buf[i] = noise * env * 0.4;
        } else {
            let st = t - sweep_dur - click_dur;
            let wobble = (-st * stabilize_rate).exp();
            fm.set_mod_index(fm_idx * wobble);
            let remain = duration - sweep_dur - click_dur;
            let env = if st < 0.1 { st / 0.1 } else { (1.0 - st / remain).max(0.0).powf(0.3) };
            buf[i] = fm.tick() * env * 0.5;
        }
    }
    buf
}

fn lockon_converging_sweeps(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let target = rng.gen_range(1200.0..2200.0);
    let low_start = rng.gen_range(100.0..300.0);
    let high_start = rng.gen_range(5000.0..8000.0);
    let converge_time = duration * rng.gen_range(0.6..0.8);
    let mut osc_lo = Oscillator::new(Waveform::Sine, low_start, sr);
    let mut osc_hi = Oscillator::new(Waveform::Sine, high_start, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / converge_time).min(1.0);
        let freq_lo = low_start + (target - low_start) * frac;
        let freq_hi = high_start + (target - high_start) * frac;
        osc_lo.set_freq(freq_lo);
        osc_hi.set_freq(freq_hi);
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        let lock_pulse = if frac >= 1.0 {
            let st = t - converge_time;
            (-st * 5.0).exp() * 0.3
        } else { 0.0 };
        buf[i] = (osc_lo.tick() * 0.35 + osc_hi.tick() * 0.25 + lock_pulse) * env;
    }
    buf
}

fn lockon_noise_narrowing(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let target = rng.gen_range(1500.0..2500.0);
    let start_q = rng.gen_range(0.1..0.3);
    let end_q = rng.gen_range(0.9..0.98);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, target, start_q, sr);
    let converge_time = duration * rng.gen_range(0.7..0.85);
    let mut tone_osc = Oscillator::new(Waveform::Sine, target, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / converge_time).min(1.0);
        let q = start_q + (end_q - start_q) * frac * frac;
        filter.set_resonance(q);
        let cutoff = if frac < 1.0 {
            let wander = rng.gen_range(-200.0..200.0) * (1.0 - frac);
            target + wander
        } else { target };
        filter.set_cutoff(cutoff);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let filtered = filter.tick(noise);
        let tone_mix = if frac >= 0.9 { (frac - 0.9) / 0.1 } else { 0.0 };
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = (filtered * (1.0 - tone_mix) * 0.5 + tone_osc.tick() * tone_mix * 0.45) * env;
    }
    buf
}

fn lockon_ringmod_convergence(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let target = rng.gen_range(800.0..1500.0);
    let f1_start = rng.gen_range(300.0..600.0);
    let f2_start = rng.gen_range(1800.0..3000.0);
    let converge_time = duration * rng.gen_range(0.65..0.8);
    let mut osc1 = Oscillator::new(Waveform::Sine, f1_start, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, f2_start, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / converge_time).min(1.0);
        let f1 = f1_start + (target - f1_start) * frac;
        let f2 = f2_start + (target - f2_start) * frac;
        osc1.set_freq(f1);
        osc2.set_freq(f2);
        let ring = osc1.tick() * osc2.tick();
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = ring * env * 0.45;
    }
    buf
}

// ==================== charge_beam ====================

fn charge_beam(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => charge_rising_fm_chorus(&mut rng, sr),
        1 => charge_additive_build(&mut rng, sr),
        2 => charge_noise_to_tone(&mut rng, sr),
        _ => charge_ringmod_intensity(&mut rng, sr),
    }
}

fn charge_rising_fm_chorus(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(60.0..150.0);
    let end_freq = rng.gen_range(5000.0..10000.0);
    let fm_ratio = rng.gen_range(1.5..3.0);
    let max_fm_idx = rng.gen_range(1.5..3.0);
    let mut osc_sine = Oscillator::new(Waveform::Sine, start_freq, sr);
    let mut osc_saw = Oscillator::new(Waveform::Saw, start_freq, sr);
    let mut fm = FmPair::new(start_freq * fm_ratio, rng.gen_range(200.0..500.0), 0.0, sr);
    let mut chorus = Chorus::new(rng.gen_range(0.8..2.5), rng.gen_range(3.0..8.0), rng.gen_range(5.0..15.0), rng.gen_range(0.3..0.5), 0.0, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.4..0.7), 0.5, rng.gen_range(0.3..0.5), sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        osc_sine.set_freq(freq);
        osc_saw.set_freq(freq);
        let wave = osc_sine.tick() * (1.0 - frac) + osc_saw.tick() * frac;
        fm.set_mod_index(frac * max_fm_idx);
        fm.set_carrier_freq(freq * fm_ratio);
        let fm_val = fm.tick() * frac * 0.3;
        let env = if t < 0.1 { t / 0.1 } else { frac.powf(0.5) };
        let burst = if t > duration - 0.15 { (1.0 - (t - (duration - 0.15)) / 0.15) * 0.3 } else { 0.0 };
        let raw = (wave * 0.4 + fm_val) * env + burst;
        buf[i] = reverb.tick(chorus.tick(raw)) * 0.6;
    }
    buf
}

fn charge_additive_build(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(50.0..120.0);
    let end_freq = rng.gen_range(3000.0..6000.0);
    let num_harmonics = rng.gen_range(4..8);
    let filter_start = rng.gen_range(200.0..500.0);
    let filter_end = rng.gen_range(8000.0..12000.0);
    let mut oscs: Vec<Oscillator> = (0..num_harmonics)
        .map(|h| Oscillator::new(Waveform::Sine, start_freq * (h + 1) as f32, sr))
        .collect();
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, filter_start, rng.gen_range(0.3..0.6), sr);
    let burst_dur = rng.gen_range(0.1..0.2);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        let cutoff = filter_start * (filter_end / filter_start).powf(frac);
        filter.set_cutoff(cutoff);
        let mut sample = 0.0_f32;
        for (h, osc) in oscs.iter_mut().enumerate() {
            let harm_num = (h + 1) as f32;
            osc.set_freq(freq * harm_num);
            let harm_fade = ((frac * num_harmonics as f32 - h as f32) / 1.0).clamp(0.0, 1.0);
            sample += osc.tick() * harm_fade / harm_num;
        }
        let env = if t < 0.1 { t / 0.1 } else { frac.powf(0.4) };
        let burst = if t > duration - burst_dur {
            let bt = t - (duration - burst_dur);
            (1.0 - bt / burst_dur) * 0.4
        } else { 0.0 };
        buf[i] = filter.tick(sample * env * 0.5) + burst;
    }
    buf
}

fn charge_noise_to_tone(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let end_freq = rng.gen_range(3000.0..8000.0);
    let start_freq = rng.gen_range(60.0..150.0);
    let mut osc = Oscillator::new(Waveform::Saw, start_freq, sr);
    let clip = SoftClip::new(rng.gen_range(2.0..5.0));
    let max_delay = rng.gen_range(0.08..0.15);
    let mut delay = FeedbackDelay::new(max_delay, rng.gen_range(0.3..0.5), rng.gen_range(0.2..0.4), 6000.0, sr);
    let burst_dur = rng.gen_range(0.1..0.2);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let noise_amt = 1.0 - frac;
        let tone_amt = frac;
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        osc.set_freq(freq);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let tone = clip.tick(osc.tick());
        let mix = noise * noise_amt * 0.4 + tone * tone_amt * 0.4;
        let env = if t < 0.1 { t / 0.1 } else { frac.powf(0.3) };
        let burst = if t > duration - burst_dur {
            let bt = t - (duration - burst_dur);
            let noise2: f32 = rng.gen_range(-1.0..1.0);
            (noise2 * 0.3 + tone * 0.3) * (1.0 - bt / burst_dur)
        } else { 0.0 };
        buf[i] = delay.tick(mix * env) + burst;
    }
    buf
}

fn charge_ringmod_intensity(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(60.0..150.0);
    let end_freq = rng.gen_range(4000.0..8000.0);
    let rm_start = rng.gen_range(30.0..80.0);
    let rm_end = rng.gen_range(2000.0..5000.0);
    let mut osc = Oscillator::new(Waveform::Sine, start_freq, sr);
    let mut rm = RingModulator::new(rm_start, sr);
    let max_drive = rng.gen_range(3.0..8.0);
    let burst_dur = rng.gen_range(0.1..0.2);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        let rm_freq = rm_start * (rm_end / rm_start).powf(frac);
        osc.set_freq(freq);
        rm.set_freq(rm_freq);
        let drive = 1.0 + frac * max_drive;
        let raw = rm.tick(osc.tick());
        let clipped = (raw * drive).tanh();
        let env = if t < 0.1 { t / 0.1 } else { frac.powf(0.4) };
        let burst = if t > duration - burst_dur {
            let bt = t - (duration - burst_dur);
            (1.0 - bt / burst_dur) * 0.3
        } else { 0.0 };
        buf[i] = clipped * env * 0.5 + burst;
    }
    buf
}
