use crate::synth::*;
use super::SoundDef;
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

fn boot_sequence(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(200.0, sr);

    let base_freqs: [f32; 6] = [800.0, 1000.0, 1200.0, 1500.0, 2000.0, 2400.0];
    let num_tones = rng.gen_range(6..12);
    let mut t_cursor = 0.0_f32;

    for _ in 0..num_tones {
        let freq = base_freqs[rng.gen_range(0..base_freqs.len())] * rng.gen_range(0.8..1.2);
        let len = rng.gen_range(0.06..0.3);
        let gap = rng.gen_range(0.02..0.2);

        let s = (t_cursor * sr) as usize;
        let n = (len * sr) as usize;
        for i in 0..n {
            if s + i >= total { break; }
            let t = i as f32 / sr;
            osc.set_freq(freq);
            let phase = osc.tick();
            let sq_mix = rng.gen_range(0.05..0.25);
            let wave = sine(phase) * (1.0 - sq_mix) + square(phase) * sq_mix;
            let env = env_percussive(t, len);
            buf[s + i] += wave * env * 0.7;
        }
        t_cursor += len + gap;
        if t_cursor >= duration { break; }
    }

    let crush_bits = rng.gen_range(8..12);
    for i in 0..total {
        let t = i as f32 / sr;
        let noise_env = env_swell(t, duration) * 0.03;
        buf[i] += rng.gen_range(-1.0..1.0) * noise_env;
        buf[i] = bitcrush(buf[i], crush_bits);
    }

    buf
}

fn modem_handshake(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(3.5..4.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let dial_dur = rng.gen_range(0.6..1.0);
    let mut osc = Oscillator::new(350.0 + rng.gen_range(-10.0..10.0), sr);
    let mut osc2 = Oscillator::new(440.0 + rng.gen_range(-10.0..10.0), sr);
    for i in 0..(dial_dur * sr) as usize {
        let t = i as f32 / sr;
        let env = env_adsr(t, dial_dur, 0.01, 0.05, 0.8, 0.15);
        buf[i] = (sine(osc.tick()) + sine(osc2.tick())) * 0.3 * env;
    }

    let carrier_start = (dial_dur * sr) as usize;
    let carrier_end = dial_dur + rng.gen_range(0.8..1.4);
    let mut phase = 0.0_f32;
    let hop_rate = rng.gen_range(8.0..16.0);
    let hop_freqs: Vec<f32> = (0..8).map(|_| rng.gen_range(600.0..2600.0)).collect();
    for i in carrier_start..(carrier_end * sr) as usize {
        if i >= total { break; }
        let t = (i - carrier_start) as f32 / sr;
        let segment = (t * hop_rate) as usize;
        let freq = hop_freqs[segment % hop_freqs.len()];
        phase += freq / sr;
        let wave = sine(phase) * 0.5 + square(phase) * 0.1;
        let env = env_swell(t, carrier_end - dial_dur);
        buf[i] = wave * env * 0.6;
    }

    let scramble_start = (carrier_end * sr) as usize;
    let scramble_end = carrier_end + rng.gen_range(1.0..1.8);
    let base_carrier = rng.gen_range(1500.0..2200.0);
    let mut carrier_osc = Oscillator::new(base_carrier, sr);
    let crush_bits = rng.gen_range(5..8);
    for i in scramble_start..(scramble_end * sr) as usize {
        if i >= total { break; }
        let t = (i - scramble_start) as f32 / sr;
        let mod_freq = rng.gen_range(100.0..200.0) + rng.gen_range(50.0..150.0) * sine(t * rng.gen_range(2.0..5.0));
        carrier_osc.set_freq(base_carrier + mod_freq);
        let wave = sine(carrier_osc.tick());
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = env_swell(t, scramble_end - carrier_end);
        buf[i] = (wave * 0.4 + noise * 0.15) * env;
        buf[i] = bitcrush(buf[i], crush_bits);
    }

    let end_start = (scramble_end * sr) as usize;
    let end_freq = rng.gen_range(800.0..1200.0);
    let mut osc_end = Oscillator::new(end_freq, sr);
    for i in end_start..total {
        let t = (i - end_start) as f32 / sr;
        let env = env_percussive(t, duration - scramble_end);
        buf[i] = sine(osc_end.tick()) * env * 0.5;
    }

    buf
}

fn scanner_sweep(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let start_freq = rng.gen_range(100.0..400.0);
    let end_freq = rng.gen_range(4000.0..12000.0);
    let sweep = Sweep { start_freq, end_freq, duration, logarithmic: true };

    let mut phase = 0.0_f32;
    let mut filter = ResonantFilter::new();
    let res = rng.gen_range(0.2..0.6);
    let saw_mix = rng.gen_range(0.1..0.4);

    for i in 0..total {
        let t = i as f32 / sr;
        let freq = sweep.freq_at(t);
        phase += freq / sr;

        let raw = sine(phase) * (1.0 - saw_mix) + saw(phase) * saw_mix;
        let filtered = filter.process(raw, freq * rng.gen_range(1.2..2.0), res, sr);
        let env = env_swell(t, duration);

        buf[i] = filtered * env * 0.7;
    }

    let rev_start = rng.gen_range(3000.0..8000.0);
    let rev_end = rng.gen_range(200.0..500.0);
    let sweep2 = Sweep { start_freq: rev_start, end_freq: rev_end, duration, logarithmic: true };
    let mut phase2 = 0.0_f32;
    let rev_vol = rng.gen_range(0.1..0.3);
    for i in 0..total {
        let t = i as f32 / sr;
        let freq = sweep2.freq_at(t);
        phase2 += freq / sr;
        let env = env_swell(t, duration);
        buf[i] += sine(phase2) * env * rev_vol;
    }

    buf
}

fn terminal_beep(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let freq = rng.gen_range(660.0..1200.0);
    let duration = rng.gen_range(0.08..0.2);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(freq, sr);
    let sq_mix = rng.gen_range(0.2..0.6);
    let crush_bits = rng.gen_range(6..10);

    for i in 0..total {
        let t = i as f32 / sr;
        let phase = osc.tick();
        let wave = square(phase) * sq_mix + sine(phase) * (1.0 - sq_mix);
        let env = env_adsr(t, duration, 0.002, 0.02, rng.gen_range(0.4..0.8), 0.05);
        buf[i] = wave * env * 0.6;
        buf[i] = bitcrush(buf[i], crush_bits);
    }

    buf
}

fn data_burst(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(0.6..1.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut phase = 0.0_f32;

    let bit_rate = rng.gen_range(40.0..100.0);
    let freq_set: Vec<f32> = (0..rng.gen_range(3..6))
        .map(|_| rng.gen_range(800.0..3000.0))
        .collect();
    let crush_bits = rng.gen_range(5..9);

    for i in 0..total {
        let t = i as f32 / sr;
        let bit_idx = (t * bit_rate) as usize;
        let freq = freq_set[bit_idx % freq_set.len()];

        phase += freq / sr;
        let wave = square(phase) * 0.3 + sine(phase) * 0.3;
        let noise = rng.gen_range(-1.0..1.0) * 0.1;
        let env = env_swell(t, duration);

        buf[i] = (wave + noise) * env * 0.7;
        buf[i] = bitcrush(buf[i], crush_bits);
    }

    buf
}

fn digital_glitch(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.0..2.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut phase = 0.0_f32;
    let mut held_sample = 0.0_f32;
    let mut hold_counter = 0u32;

    let base_freq = rng.gen_range(200.0..800.0);
    let glitch_prob = rng.gen_range(10..25);
    let crush_bits = rng.gen_range(3..7);
    let lfo_speed = rng.gen_range(3.0..12.0);

    for i in 0..total {
        let t = i as f32 / sr;

        let glitch = if rng.gen_range(0..100) < glitch_prob {
            rng.gen_range(80.0..5000.0)
        } else {
            base_freq + rng.gen_range(100.0..300.0) * sine(t * lfo_speed)
        };

        phase += glitch / sr;
        let wave = saw(phase) * 0.3 + square(phase) * 0.2 + sine(phase) * 0.2;

        hold_counter += 1;
        let hold_len = if rng.gen_range(0..100) < 10 {
            rng.gen_range(1..100)
        } else {
            1
        };
        if hold_counter >= hold_len {
            held_sample = wave;
            hold_counter = 0;
        }

        let env = env_swell(t, duration);
        buf[i] = bitcrush(held_sample, crush_bits) * env * 0.6;

        if rng.gen_range(0..200) < 3 {
            let gap = rng.gen_range(50..1000).min(total - i);
            for j in 0..gap {
                if i + j < total { buf[i + j] = 0.0; }
            }
        }
    }

    buf
}

fn crt_hum(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let scan_freq = rng.gen_range(7000.0..9000.0);
    let mains_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut scan_osc = Oscillator::new(scan_freq, sr);
    let mut mains_osc = Oscillator::new(mains_freq, sr);
    let mut mains_h2 = Oscillator::new(mains_freq * 2.0, sr);
    let mut mains_h3 = Oscillator::new(mains_freq * 3.0, sr);
    let scan_vol = rng.gen_range(0.04..0.12);
    let mains_vol = rng.gen_range(0.15..0.35);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = env_adsr(t, duration, 0.3, 0.2, 0.7, 0.5);

        let scan = sine(scan_osc.tick()) * scan_vol;
        let mains = sine(mains_osc.tick()) * mains_vol
            + sine(mains_h2.tick()) * mains_vol * 0.5
            + sine(mains_h3.tick()) * mains_vol * 0.25;
        let noise: f32 = rng.gen_range(-1.0..1.0) * rng.gen_range(0.01..0.04);

        buf[i] = (scan + mains + noise) * env * 0.5;
    }

    buf
}

fn alarm_klaxon(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut phase = 0.0_f32;

    let hi_freq = rng.gen_range(700.0..1000.0);
    let lo_freq = rng.gen_range(400.0..650.0);
    let rate = rng.gen_range(2.5..5.0);
    let sq_mix = rng.gen_range(0.2..0.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let cycle = (t * rate) % 1.0;
        let freq = if cycle < 0.5 { hi_freq } else { lo_freq };

        phase += freq / sr;
        let wave = square(phase) * sq_mix + sine(phase) * sq_mix;
        let env = env_adsr(t, duration, 0.05, 0.1, 0.8, 0.2);
        let pulse = (sine(t * rate) * 0.3 + 0.7).max(0.0);

        buf[i] = wave * env * pulse * 0.6;
    }

    buf
}

fn power_up(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.5..3.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let start_freq = rng.gen_range(30.0..80.0);
    let end_freq = rng.gen_range(1500.0..3000.0);
    let sweep = Sweep {
        start_freq,
        end_freq,
        duration: duration * rng.gen_range(0.7..0.9),
        logarithmic: true,
    };

    let mut phase = 0.0_f32;
    let mut filter = ResonantFilter::new();
    let res = rng.gen_range(0.4..0.8);

    for i in 0..total {
        let t = i as f32 / sr;
        let freq = sweep.freq_at(t);
        phase += freq / sr;

        let raw = saw(phase) * 0.4 + square(phase) * 0.2;
        let filtered = filter.process(raw, freq * 2.0, res, sr);
        let noise: f32 = rng.gen_range(-1.0..1.0) * 0.05;

        let rise_time = duration * 0.8;
        let env = if t < rise_time {
            (t / rise_time).powf(rng.gen_range(0.3..0.7))
        } else {
            let fade = (t - rise_time) / (duration - rise_time);
            1.0 - fade
        };

        buf[i] = (filtered + noise) * env.max(0.0) * 0.6;
    }

    buf
}

fn transmission(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let carrier_freq = rng.gen_range(1200.0..2000.0);
    let mod_freq = rng.gen_range(50.0..120.0);
    let mut carrier = Oscillator::new(carrier_freq, sr);
    let mut mod_osc = Oscillator::new(mod_freq, sr);
    let fm_depth = rng.gen_range(200.0..600.0);
    let baud = rng.gen_range(15.0..30.0);
    let crush_bits = rng.gen_range(7..11);
    let key_hash = rng.r#gen::<u32>();

    for i in 0..total {
        let t = i as f32 / sr;

        let mod_val = square(mod_osc.tick());
        let depth = fm_depth * (1.0 + sine(t * rng.gen_range(1.0..4.0))) * 0.5;
        carrier.set_freq(carrier_freq + mod_val * depth);

        let wave = sine(carrier.tick());

        let bit_t = (t * baud) as u32;
        let key = if (bit_t.wrapping_mul(key_hash)) % 5 < 3 { 1.0 } else { 0.3 };

        let env = env_swell(t, duration);
        buf[i] = wave * key * env * 0.5;
        buf[i] = bitcrush(buf[i], crush_bits);
    }

    buf
}

fn decrypt_sequence(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.5..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    let mut pip_active = false;
    let mut pip_freq = 1000.0_f32;
    let pip_range = (rng.gen_range(400.0..800.0), rng.gen_range(2000.0..4000.0));
    let crush_bits = rng.gen_range(7..11);

    for i in 0..total {
        let t = i as f32 / sr;

        let pip_interval = lerp(rng.gen_range(0.1..0.2), rng.gen_range(0.01..0.03), t / duration);
        pip_timer += 1.0 / sr;

        if pip_timer >= pip_interval {
            pip_timer = 0.0;
            pip_active = true;
            pip_freq = rng.gen_range(pip_range.0..pip_range.1);
        }

        let pip_dur = rng.gen_range(0.01..0.03);
        if pip_timer > pip_dur {
            pip_active = false;
        }

        if pip_active {
            phase += pip_freq / sr;
            let wave = sine(phase) * 0.5 + square(phase) * 0.15;
            let pip_env = env_percussive(pip_timer, pip_dur);
            buf[i] = wave * pip_env * 0.7;
        }

        let noise: f32 = rng.gen_range(-1.0..1.0);
        let noise_env = env_swell(t, duration) * 0.04;
        buf[i] += noise * noise_env;
        buf[i] = bitcrush(buf[i], crush_bits);
    }

    // Randomized success chord
    let chord_root = rng.gen_range(400.0..600.0);
    let chord_freqs = [chord_root, chord_root * 1.26, chord_root * 1.5];
    let chord_start = ((duration - rng.gen_range(0.3..0.5)) * sr) as usize;
    let mut oscs: Vec<Oscillator> = chord_freqs.iter().map(|&f| Oscillator::new(f, sr)).collect();
    for i in chord_start..total {
        let t = (i - chord_start) as f32 / sr;
        let env = env_percussive(t, 0.4);
        let chord: f32 = oscs.iter_mut().map(|o| sine(o.tick())).sum::<f32>() / 3.0;
        buf[i] += chord * env * 0.5;
    }

    buf
}

fn sonar_ping(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let ping_freq = rng.gen_range(800.0..1800.0);
    let ping_dur = rng.gen_range(0.05..0.12);
    let echo_delay = rng.gen_range(0.3..0.7);
    let decay_rate = rng.gen_range(2.0..5.0);
    let echo_decay = rng.gen_range(3.0..7.0);
    let reverb_freq = ping_freq * rng.gen_range(0.95..1.0);

    let mut osc = Oscillator::new(ping_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        let ping_env = if t < ping_dur { env_percussive(t, ping_dur) } else { 0.0 };
        let ping = sine(osc.tick()) * ping_env;

        let reverb = if t > 0.05 {
            let rt = t - 0.05;
            let decay = (-rt * decay_rate).exp();
            sine(reverb_freq * rt + rng.gen_range(0.0..0.5)) * decay * 0.3
        } else {
            0.0
        };

        let echo = if t > echo_delay {
            let et = t - echo_delay;
            let decay = (-et * echo_decay).exp();
            sine(ping_freq * et) * decay * 0.15
        } else {
            0.0
        };

        buf[i] = (ping + reverb + echo) * 0.7;
    }

    buf
}
