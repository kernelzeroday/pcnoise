use crate::synth::*;
use super::SoundDef;
use rand::Rng;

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

fn boot_sequence(sr: f32) -> Vec<f32> {
    let duration = 2.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(200.0, sr);

    let tones: &[(f32, f32, f32)] = &[
        (0.0, 0.15, 800.0),
        (0.2, 0.15, 1000.0),
        (0.4, 0.15, 1200.0),
        (0.65, 0.1, 600.0),
        (0.8, 0.1, 900.0),
        (0.95, 0.3, 1500.0),
        (1.4, 0.08, 2000.0),
        (1.55, 0.08, 2200.0),
        (1.7, 0.08, 2400.0),
        (1.85, 0.08, 2600.0),
        (2.0, 0.4, 1000.0),
    ];

    for &(start, len, freq) in tones {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for i in 0..n {
            if s + i >= total { break; }
            let t = i as f32 / sr;
            osc.set_freq(freq);
            let phase = osc.tick();
            let wave = sine(phase) * 0.6 + square(phase) * 0.15;
            let env = env_percussive(t, len);
            buf[s + i] += wave * env * 0.7;
        }
    }

    let mut rng = rand::thread_rng();
    for i in 0..total {
        let t = i as f32 / sr;
        let noise_env = env_swell(t, duration) * 0.03;
        buf[i] += (rng.gen_range(-1.0..1.0) as f32) * noise_env;
        buf[i] = bitcrush(buf[i], 10);
    }

    buf
}

fn modem_handshake(sr: f32) -> Vec<f32> {
    let duration = 4.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    let mut osc = Oscillator::new(350.0, sr);
    let mut osc2 = Oscillator::new(440.0, sr);
    for i in 0..(0.8 * sr) as usize {
        let t = i as f32 / sr;
        let env = env_adsr(t, 0.8, 0.01, 0.05, 0.8, 0.15);
        buf[i] = (sine(osc.tick()) + sine(osc2.tick())) * 0.3 * env;
    }

    let carrier_start = (0.8 * sr) as usize;
    let mut phase = 0.0_f32;
    for i in carrier_start..(2.0 * sr) as usize {
        if i >= total { break; }
        let t = (i - carrier_start) as f32 / sr;
        let segment = (t * 12.0) as u32;
        let freq = match segment % 6 {
            0 => 1200.0,
            1 => 2400.0,
            2 => 1800.0,
            3 => 980.0,
            4 => 1650.0,
            _ => 2100.0,
        };
        phase += freq / sr;
        let wave = sine(phase) * 0.5 + square(phase) * 0.1;
        let env = env_swell(t, 1.2);
        buf[i] = wave * env * 0.6;
    }

    let scramble_start = (2.0 * sr) as usize;
    let mut carrier = Oscillator::new(1800.0, sr);
    for i in scramble_start..(3.5 * sr) as usize {
        if i >= total { break; }
        let t = (i - scramble_start) as f32 / sr;
        let mod_freq = 150.0 + 100.0 * sine(t * 3.0);
        carrier.set_freq(1800.0 + mod_freq);
        let wave = sine(carrier.tick());
        let noise = rng.gen_range(-1.0..1.0) as f32;
        let env = env_swell(t, 1.5);
        buf[i] = (wave * 0.4 + noise * 0.15) * env;
        buf[i] = bitcrush(buf[i], 6);
    }

    let end_start = (3.5 * sr) as usize;
    let mut osc_end = Oscillator::new(1000.0, sr);
    for i in end_start..total {
        let t = (i - end_start) as f32 / sr;
        let env = env_percussive(t, 0.5);
        buf[i] = sine(osc_end.tick()) * env * 0.5;
    }

    buf
}

fn scanner_sweep(sr: f32) -> Vec<f32> {
    let duration = 2.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let sweep = Sweep {
        start_freq: 200.0,
        end_freq: 8000.0,
        duration,
        logarithmic: true,
    };

    let mut phase = 0.0_f32;
    let mut filter = ResonantFilter::new();

    for i in 0..total {
        let t = i as f32 / sr;
        let freq = sweep.freq_at(t);
        phase += freq / sr;

        let raw = sine(phase) * 0.6 + saw(phase) * 0.2;
        let filtered = filter.process(raw, freq * 1.5, 0.4, sr);
        let env = env_swell(t, duration);

        buf[i] = filtered * env * 0.7;
    }

    let sweep2 = Sweep {
        start_freq: 6000.0,
        end_freq: 300.0,
        duration,
        logarithmic: true,
    };
    let mut phase2 = 0.0_f32;
    for i in 0..total {
        let t = i as f32 / sr;
        let freq = sweep2.freq_at(t);
        phase2 += freq / sr;
        let env = env_swell(t, duration);
        buf[i] += sine(phase2) * env * 0.2;
    }

    buf
}

fn terminal_beep(sr: f32) -> Vec<f32> {
    let duration = 0.15;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(880.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let phase = osc.tick();
        let wave = square(phase) * 0.4 + sine(phase) * 0.4;
        let env = env_adsr(t, duration, 0.002, 0.02, 0.6, 0.05);
        buf[i] = wave * env * 0.6;
        buf[i] = bitcrush(buf[i], 8);
    }

    buf
}

fn data_burst(sr: f32) -> Vec<f32> {
    let duration = 1.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();
    let mut phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;
        let bit_rate = 60.0;
        let bit_idx = (t * bit_rate) as u32;
        let freq = if (bit_idx.wrapping_mul(2654435761)) % 3 == 0 {
            1200.0
        } else if (bit_idx.wrapping_mul(2654435761)) % 3 == 1 {
            2400.0
        } else {
            1800.0
        };

        phase += freq / sr;
        let wave = square(phase) * 0.3 + sine(phase) * 0.3;
        let noise = rng.gen_range(-1.0..1.0) as f32 * 0.1;
        let env = env_swell(t, duration);

        buf[i] = (wave + noise) * env * 0.7;
        buf[i] = bitcrush(buf[i], 7);
    }

    buf
}

fn digital_glitch(sr: f32) -> Vec<f32> {
    let duration = 1.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();
    let mut phase = 0.0_f32;
    let mut held_sample = 0.0_f32;
    let mut hold_counter = 0u32;

    for i in 0..total {
        let t = i as f32 / sr;

        let base_freq = 400.0;
        let glitch = if rng.gen_range(0..100) < 15 {
            rng.gen_range(100.0..4000.0)
        } else {
            base_freq + 200.0 * sine(t * 7.0)
        };

        phase += glitch / sr;

        let wave = saw(phase) * 0.3 + square(phase) * 0.2 + sine(phase) * 0.2;

        hold_counter += 1;
        let hold_len = if rng.gen_range(0..100) < 10 {
            rng.gen_range(1..80)
        } else {
            1
        };
        if hold_counter >= hold_len {
            held_sample = wave;
            hold_counter = 0;
        }

        let env = env_swell(t, duration);
        buf[i] = bitcrush(held_sample, 5) * env * 0.6;

        if rng.gen_range(0..200) < 3 {
            let gap = rng.gen_range(100..800).min(total - i);
            for j in 0..gap {
                if i + j < total {
                    buf[i + j] = 0.0;
                }
            }
        }
    }

    buf
}

fn crt_hum(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    let mut scan_osc = Oscillator::new(15734.0 * 0.5, sr);
    let mut mains_osc = Oscillator::new(60.0, sr);
    let mut mains_h2 = Oscillator::new(120.0, sr);
    let mut mains_h3 = Oscillator::new(180.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = env_adsr(t, duration, 0.3, 0.2, 0.7, 0.5);

        let scan = sine(scan_osc.tick()) * 0.08;
        let mains = sine(mains_osc.tick()) * 0.25
            + sine(mains_h2.tick()) * 0.12
            + sine(mains_h3.tick()) * 0.06;
        let noise = rng.gen_range(-1.0..1.0) as f32 * 0.02;

        buf[i] = (scan + mains + noise) * env * 0.5;
    }

    buf
}

fn alarm_klaxon(sr: f32) -> Vec<f32> {
    let duration = 2.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;
        let cycle = (t * 3.5) % 1.0;
        let freq = if cycle < 0.5 { 800.0 } else { 600.0 };

        phase += freq / sr;
        let wave = square(phase) * 0.35 + sine(phase) * 0.35;
        let env = env_adsr(t, duration, 0.05, 0.1, 0.8, 0.2);

        let pulse = (sine(t * 3.5) * 0.3 + 0.7).max(0.0);

        buf[i] = wave * env * pulse * 0.6;
    }

    buf
}

fn power_up(sr: f32) -> Vec<f32> {
    let duration = 2.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    let sweep = Sweep {
        start_freq: 40.0,
        end_freq: 2000.0,
        duration: duration * 0.8,
        logarithmic: true,
    };

    let mut phase = 0.0_f32;
    let mut filter = ResonantFilter::new();

    for i in 0..total {
        let t = i as f32 / sr;
        let freq = sweep.freq_at(t);
        phase += freq / sr;

        let raw = saw(phase) * 0.4 + square(phase) * 0.2;
        let filtered = filter.process(raw, freq * 2.0, 0.6, sr);
        let noise = rng.gen_range(-1.0..1.0) as f32 * 0.05;

        let env = if t < 1.6 {
            (t / 1.6).powf(0.5)
        } else {
            let fade = (t - 1.6) / 0.4;
            1.0 - fade
        };

        buf[i] = (filtered + noise) * env.max(0.0) * 0.6;
    }

    buf
}

fn transmission(sr: f32) -> Vec<f32> {
    let duration = 2.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut carrier = Oscillator::new(1500.0, sr);
    let mut mod_osc = Oscillator::new(75.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        let mod_val = square(mod_osc.tick());
        let fm_depth = 400.0 * (1.0 + sine(t * 2.0)) * 0.5;
        carrier.set_freq(1500.0 + mod_val * fm_depth);

        let wave = sine(carrier.tick());

        let bit_t = (t * 20.0) as u32;
        let key = if (bit_t.wrapping_mul(48271)) % 5 < 3 { 1.0 } else { 0.3 };

        let env = env_swell(t, duration);
        buf[i] = wave * key * env * 0.5;
        buf[i] = bitcrush(buf[i], 9);
    }

    buf
}

fn decrypt_sequence(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    let mut phase = 0.0_f32;
    let mut pip_timer = 0.0_f32;
    let mut pip_active = false;
    let mut pip_freq = 1000.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;

        let pip_interval = lerp(0.15, 0.02, t / duration);
        pip_timer += 1.0 / sr;

        if pip_timer >= pip_interval {
            pip_timer = 0.0;
            pip_active = true;
            pip_freq = rng.gen_range(600.0..3000.0);
        }

        let pip_dur = 0.02;
        if pip_timer > pip_dur {
            pip_active = false;
        }

        if pip_active {
            phase += pip_freq / sr;
            let wave = sine(phase) * 0.5 + square(phase) * 0.15;
            let pip_env = env_percussive(pip_timer, pip_dur);
            buf[i] = wave * pip_env * 0.7;
        }

        let noise = rng.gen_range(-1.0..1.0) as f32;
        let noise_env = env_swell(t, duration) * 0.04;
        buf[i] += noise * noise_env;

        buf[i] = bitcrush(buf[i], 9);
    }

    let chord_start = ((duration - 0.4) * sr) as usize;
    let freqs = [523.25, 659.25, 783.99];
    let mut oscs: Vec<Oscillator> = freqs.iter().map(|&f| Oscillator::new(f, sr)).collect();
    for i in chord_start..total {
        let t = (i - chord_start) as f32 / sr;
        let env = env_percussive(t, 0.4);
        let chord: f32 = oscs.iter_mut().map(|o| sine(o.tick())).sum::<f32>() / 3.0;
        buf[i] += chord * env * 0.5;
    }

    buf
}

fn sonar_ping(sr: f32) -> Vec<f32> {
    let duration = 2.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(1200.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        let ping_dur = 0.08;
        let ping_env = if t < ping_dur {
            env_percussive(t, ping_dur)
        } else {
            0.0
        };
        let ping = sine(osc.tick()) * ping_env;

        let reverb = if t > 0.05 {
            let rt = t - 0.05;
            let decay = (-rt * 3.0).exp();
            sine(1180.0 * rt + 0.3) * decay * 0.3
        } else {
            0.0
        };

        let echo = if t > 0.4 {
            let et = t - 0.4;
            let decay = (-et * 5.0).exp();
            sine(1200.0 * et) * decay * 0.15
        } else {
            0.0
        };

        buf[i] = (ping + reverb + echo) * 0.7;
    }

    buf
}
