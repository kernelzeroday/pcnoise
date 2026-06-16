use super::{split_seed, SoundDef};
use crate::dsp::effects::{Bitcrusher, FeedbackDelay, SchroederReverb, SoftClip, RingModulator};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "boot", category: "classic", description: "BIOS-style startup sequence — ascending tones with digital chirps", render: boot_sequence },
    SoundDef { name: "modem", category: "classic", description: "Dial-up modem handshake negotiation", render: modem_handshake },
    SoundDef { name: "scan", category: "classic", description: "Sci-fi radar/scanner frequency sweep", render: scanner_sweep },
    SoundDef { name: "beep", category: "classic", description: "Sharp terminal acknowledge beep", render: terminal_beep },
    SoundDef { name: "burst", category: "classic", description: "Rapid data transmission burst", render: data_burst },
    SoundDef { name: "glitch", category: "classic", description: "Digital corruption / buffer overflow artifact", render: digital_glitch },
    SoundDef { name: "hum", category: "classic", description: "CRT monitor electromagnetic hum", render: crt_hum },
    SoundDef { name: "alarm", category: "classic", description: "Retro warning klaxon", render: alarm_klaxon },
    SoundDef { name: "power", category: "classic", description: "System power-up capacitor charge", render: power_up },
    SoundDef { name: "transmit", category: "classic", description: "Encoded signal transmission", render: transmission },
    SoundDef { name: "decrypt", category: "classic", description: "Data decryption processing sequence", render: decrypt_sequence },
    SoundDef { name: "sonar", category: "classic", description: "Sonar ping with reverb tail", render: sonar_ping },
];

// ========================================================================
// boot
// ========================================================================

fn boot_sequence(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => boot_chip_arpeggio(&mut rng, sr),
        1 => boot_fm_cascade(&mut rng, sr),
        2 => boot_filtered_noise_bursts(&mut rng, sr),
        _ => boot_granular_chirps(&mut rng, sr),
    }
}

fn boot_chip_arpeggio(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let duty = rng.gen_range(0.15..0.45);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), 200.0, sr);
    let crush_bits = rng.gen_range(4..8);
    let crush_rate = rng.gen_range(1..4);
    let mut crusher = Bitcrusher::new(crush_bits, crush_rate);
    let num_notes = rng.gen_range(8..16);
    let base_freq = rng.gen_range(300.0..600.0);
    let mut t_cursor = 0.0_f32;

    for i in 0..num_notes {
        let semitones = i as f32 * rng.gen_range(1.5..3.5);
        let freq = base_freq * (2.0_f32).powf(semitones / 12.0);
        let len = rng.gen_range(0.04..0.15);
        let gap = rng.gen_range(0.01..0.08);
        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / len).max(0.0).powf(0.5) };
            buf[s + j] += crusher.tick(osc.tick() * env * 0.65);
        }
        t_cursor += len + gap;
        if t_cursor >= duration { break; }
    }
    buf
}

fn boot_fm_cascade(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let base_carrier = rng.gen_range(400.0..800.0);
    let ratio = rng.gen_range(1.5..4.0);
    let max_index = rng.gen_range(3.0..8.0);
    let mut fm = FmPair::new(base_carrier, base_carrier * ratio, 0.0, sr);
    let num_bells = rng.gen_range(5..10);
    let mut t_cursor = 0.0_f32;

    for i in 0..num_bells {
        let rise = i as f32 / num_bells as f32;
        let freq = base_carrier * (1.0 + rise * rng.gen_range(1.5..3.0));
        let len = rng.gen_range(0.08..0.25);
        let gap = rng.gen_range(0.02..0.1);
        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        fm.set_carrier_freq(freq);
        fm.set_mod_freq(freq * ratio);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let idx = max_index * rise * (1.0 - t / len).max(0.0);
            fm.set_mod_index(idx);
            let env = if t < 0.002 { t / 0.002 } else { (1.0 - t / len).max(0.0).powf(0.7) };
            buf[s + j] += fm.tick() * env * 0.6;
        }
        t_cursor += len + gap;
        if t_cursor >= duration { break; }
    }
    buf
}

fn boot_filtered_noise_bursts(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let num_bursts = rng.gen_range(6..14);
    let mut t_cursor = 0.0_f32;
    let q = rng.gen_range(0.7..0.95);

    for i in 0..num_bursts {
        let center = rng.gen_range(400.0..4000.0) + i as f32 * rng.gen_range(100.0..300.0);
        let len = rng.gen_range(0.03..0.12);
        let gap = rng.gen_range(0.01..0.1);
        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        let mut filter = StateVariableFilter::new(FilterMode::Bandpass, center, q, sr);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let noise: f32 = rng.gen_range(-1.0..1.0);
            let env = if t < 0.002 { t / 0.002 } else { (1.0 - t / len).max(0.0).powf(1.2) };
            buf[s + j] += filter.tick(noise) * env * 0.7;
        }
        t_cursor += len + gap;
        if t_cursor >= duration { break; }
    }
    buf
}

fn boot_granular_chirps(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let num_chirps = rng.gen_range(10..20);
    let base_start = rng.gen_range(200.0..500.0);
    let base_end = rng.gen_range(1500.0..4000.0);
    let mut t_cursor = 0.0_f32;

    for i in 0..num_chirps {
        let frac = i as f32 / num_chirps as f32;
        let start_f = base_start + frac * (base_end - base_start) * rng.gen_range(0.5..1.0);
        let end_f = start_f * rng.gen_range(1.2..2.5);
        let len = rng.gen_range(0.015..0.06);
        let overlap = rng.gen_range(-0.02..0.03);
        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        let mut phase = 0.0_f32;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let freq = start_f + (end_f - start_f) * (t / len);
            phase += freq / sr;
            let env = (1.0 - (2.0 * t / len - 1.0).abs()).max(0.0);
            buf[s + j] += (phase * std::f32::consts::TAU).sin() * env * 0.5;
        }
        t_cursor += (len - overlap).max(0.005);
        if t_cursor >= duration { break; }
    }
    buf
}

// ========================================================================
// modem
// ========================================================================

fn modem_handshake(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => modem_dtmf_fsk(&mut rng, sr),
        1 => modem_psk(&mut rng, sr),
        2 => modem_chirp_spread(&mut rng, sr),
        _ => modem_v32_training(&mut rng, sr),
    }
}

fn modem_dtmf_fsk(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let crush_bits = rng.gen_range(5..9);
    let crush_rate = rng.gen_range(1..3);
    let mut crusher = Bitcrusher::new(crush_bits, crush_rate);

    // DTMF dial phase
    let dial_dur = rng.gen_range(0.5..1.0);
    let dtmf_lo: [f32; 4] = [697.0, 770.0, 852.0, 941.0];
    let dtmf_hi: [f32; 3] = [1209.0, 1336.0, 1477.0];
    let num_digits = rng.gen_range(4..8);
    let mut t_cursor = 0.0_f32;
    for _ in 0..num_digits {
        let lo = dtmf_lo[rng.gen_range(0..4)];
        let hi = dtmf_hi[rng.gen_range(0..3)];
        let mut lo_osc = Oscillator::new(Waveform::Sine, lo, sr);
        let mut hi_osc = Oscillator::new(Waveform::Sine, hi, sr);
        let len = rng.gen_range(0.04..0.07);
        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            buf[s + j] = (lo_osc.tick() + hi_osc.tick()) * 0.2;
        }
        t_cursor += len + rng.gen_range(0.02..0.05);
        if t_cursor > dial_dur { break; }
    }

    // FSK carrier hopping phase
    let fsk_start = (dial_dur * sr) as usize;
    let hop_rate = rng.gen_range(10.0..20.0);
    let hop_freqs: Vec<f32> = (0..rng.gen_range(6..10)).map(|_| rng.gen_range(600.0..2800.0)).collect();
    let mut phase = 0.0_f32;
    for i in fsk_start..total {
        let t = (i - fsk_start) as f32 / sr;
        let seg = (t * hop_rate) as usize;
        let freq = hop_freqs[seg % hop_freqs.len()];
        phase += freq / sr;
        let wave = (phase * std::f32::consts::TAU).sin() * 0.4
            + (phase * 2.0 * std::f32::consts::TAU).sin() * 0.1;
        let remaining = duration - dial_dur;
        let env = if t < 0.05 { t / 0.05 } else if t > remaining - 0.1 { ((remaining - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(wave * env * 0.6);
    }
    buf
}

fn modem_psk(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier_freq = rng.gen_range(1200.0..2400.0);
    let baud = rng.gen_range(20.0..50.0);
    let mut phase = 0.0_f32;
    let mut phase_offset = 0.0_f32;
    let mut last_bit_idx = 0_usize;
    let bit_hash = rng.r#gen::<u32>();

    for i in 0..total {
        let t = i as f32 / sr;
        let bit_idx = (t * baud) as usize;
        if bit_idx != last_bit_idx {
            last_bit_idx = bit_idx;
            if (bit_idx.wrapping_mul(bit_hash as usize)) % 3 == 0 {
                phase_offset += 0.5; // 180-degree flip
            }
        }
        phase += carrier_freq / sr;
        let wave = ((phase + phase_offset) * std::f32::consts::TAU).sin();
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = wave * env * 0.5;
    }
    buf
}

fn modem_chirp_spread(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let chirps_per_sec = rng.gen_range(5.0..15.0);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, 1500.0, rng.gen_range(0.6..0.9), sr);
    let low: f32 = rng.gen_range(300.0..600.0);
    let high: f32 = rng.gen_range(3000.0..6000.0);
    let mut phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;
        let chirp_t = (t * chirps_per_sec) % 1.0;
        let freq = low * (high / low).powf(chirp_t);
        phase += freq / sr;
        let wave = (phase * std::f32::consts::TAU).sin();
        let center = low + (high - low) * 0.5 + (t / duration) * rng.gen_range(200.0..800.0);
        filter.set_cutoff(center.min(sr * 0.45));
        let filtered = filter.tick(wave);
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.55;
    }
    buf
}

fn modem_v32_training(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let freqs = [600.0, 1200.0, 1800.0, 2400.0, 3000.0];
    let segment_dur = rng.gen_range(0.3..0.7);
    let mut osc = Oscillator::new(Waveform::Sine, freqs[0], sr);
    let mut ring_mod = RingModulator::new(rng.gen_range(80.0..200.0), sr);
    let ring_amt = rng.gen_range(0.15..0.4);

    for i in 0..total {
        let t = i as f32 / sr;
        let seg = (t / segment_dur) as usize;
        let freq = freqs[seg % freqs.len()] + rng.gen_range(-20.0..20.0);
        osc.set_freq(freq);
        let wave = osc.tick();
        let modulated = wave * (1.0 - ring_amt) + ring_mod.tick(wave) * ring_amt;
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = modulated * env * 0.5;
    }
    buf
}

// ========================================================================
// scan
// ========================================================================

fn scanner_sweep(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => scan_resonant_sweep(&mut rng, sr),
        1 => scan_fm_sweep(&mut rng, sr),
        2 => scan_comb_noise(&mut rng, sr),
        _ => scan_dual_saw_ringmod(&mut rng, sr),
    }
}

fn scan_resonant_sweep(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(80.0..300.0);
    let end_freq = rng.gen_range(4000.0..12000.0);
    let q = rng.gen_range(0.7..0.95);
    let mut osc = Oscillator::new(Waveform::Sine, start_freq, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, start_freq, q, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        osc.set_freq(freq);
        filter.set_cutoff(freq.min(sr * 0.45));
        let raw = osc.tick();
        let filtered = filter.tick(raw);
        let env = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.7;
    }
    buf
}

fn scan_fm_sweep(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(100.0..400.0);
    let end_freq = rng.gen_range(3000.0..8000.0);
    let ratio = rng.gen_range(1.5..3.0);
    let max_index = rng.gen_range(4.0..10.0);
    let mut fm = FmPair::new(start_freq, start_freq * ratio, max_index, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        fm.set_carrier_freq(freq);
        fm.set_mod_freq(freq * ratio);
        let idx = max_index * (1.0 - frac).max(0.0);
        fm.set_mod_index(idx);
        let env = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = fm.tick() * env * 0.65;
    }
    buf
}

fn scan_comb_noise(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_cutoff = rng.gen_range(200.0..600.0);
    let end_cutoff = rng.gen_range(5000.0..12000.0);
    let q = rng.gen_range(0.85..0.97);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, start_cutoff, q, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let cutoff = start_cutoff * (end_cutoff / start_cutoff).powf(frac);
        filter.set_cutoff(cutoff.min(sr * 0.45));
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let filtered = filter.tick(noise);
        let env = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.7;
    }
    buf
}

fn scan_dual_saw_ringmod(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start1 = rng.gen_range(100.0..300.0);
    let end1 = rng.gen_range(3000.0..8000.0);
    let start2 = rng.gen_range(200.0..500.0);
    let end2 = rng.gen_range(2000.0..6000.0);
    let mut osc1 = Oscillator::new(Waveform::Saw, start1, sr);
    let mut osc2 = Oscillator::new(Waveform::Saw, start2, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq1 = start1 * (end1 / start1).powf(frac);
        let freq2 = start2 * (end2 / start2).powf(frac * rng.gen_range(0.8_f32..1.2).min(1.0));
        osc1.set_freq(freq1);
        osc2.set_freq(freq2);
        let s1 = osc1.tick();
        let s2 = osc2.tick();
        let ring = s1 * s2;
        let env = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = ring * env * 0.6;
    }
    buf
}

// ========================================================================
// beep
// ========================================================================

fn terminal_beep(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => beep_sine_pip(&mut rng, sr),
        1 => beep_square_chirp(&mut rng, sr),
        2 => beep_fm_sting(&mut rng, sr),
        _ => beep_noise_burst(&mut rng, sr),
    }
}

fn beep_sine_pip(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let freq = rng.gen_range(660.0..1800.0);
    let duration = rng.gen_range(0.08..0.25);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Sine, freq, sr);
    let attack = rng.gen_range(0.001..0.005);
    let sustain_lvl = rng.gen_range(0.6..0.9);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < attack {
            t / attack
        } else if t < duration * 0.5 {
            1.0 - (t - attack) / (duration * 0.5 - attack) * (1.0 - sustain_lvl)
        } else {
            sustain_lvl * (1.0 - (t - duration * 0.5) / (duration * 0.5)).max(0.0)
        };
        buf[i] = osc.tick() * env * 0.7;
    }
    buf
}

fn beep_square_chirp(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let start_freq = rng.gen_range(1200.0..3000.0);
    let end_freq = rng.gen_range(300.0..800.0);
    let duration = rng.gen_range(0.08..0.3);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, start_freq, sr);
    let crush_bits = rng.gen_range(4..8);
    let mut crusher = Bitcrusher::new(crush_bits, rng.gen_range(1..3));

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq + (end_freq - start_freq) * frac;
        osc.set_freq(freq);
        let env = (1.0 - frac).powf(0.6);
        buf[i] = crusher.tick(osc.tick() * env * 0.6);
    }
    buf
}

fn beep_fm_sting(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let carrier = rng.gen_range(800.0..2000.0);
    let ratio = 3.0 + rng.gen_range(-0.2..0.2);
    let index = rng.gen_range(2.0..6.0);
    let duration = rng.gen_range(0.1..0.4);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut fm = FmPair::new(carrier, carrier * ratio, index, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let idx_env = index * (1.0 - frac).max(0.0).powf(0.5);
        fm.set_mod_index(idx_env);
        let env = if t < 0.002 { t / 0.002 } else { (1.0 - frac).max(0.0).powf(0.8) };
        buf[i] = fm.tick() * env * 0.65;
    }
    buf
}

fn beep_noise_burst(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let center = rng.gen_range(1000.0..4000.0);
    let q = rng.gen_range(0.85..0.97);
    let duration = rng.gen_range(0.08..0.25);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, center, q, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = if t < 0.001 { t / 0.001 } else { (1.0 - t / duration).max(0.0).powf(1.5) };
        buf[i] = filter.tick(noise) * env * 0.7;
    }
    buf
}

// ========================================================================
// burst
// ========================================================================

fn data_burst(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => burst_fsk_hopping(&mut rng, sr),
        1 => burst_granular_noise(&mut rng, sr),
        2 => burst_ringmod_pulse(&mut rng, sr),
        _ => burst_fm_clatter(&mut rng, sr),
    }
}

fn burst_fsk_hopping(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.2..1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let bit_rate = rng.gen_range(30.0..80.0);
    let freq_set: Vec<f32> = (0..rng.gen_range(3..7)).map(|_| rng.gen_range(600.0..3500.0)).collect();
    let crush_bits = rng.gen_range(4..8);
    let mut crusher = Bitcrusher::new(crush_bits, rng.gen_range(1..3));
    let mut osc = Oscillator::new(Waveform::Square, freq_set[0], sr);
    let sine_mix = rng.gen_range(0.2..0.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let bit_idx = (t * bit_rate) as usize;
        let freq = freq_set[bit_idx % freq_set.len()];
        osc.set_freq(freq);
        let sq = osc.tick();
        let env = if t < 0.01 { t / 0.01 } else if t > duration - 0.02 { ((duration - t) / 0.02).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(sq * (1.0 - sine_mix) * env * 0.6);
    }
    buf
}

fn burst_granular_noise(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.15..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let grain_rate = rng.gen_range(100.0..600.0);
    let crush_bits = rng.gen_range(3..7);
    let mut crusher = Bitcrusher::new(crush_bits, rng.gen_range(1..4));

    for i in 0..total {
        let t = i as f32 / sr;
        let grain_phase = (t * grain_rate) % 1.0;
        let grain_dur_frac = rng.gen_range(0.1..0.5);
        let sample: f32 = if grain_phase < grain_dur_frac {
            let grain_env = (1.0 - grain_phase / grain_dur_frac).powf(0.5);
            rng.gen_range(-1.0..1.0) * grain_env
        } else {
            0.0
        };
        let env = if t < 0.005 { t / 0.005 } else if t > duration - 0.01 { ((duration - t) / 0.01).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(sample * env * 0.7);
    }
    buf
}

fn burst_ringmod_pulse(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.15..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let pulse_freq = rng.gen_range(200.0..800.0);
    let duty = rng.gen_range(0.1..0.4);
    let mod_freq = rng.gen_range(1000.0..5000.0);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), pulse_freq, sr);
    let mut ring_mod = RingModulator::new(mod_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let raw = osc.tick();
        let modulated = ring_mod.tick(raw);
        let env = if t < 0.003 { t / 0.003 } else if t > duration - 0.02 { ((duration - t) / 0.02).max(0.0) } else { 1.0 };
        buf[i] = modulated * env * 0.6;
    }
    buf
}

fn burst_fm_clatter(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.2..1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier = rng.gen_range(300.0..800.0);
    let index = rng.gen_range(5.0..15.0);
    let step_rate = rng.gen_range(15.0..50.0);
    let mod_freqs: Vec<f32> = (0..rng.gen_range(4..8)).map(|_| rng.gen_range(100.0..2000.0)).collect();
    let mut fm = FmPair::new(carrier, mod_freqs[0], index, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let step = (t * step_rate) as usize;
        let mf = mod_freqs[step % mod_freqs.len()];
        fm.set_mod_freq(mf);
        let env = if t < 0.005 { t / 0.005 } else if t > duration - 0.02 { ((duration - t) / 0.02).max(0.0) } else { 1.0 };
        buf[i] = fm.tick() * env * 0.55;
    }
    buf
}

// ========================================================================
// glitch
// ========================================================================

fn digital_glitch(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => glitch_buffer_stutter(&mut rng, sr),
        1 => glitch_bitcrusher_cascade(&mut rng, sr),
        2 => glitch_feedback_noise(&mut rng, sr),
        _ => glitch_granular_freeze(&mut rng, sr),
    }
}

fn glitch_buffer_stutter(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.0..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let crush_bits = rng.gen_range(3..7);
    let mut crusher = Bitcrusher::new(crush_bits, rng.gen_range(1..4));
    let mut phase = 0.0_f32;
    let mut current_freq = rng.gen_range(200.0..800.0);
    let mut hold_sample = 0.0_f32;
    let mut hold_counter = 0_usize;
    let mut hold_len = 1_usize;

    for i in 0..total {
        let t = i as f32 / sr;
        // Random frequency jumps
        if rng.gen_range(0..100) < 5 {
            current_freq = rng.gen_range(80.0..5000.0);
        }
        // Random sample-hold lengths
        if rng.gen_range(0..100) < 8 {
            hold_len = rng.gen_range(1..150);
        }
        phase += current_freq / sr;
        let wave = (phase * std::f32::consts::TAU).sin() * 0.4
            + (if (phase * 2.0).fract() < 0.5 { 1.0 } else { -1.0 }) * 0.2;
        hold_counter += 1;
        if hold_counter >= hold_len {
            hold_sample = wave;
            hold_counter = 0;
        }
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(hold_sample) * env * 0.6;
    }
    buf
}

fn glitch_bitcrusher_cascade(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.0..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let freq = rng.gen_range(200.0..1000.0);
    let mut osc = Oscillator::new(Waveform::Sine, freq, sr);
    let bits1 = rng.gen_range(3..6);
    let bits2 = rng.gen_range(2..5);
    let mut crusher1 = Bitcrusher::new(bits1, 1);
    let mut crusher2 = Bitcrusher::new(bits2, rng.gen_range(2..5));
    let lfo_speed = rng.gen_range(1.0..8.0);
    let mut lfo = Oscillator::new(Waveform::Triangle, lfo_speed, sr);
    let mut last_rate1 = 1_u32;

    for i in 0..total {
        let t = i as f32 / sr;
        let lfo_val = (lfo.tick() + 1.0) * 0.5; // 0..1
        let rate1 = 1 + (lfo_val * 6.0) as u32;
        if rate1 != last_rate1 {
            crusher1 = Bitcrusher::new(bits1, rate1);
            last_rate1 = rate1;
        }
        let wave = osc.tick();
        let c1 = crusher1.tick(wave);
        let c2 = crusher2.tick(c1);
        let mix = c1 * (1.0 - lfo_val) + c2 * lfo_val;
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = mix * env * 0.6;
    }
    buf
}

fn glitch_feedback_noise(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.0..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let delay_ms = rng.gen_range(1.0..5.0);
    let feedback = rng.gen_range(0.7..0.92);
    let delay_secs = delay_ms / 1000.0;
    let mut delay = FeedbackDelay::new(delay_secs, feedback, rng.gen_range(0.5..0.8), 8000.0, sr);
    let noise_vol = rng.gen_range(0.3..0.6);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0) * noise_vol;
        let input = if rng.gen_range(0..100) < 20 { noise } else { 0.0 };
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = delay.tick(input) * env * 0.6;
    }
    buf
}

fn glitch_granular_freeze(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.0..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    // Generate a short source segment
    let seg_len = rng.gen_range(0.01..0.04);
    let seg_samples = (seg_len * sr) as usize;
    let freq = rng.gen_range(300.0..1500.0);
    let mut osc = Oscillator::new(Waveform::Saw, freq, sr);
    let source: Vec<f32> = (0..seg_samples).map(|_| osc.tick() * 0.7).collect();
    let mut pos = 0_usize;

    for i in 0..total {
        let t = i as f32 / sr;
        // Random silence gaps
        if rng.gen_range(0..100) < 5 {
            let gap = rng.gen_range(50..500).min(total - i);
            for j in 0..gap {
                if i + j < total { buf[i + j] = 0.0; }
            }
        }
        let sample = source[pos % seg_samples];
        pos += 1;
        // Randomly re-trigger from start
        if rng.gen_range(0..100) < 3 {
            pos = 0;
        }
        let env = if t < 0.03 { t / 0.03 } else if t > duration - 0.08 { ((duration - t) / 0.08).max(0.0) } else { 1.0 };
        buf[i] = sample * env * 0.6;
    }
    buf
}

// ========================================================================
// hum
// ========================================================================

fn crt_hum(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => hum_mains_harmonics(&mut rng, sr),
        1 => hum_detuned_drones(&mut rng, sr),
        2 => hum_filtered_saw(&mut rng, sr),
        _ => hum_ringmod_interference(&mut rng, sr),
    }
}

fn hum_mains_harmonics(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mains = if rng.gen_range(0..2) == 0 { 50.0 } else { 60.0 };
    let num_harmonics = rng.gen_range(3..6);
    let mut oscs: Vec<Oscillator> = (0..num_harmonics)
        .map(|h| Oscillator::new(Waveform::Sine, mains * (h + 1) as f32, sr))
        .collect();
    let vols: Vec<f32> = (0..num_harmonics).map(|h| rng.gen_range(0.1..0.3) / (h as f32 + 1.0)).collect();
    let noise_vol = rng.gen_range(0.01..0.04);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < 0.3 { t / 0.3 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        let mut sample = 0.0_f32;
        for (h, osc) in oscs.iter_mut().enumerate() {
            sample += osc.tick() * vols[h];
        }
        sample += rng.gen_range(-1.0..1.0) * noise_vol;
        buf[i] = sample * env * 0.6;
    }
    buf
}

fn hum_detuned_drones(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mains = if rng.gen_range(0..2) == 0 { 50.0 } else { 60.0 };
    let detune1 = rng.gen_range(0.3..1.5);
    let detune2 = rng.gen_range(0.5..2.0);
    let mut osc1 = Oscillator::new(Waveform::Sine, mains, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, mains + detune1, sr);
    let mut osc3 = Oscillator::new(Waveform::Sine, mains - detune2, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < 0.5 { t / 0.5 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        let sample = (osc1.tick() + osc2.tick() + osc3.tick()) / 3.0;
        buf[i] = sample * env * 0.5;
    }
    buf
}

fn hum_filtered_saw(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mains = if rng.gen_range(0..2) == 0 { 50.0 } else { 60.0 };
    let mut osc = Oscillator::new(Waveform::Saw, mains, sr);
    let base_cutoff = rng.gen_range(100.0..300.0);
    let mod_depth = rng.gen_range(50.0..200.0);
    let mod_speed = rng.gen_range(0.1..0.5);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, base_cutoff, rng.gen_range(0.2..0.5), sr);
    let mut lfo = Oscillator::new(Waveform::Sine, mod_speed, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let cutoff = base_cutoff + lfo.tick() * mod_depth;
        filter.set_cutoff(cutoff.max(20.0));
        let raw = osc.tick();
        let filtered = filter.tick(raw);
        let env = if t < 0.4 { t / 0.4 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.55;
    }
    buf
}

fn hum_ringmod_interference(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mains = if rng.gen_range(0..2) == 0 { 50.0 } else { 60.0 };
    let offset = rng.gen_range(1.0..5.0);
    let mut osc1 = Oscillator::new(Waveform::Sine, mains, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, mains + offset, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let s1 = osc1.tick();
        let s2 = osc2.tick();
        let ring = s1 * s2;
        let direct = (s1 + s2) * 0.3;
        let env = if t < 0.5 { t / 0.5 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = (ring * 0.5 + direct) * env * 0.5;
    }
    buf
}

// ========================================================================
// alarm
// ========================================================================

fn alarm_klaxon(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => alarm_two_tone(&mut rng, sr),
        1 => alarm_siren_sweep(&mut rng, sr),
        2 => alarm_fm(&mut rng, sr),
        _ => alarm_noise_gated(&mut rng, sr),
    }
}

fn alarm_two_tone(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let hi = rng.gen_range(700.0..1200.0);
    let lo = rng.gen_range(350.0..650.0);
    let rate = rng.gen_range(2.0..6.0);
    let mut osc = Oscillator::new(Waveform::Square, hi, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let cycle = (t * rate) % 1.0;
        let freq = if cycle < 0.5 { hi } else { lo };
        osc.set_freq(freq);
        let wave = osc.tick();
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = wave * env * 0.5;
    }
    buf
}

fn alarm_siren_sweep(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let low = rng.gen_range(400.0..600.0);
    let high = rng.gen_range(1000.0..2000.0);
    let sweep_rate = rng.gen_range(1.5..5.0);
    let mut osc = Oscillator::new(Waveform::Sine, low, sr);
    let mut lfo = Oscillator::new(Waveform::Triangle, sweep_rate, sr);
    let clip = SoftClip::new(rng.gen_range(1.5..3.0));

    for i in 0..total {
        let t = i as f32 / sr;
        let lfo_val = (lfo.tick() + 1.0) * 0.5; // 0..1
        let freq = low + (high - low) * lfo_val;
        osc.set_freq(freq);
        let wave = osc.tick();
        let clipped = clip.tick(wave * 1.2);
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = clipped * env * 0.55;
    }
    buf
}

fn alarm_fm(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier = rng.gen_range(600.0..1200.0);
    let ratio = rng.gen_range(0.9..1.1); // near-unison for pulsing
    let max_index = rng.gen_range(3.0..8.0);
    let pulse_rate = rng.gen_range(3.0..8.0);
    let mut fm = FmPair::new(carrier, carrier * ratio, 0.0, sr);
    let mut mod_osc = Oscillator::new(Waveform::Square, pulse_rate, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let pulse = (mod_osc.tick() + 1.0) * 0.5; // 0 or 1
        fm.set_mod_index(max_index * pulse);
        let wave = fm.tick();
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = wave * env * 0.55;
    }
    buf
}

fn alarm_noise_gated(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let pulse_freq = rng.gen_range(300.0..800.0);
    let duty = rng.gen_range(0.15..0.4);
    let gate_rate = rng.gen_range(3.0..8.0);
    let bp_center = rng.gen_range(800.0..2000.0);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), pulse_freq, sr);
    let mut gate = Oscillator::new(Waveform::Square, gate_rate, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, bp_center, rng.gen_range(0.4..0.7), sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let g = if gate.tick() > 0.0 { 1.0 } else { 0.0 };
        let raw = osc.tick() * g;
        let filtered = filter.tick(raw);
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.6;
    }
    buf
}

// ========================================================================
// power
// ========================================================================

fn power_up(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => power_filtered_sweep(&mut rng, sr),
        1 => power_fm_rising(&mut rng, sr),
        2 => power_noise_to_tone(&mut rng, sr),
        _ => power_additive_build(&mut rng, sr),
    }
}

fn power_filtered_sweep(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(30.0..80.0);
    let end_freq = rng.gen_range(1500.0..3000.0);
    let wf = if rng.gen_range(0..2) == 0 { Waveform::Saw } else { Waveform::Square };
    let mut osc = Oscillator::new(wf, start_freq, sr);
    let q = rng.gen_range(0.5..0.85);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, start_freq * 2.0, q, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / (duration * 0.85)).min(1.0);
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        osc.set_freq(freq);
        filter.set_cutoff((freq * 2.0).min(sr * 0.45));
        let raw = osc.tick();
        let filtered = filter.tick(raw);
        let env = if t < duration * 0.85 {
            frac.powf(rng.gen_range(0.3..0.6))
        } else {
            ((duration - t) / (duration * 0.15)).max(0.0)
        };
        buf[i] = filtered * env * 0.6;
    }
    buf
}

fn power_fm_rising(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(40.0..100.0);
    let end_freq = rng.gen_range(1000.0..2500.0);
    let ratio = rng.gen_range(1.5..3.0);
    let max_index = rng.gen_range(3.0..8.0);
    let mut fm = FmPair::new(start_freq, start_freq * ratio, 0.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / (duration * 0.85)).min(1.0);
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        fm.set_carrier_freq(freq);
        fm.set_mod_freq(freq * ratio);
        fm.set_mod_index(max_index * frac);
        let env = if t < duration * 0.85 {
            frac.powf(0.5)
        } else {
            ((duration - t) / (duration * 0.15)).max(0.0)
        };
        buf[i] = fm.tick() * env * 0.6;
    }
    buf
}

fn power_noise_to_tone(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let start_freq = rng.gen_range(50.0..120.0);
    let end_freq = rng.gen_range(800.0..2000.0);
    let mut osc = Oscillator::new(Waveform::Sine, start_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / (duration * 0.8)).min(1.0);
        let freq = start_freq * (end_freq / start_freq).powf(frac);
        osc.set_freq(freq);
        let tone = osc.tick();
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let mix = frac; // 0=noise, 1=tone
        let sample = noise * (1.0 - mix) + tone * mix;
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = sample * env * 0.6;
    }
    buf
}

fn power_additive_build(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let fundamental = rng.gen_range(60.0..150.0);
    let num_harmonics = rng.gen_range(6..12);
    let mut oscs: Vec<Oscillator> = (0..num_harmonics)
        .map(|h| Oscillator::new(Waveform::Sine, fundamental * (h + 1) as f32, sr))
        .collect();

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / (duration * 0.8)).min(1.0);
        let mut sample = 0.0_f32;
        for (h, osc) in oscs.iter_mut().enumerate() {
            let harmonic_onset = h as f32 / num_harmonics as f32;
            let vol = ((frac - harmonic_onset) / 0.15).clamp(0.0, 1.0) / (h as f32 + 1.0);
            sample += osc.tick() * vol;
        }
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = sample * env * 0.5;
    }
    buf
}

// ========================================================================
// transmit
// ========================================================================

fn transmission(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => transmit_fm_keying(&mut rng, sr),
        1 => transmit_psk_burst(&mut rng, sr),
        2 => transmit_ringmod_data(&mut rng, sr),
        _ => transmit_chirp_bursts(&mut rng, sr),
    }
}

fn transmit_fm_keying(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier_freq = rng.gen_range(1200.0..2000.0);
    let fm_depth = rng.gen_range(200.0..600.0);
    let baud = rng.gen_range(15.0..35.0);
    let crush_bits = rng.gen_range(7..11);
    let mut crusher = Bitcrusher::new(crush_bits, rng.gen_range(1..3));
    let mut carrier = Oscillator::new(Waveform::Sine, carrier_freq, sr);
    let mut mod_osc = Oscillator::new(Waveform::Square, rng.gen_range(50.0..120.0), sr);
    let key_hash = rng.r#gen::<u32>();

    for i in 0..total {
        let t = i as f32 / sr;
        let mod_val = mod_osc.tick();
        carrier.set_freq(carrier_freq + mod_val * fm_depth);
        let wave = carrier.tick();
        let bit_t = (t * baud) as u32;
        let key = if (bit_t.wrapping_mul(key_hash)) % 5 < 3 { 1.0 } else { 0.0 };
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(wave * key * env * 0.55);
    }
    buf
}

fn transmit_psk_burst(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let freq = rng.gen_range(1000.0..2200.0);
    let baud = rng.gen_range(20.0..60.0);
    let mut phase = 0.0_f32;
    let mut phase_offset = 0.0_f32;
    let mut last_bit = 0_usize;
    let bit_pattern = rng.r#gen::<u64>();

    for i in 0..total {
        let t = i as f32 / sr;
        let bit_idx = (t * baud) as usize;
        if bit_idx != last_bit {
            last_bit = bit_idx;
            if (bit_pattern >> (bit_idx % 64)) & 1 == 1 {
                phase_offset += 0.5;
            }
        }
        phase += freq / sr;
        let wave = ((phase + phase_offset) * std::f32::consts::TAU).sin();
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = wave * env * 0.5;
    }
    buf
}

fn transmit_ringmod_data(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let freq_table: Vec<f32> = (0..rng.gen_range(4..8)).map(|_| rng.gen_range(400.0..2000.0)).collect();
    let step_rate = rng.gen_range(10.0..30.0);
    let mut osc1 = Oscillator::new(Waveform::Sine, freq_table[0], sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, freq_table[0] * 1.5, sr);
    let crush_bits = rng.gen_range(5..9);
    let mut crusher = Bitcrusher::new(crush_bits, rng.gen_range(1..3));

    for i in 0..total {
        let t = i as f32 / sr;
        let step = (t * step_rate) as usize;
        let f1 = freq_table[step % freq_table.len()];
        let f2 = freq_table[(step + 1) % freq_table.len()];
        osc1.set_freq(f1);
        osc2.set_freq(f2);
        let ring = osc1.tick() * osc2.tick();
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(ring * env * 0.6);
    }
    buf
}

fn transmit_chirp_bursts(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let num_chirps = rng.gen_range(8..20);
    let mut t_cursor = 0.0_f32;

    for _ in 0..num_chirps {
        let start_f = rng.gen_range(500.0..1500.0);
        let end_f = start_f * rng.gen_range(1.5..3.0);
        let len = rng.gen_range(0.03..0.12);
        let gap = rng.gen_range(0.02..0.15);
        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        let mut phase = 0.0_f32;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let freq = start_f + (end_f - start_f) * (t / len);
            phase += freq / sr;
            let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / len).max(0.0).powf(0.7) };
            buf[s + j] += (phase * std::f32::consts::TAU).sin() * env * 0.55;
        }
        t_cursor += len + gap;
        if t_cursor >= duration { break; }
    }
    buf
}

// ========================================================================
// decrypt
// ========================================================================

fn decrypt_sequence(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => decrypt_accelerating_pips(&mut rng, sr),
        1 => decrypt_reverse_entropy(&mut rng, sr),
        2 => decrypt_fm_cascade(&mut rng, sr),
        _ => decrypt_bitcrush_stream(&mut rng, sr),
    }
}

fn decrypt_accelerating_pips(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let pip_freq_lo = rng.gen_range(400.0..800.0);
    let pip_freq_hi = rng.gen_range(2000.0..4000.0);
    let crush_bits = rng.gen_range(7..11);
    let mut crusher = Bitcrusher::new(crush_bits, 1);

    // Accelerating pips
    let mut t_cursor = 0.0_f32;
    let mut interval = rng.gen_range(0.15..0.25);
    let min_interval = rng.gen_range(0.01..0.03);
    let accel = rng.gen_range(0.85..0.95);
    while t_cursor < duration - 0.5 {
        let freq = rng.gen_range(pip_freq_lo..pip_freq_hi);
        let pip_dur = (interval * 0.6_f32).min(0.05);
        let s = (t_cursor * sr) as usize;
        let n = (pip_dur * sr) as usize;
        let mut osc = Oscillator::new(Waveform::Sine, freq, sr);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.002 { t / 0.002 } else { (1.0 - t / pip_dur).max(0.0).powf(0.8) };
            buf[s + j] += crusher.tick(osc.tick() * env * 0.55);
        }
        t_cursor += interval;
        interval = (interval * accel).max(min_interval);
    }

    // Success chord at the end
    let chord_root = rng.gen_range(400.0..600.0);
    let chord_freqs = [chord_root, chord_root * 1.26, chord_root * 1.5];
    let chord_start = ((duration - rng.gen_range(0.3..0.5)) * sr) as usize;
    let mut oscs: Vec<Oscillator> = chord_freqs.iter().map(|&f| Oscillator::new(Waveform::Sine, f, sr)).collect();
    for i in chord_start..total {
        let t = (i - chord_start) as f32 / sr;
        let env = (1.0 - t / 0.4).max(0.0).powf(0.7);
        let chord: f32 = oscs.iter_mut().map(|o| o.tick()).sum::<f32>() / 3.0;
        buf[i] += chord * env * 0.5;
    }
    buf
}

fn decrypt_reverse_entropy(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let target_freq = rng.gen_range(600.0..1200.0);
    let start_q = rng.gen_range(0.1..0.3);
    let end_q = rng.gen_range(0.9..0.99);
    let start_bw = rng.gen_range(2000.0..5000.0);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, target_freq, start_q, sr);
    let mut osc = Oscillator::new(Waveform::Sine, target_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / duration).min(1.0);
        let q = start_q + (end_q - start_q) * frac * frac;
        let bw = start_bw * (1.0 - frac * 0.9);
        filter.set_cutoff((target_freq + bw * (0.5 - frac)).max(20.0).min(sr * 0.45));
        filter.set_resonance(q);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let tone = osc.tick();
        let mix = frac * frac; // tone emerges quadratically
        let raw = noise * (1.0 - mix) + tone * mix;
        let filtered = filter.tick(raw);
        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.6;
    }
    buf
}

fn decrypt_fm_cascade(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let num_bells = rng.gen_range(10..25);
    let mut t_cursor = 0.0_f32;
    let mut interval = rng.gen_range(0.2..0.4);
    let accel = rng.gen_range(0.88..0.95);

    for i in 0..num_bells {
        let frac = i as f32 / num_bells as f32;
        let carrier = rng.gen_range(400.0..800.0) * (1.0 + frac * 2.0);
        let ratio = rng.gen_range(1.5..4.0);
        let index = rng.gen_range(2.0..6.0);
        let bell_dur = rng.gen_range(0.05..0.15);
        let s = (t_cursor * sr) as usize;
        let n = (bell_dur * sr) as usize;
        let mut fm = FmPair::new(carrier, carrier * ratio, index, sr);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let idx_env = index * (1.0 - t / bell_dur).max(0.0);
            fm.set_mod_index(idx_env);
            let env = if t < 0.002 { t / 0.002 } else { (1.0 - t / bell_dur).max(0.0).powf(0.6) };
            buf[s + j] += fm.tick() * env * 0.5;
        }
        t_cursor += interval;
        interval = (interval * accel).max(0.02);
        if t_cursor >= duration { break; }
    }

    // Consonant final chord: major triad
    let root = rng.gen_range(500.0..800.0);
    let ch_start = ((duration - 0.4) * sr) as usize;
    let mut o1 = Oscillator::new(Waveform::Sine, root, sr);
    let mut o2 = Oscillator::new(Waveform::Sine, root * 1.25, sr);
    let mut o3 = Oscillator::new(Waveform::Sine, root * 1.5, sr);
    for i in ch_start..total {
        let t = (i - ch_start) as f32 / sr;
        let env = (1.0 - t / 0.4).max(0.0).powf(0.6);
        buf[i] += (o1.tick() + o2.tick() + o3.tick()) / 3.0 * env * 0.45;
    }
    buf
}

fn decrypt_bitcrush_stream(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier_freq = rng.gen_range(600.0..1500.0);
    let mut osc = Oscillator::new(Waveform::Sine, carrier_freq, sr);
    let start_bits = rng.gen_range(2..4);
    let end_bits = rng.gen_range(10..14);
    let clarity_point = rng.gen_range(0.75..0.9);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = (t / duration).min(1.0);
        let bits = if frac < clarity_point {
            let b = start_bits as f32 + (end_bits - start_bits) as f32 * (frac / clarity_point);
            b as u32
        } else {
            end_bits
        };
        let levels = (1_u32 << bits) as f32;
        let wave = osc.tick();
        let crushed = (wave * levels).round() / levels;
        let env = if t < 0.05 { t / 0.05 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = crushed * env * 0.6;
    }
    buf
}

// ========================================================================
// sonar
// ========================================================================

fn sonar_ping(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => sonar_classic_ping(&mut rng, sr),
        1 => sonar_fm_bell(&mut rng, sr),
        2 => sonar_filtered_click(&mut rng, sr),
        _ => sonar_dual_tone(&mut rng, sr),
    }
}

fn sonar_classic_ping(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let ping_freq = rng.gen_range(800.0..1800.0);
    let ping_dur = rng.gen_range(0.05..0.12);
    let decay_rate = rng.gen_range(2.0..5.0);
    let mut osc = Oscillator::new(Waveform::Sine, ping_freq, sr);

    // Render the ping with exponential decay
    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < ping_dur {
            if t < 0.003 { t / 0.003 } else { 1.0 }
        } else {
            (-(t - ping_dur) * decay_rate).exp()
        };
        buf[i] = osc.tick() * env * 0.6;
    }

    // Apply reverb + echo
    let echo_time = rng.gen_range(0.2..0.5);
    let mut delay = FeedbackDelay::new(echo_time, rng.gen_range(0.3..0.5), rng.gen_range(0.25..0.45), 5000.0, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.5..0.8), rng.gen_range(0.3..0.5), rng.gen_range(0.3..0.5), sr);
    for i in 0..total {
        let delayed = delay.tick(buf[i]);
        buf[i] = reverb.tick(delayed);
    }
    buf
}

fn sonar_fm_bell(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let carrier = rng.gen_range(600.0..1400.0);
    let ratio = 2.76 + rng.gen_range(-0.1..0.1);
    let index = rng.gen_range(3.0..7.0);
    let mut fm = FmPair::new(carrier, carrier * ratio, index, sr);
    let decay = rng.gen_range(1.5..4.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let idx_env = index * (-t * 2.0).exp();
        fm.set_mod_index(idx_env);
        let env = if t < 0.003 { t / 0.003 } else { (-t * decay).exp() };
        buf[i] = fm.tick() * env * 0.6;
    }

    let mut reverb = SchroederReverb::new(rng.gen_range(0.6..0.9), rng.gen_range(0.3..0.5), rng.gen_range(0.4..0.65), sr);
    for i in 0..total {
        buf[i] = reverb.tick(buf[i]);
    }
    buf
}

fn sonar_filtered_click(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let center = rng.gen_range(800.0..2000.0);
    let q = rng.gen_range(0.8..0.95);
    let mut filter = StateVariableFilter::new(FilterMode::Bandpass, center, q, sr);

    // Impulse at sample 0
    let impulse_len = rng.gen_range(3..10);
    for j in 0..impulse_len {
        if j < total {
            buf[j] = if j == 0 { 1.0 } else { 0.0 };
        }
    }
    // Filter the impulse
    for i in 0..total {
        buf[i] = filter.tick(buf[i]) * 0.7;
    }

    // Apply reverb
    let mut reverb = SchroederReverb::new(rng.gen_range(0.6..0.9), rng.gen_range(0.3..0.5), rng.gen_range(0.4..0.65), sr);
    for i in 0..total {
        buf[i] = reverb.tick(buf[i]);
    }
    buf
}

fn sonar_dual_tone(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let freq1 = rng.gen_range(800.0..1500.0);
    let freq2 = freq1 * (2.0_f32).powf(1.0 / 12.0); // minor 2nd above
    let mut osc1 = Oscillator::new(Waveform::Sine, freq1, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, freq2, sr);
    let decay = rng.gen_range(1.5..4.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < 0.003 { t / 0.003 } else { (-t * decay).exp() };
        buf[i] = (osc1.tick() + osc2.tick()) * 0.5 * env * 0.6;
    }

    let delay_time = rng.gen_range(0.15..0.4);
    let fb = rng.gen_range(0.3..0.55);
    let mut delay = FeedbackDelay::new(delay_time, fb, rng.gen_range(0.3..0.5), 5000.0, sr);
    for i in 0..total {
        buf[i] = delay.tick(buf[i]);
    }
    buf
}
