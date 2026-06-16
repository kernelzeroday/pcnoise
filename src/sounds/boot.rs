use super::SoundDef;
use crate::dsp::effects::{Bitcrusher, SchroederReverb};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use rand::Rng;

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "gameboy", category: "boot", description: "Descending arpeggio — square wave chip sound", render: gameboy },
    SoundDef { name: "playstation", category: "boot", description: "Ethereal pad swell with deep bass and reverb wash", render: playstation },
    SoundDef { name: "dreamcast", category: "boot", description: "Warm bass tone building with harmonic shimmer", render: dreamcast },
    SoundDef { name: "dialup", category: "boot", description: "Extended modem handshake — 6-phase negotiation", render: dialup },
    SoundDef { name: "floppy", category: "boot", description: "Floppy disk seek — stepper motor and spindle", render: floppy },
    SoundDef { name: "dos", category: "boot", description: "PC speaker beep pattern", render: dos },
    SoundDef { name: "bios_post", category: "boot", description: "POST diagnostic beep codes", render: bios_post },
];

fn gameboy(sr: f32) -> Vec<f32> {
    let duration = 0.8;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Pulse(0.25), 0.0, sr);
    let mut crusher = Bitcrusher::new(4, 2);

    // Two descending notes: ~2093Hz (C7) then ~1046Hz (C6)
    let notes: &[(f32, f32, f32)] = &[
        (0.0, 0.25, 2093.0),
        (0.25, 0.45, 1046.5),
    ];

    for &(start, len, freq) in notes {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for i in 0..n {
            if s + i >= total { break; }
            let t = i as f32 / sr;
            let wave = osc.tick();
            let env = if t < 0.005 { t / 0.005 } else { (1.0 - (t / len)).max(0.0).powf(0.5) };
            buf[s + i] = crusher.tick(wave * env * 0.7);
        }
    }

    buf
}

fn playstation(sr: f32) -> Vec<f32> {
    let duration = 4.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // Deep bass pad: detuned sines
    let mut bass1 = Oscillator::new(Waveform::Sine, 35.0, sr);
    let mut bass2 = Oscillator::new(Waveform::Sine, 37.0, sr);
    let mut bass3 = Oscillator::new(Waveform::Sine, 70.0, sr);

    // Shimmer via FM
    let mut shimmer = FmPair::new(523.0, 523.5, 0.3, sr);

    // Reverb for the wash
    let mut reverb = SchroederReverb::new(0.88, 0.4, 0.7, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        // Swell envelope
        let env = if t < 1.5 {
            (t / 1.5).powf(0.7)
        } else if t > duration - 1.0 {
            ((duration - t) / 1.0).max(0.0)
        } else {
            1.0
        };

        let bass = (bass1.tick() + bass2.tick()) * 0.25 + bass3.tick() * 0.15;

        // Shimmer fades in after 1s
        let shimmer_env = ((t - 1.0) / 1.5).clamp(0.0, 1.0);
        let shim = shimmer.tick() * shimmer_env * 0.15;

        let dry = (bass + shim) * env;
        buf[i] = reverb.tick(dry) * 0.7;
    }

    buf
}

fn dreamcast(sr: f32) -> Vec<f32> {
    let duration = 2.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut osc = Oscillator::new(Waveform::Saw, 105.0, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 400.0, 0.3, sr);
    let mut shimmer_osc = Oscillator::new(Waveform::Sine, 630.0, sr);
    let mut mod_osc = Oscillator::new(Waveform::Sine, 0.8, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        // Filter opens over time
        let cutoff = 400.0 + 2600.0 * frac * frac;
        filter.set_cutoff(cutoff);

        let raw = osc.tick();
        let filtered = filter.tick(raw);

        // Ring mod shimmer grows in
        let mod_val = mod_osc.tick();
        let shimmer = shimmer_osc.tick() * mod_val * frac * 0.2;

        let env = if t < 0.3 {
            t / 0.3
        } else if t > duration - 0.3 {
            ((duration - t) / 0.3).max(0.0)
        } else {
            1.0
        };

        buf[i] = (filtered * 0.5 + shimmer) * env * 0.6;
    }

    buf
}

fn dialup(sr: f32) -> Vec<f32> {
    let duration = 6.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();
    let mut crusher = Bitcrusher::new(8, 3);

    // Phase 1: off-hook (0.0-0.5s) — 350+440Hz dial tone
    let mut dt1 = Oscillator::new(Waveform::Sine, 350.0, sr);
    let mut dt2 = Oscillator::new(Waveform::Sine, 440.0, sr);
    for i in 0..(0.5 * sr) as usize {
        let t = i as f32 / sr;
        let env = if t < 0.02 { t / 0.02 } else if t > 0.45 { (0.5 - t) / 0.05 } else { 1.0 };
        buf[i] = (dt1.tick() + dt2.tick()) * 0.25 * env.max(0.0);
    }

    // Phase 2: dialing (0.5-1.2s) — DTMF-like tones
    let dtmf_freqs: &[(f32, f32)] = &[
        (697.0, 1209.0), (770.0, 1336.0), (852.0, 1477.0),
        (697.0, 1336.0), (770.0, 1209.0), (941.0, 1336.0),
        (852.0, 1209.0),
    ];
    let dial_start = (0.5 * sr) as usize;
    for (d, &(lo, hi)) in dtmf_freqs.iter().enumerate() {
        let mut lo_osc = Oscillator::new(Waveform::Sine, lo, sr);
        let mut hi_osc = Oscillator::new(Waveform::Sine, hi, sr);
        let tone_start = dial_start + (d as f32 * 0.1 * sr) as usize;
        let tone_len = (0.07 * sr) as usize;
        for j in 0..tone_len {
            let idx = tone_start + j;
            if idx >= total { break; }
            buf[idx] = (lo_osc.tick() + hi_osc.tick()) * 0.2;
        }
    }

    // Phase 3: ring (1.2-2.0s) — 440Hz pulsed
    let ring_start = (1.2 * sr) as usize;
    let mut ring_osc = Oscillator::new(Waveform::Sine, 440.0, sr);
    for i in ring_start..(2.0 * sr) as usize {
        if i >= total { break; }
        let t = (i - ring_start) as f32 / sr;
        let pulse = if (t * 2.5) % 1.0 < 0.5 { 1.0 } else { 0.0 };
        buf[i] = ring_osc.tick() * pulse * 0.3;
    }

    // Phase 4: carrier detect (2.0-2.5s) — 2100Hz answer tone
    let cd_start = (2.0 * sr) as usize;
    let mut ans_osc = Oscillator::new(Waveform::Sine, 2100.0, sr);
    for i in cd_start..(2.5 * sr) as usize {
        if i >= total { break; }
        let t = (i - cd_start) as f32 / sr;
        let env = if t < 0.02 { t / 0.02 } else { 1.0 };
        buf[i] = ans_osc.tick() * env * 0.4;
    }

    // Phase 5: handshake (2.5-4.5s) — frequency hopping with phase reversals
    let hs_start = (2.5 * sr) as usize;
    let mut phase = 0.0_f32;
    for i in hs_start..(4.5 * sr) as usize {
        if i >= total { break; }
        let t = (i - hs_start) as f32 / sr;
        let seg = (t * 15.0) as u32;
        let freq = match seg % 8 {
            0 => 1200.0, 1 => 2400.0, 2 => 1800.0, 3 => 600.0,
            4 => 2100.0, 5 => 980.0, 6 => 1650.0, _ => 2400.0,
        };
        let phase_flip = if seg % 5 == 0 { -1.0 } else { 1.0 };
        phase += freq / sr;
        let wave = (phase * std::f32::consts::TAU).sin() * phase_flip;
        let env = if t < 0.1 { t / 0.1 } else if t > 1.8 { (2.0 - t) / 0.2 } else { 1.0 };
        buf[i] = crusher.tick(wave * env.max(0.0) * 0.45);
    }

    // Phase 6: training/data (4.5-5.5s) — scrambled noise thinning to carrier
    let tr_start = (4.5 * sr) as usize;
    let mut carrier = Oscillator::new(Waveform::Sine, 1800.0, sr);
    for i in tr_start..(5.5 * sr) as usize {
        if i >= total { break; }
        let t = (i - tr_start) as f32 / sr;
        let noise_amt = (1.0 - t).max(0.0);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let tone = carrier.tick();
        let env = if t > 0.9 { (1.0 - t) / 0.1 } else { 1.0 };
        buf[i] = (tone * (1.0 - noise_amt * 0.5) + noise * noise_amt * 0.3) * env.max(0.0) * 0.4;
    }

    // Connected chime (5.5-6.0s)
    let ch_start = (5.5 * sr) as usize;
    let mut ch_osc = Oscillator::new(Waveform::Sine, 1000.0, sr);
    for i in ch_start..total {
        let t = (i - ch_start) as f32 / sr;
        let env = (1.0 - t / 0.5).max(0.0);
        buf[i] = ch_osc.tick() * env * env * 0.5;
    }

    buf
}

fn floppy(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    // Spindle motor: low filtered noise
    let mut motor_filter = StateVariableFilter::new(FilterMode::Lowpass, 180.0, 0.2, sr);
    let mut noise_osc = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);

    // Stepper clicks at semi-random intervals
    let mut next_click: f32 = 0.1;
    let mut click_filter = StateVariableFilter::new(FilterMode::Bandpass, 3000.0, 0.6, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        // Motor hum
        let motor = motor_filter.tick(noise_osc.tick() * 0.15);

        // Stepper clicks
        let click = if (t - next_click).abs() < 0.003 {
            let click_t = t - next_click + 0.003;
            let burst: f32 = rng.gen_range(-1.0..1.0);
            let env = (1.0 - click_t / 0.003).max(0.0);
            if click_t > 0.005 {
                next_click += rng.gen_range(0.08..0.22);
            }
            click_filter.tick(burst * env * 0.8)
        } else {
            click_filter.tick(0.0)
        };

        let env = if t < 0.2 { t / 0.2 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = (motor + click) * env * 0.7;
    }

    buf
}

fn dos(sr: f32) -> Vec<f32> {
    let duration = 0.6;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 0.0, sr);
    let mut crusher = Bitcrusher::new(1, 1);

    // Beep-beep-beeep pattern
    let beeps: &[(f32, f32, f32)] = &[
        (0.0, 0.08, 1000.0),
        (0.12, 0.08, 1000.0),
        (0.24, 0.2, 800.0),
    ];

    for &(start, len, freq) in beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.002 { t / 0.002 } else if t > len - 0.002 { ((len - t) / 0.002).max(0.0) } else { 1.0 };
            buf[s + j] = crusher.tick(osc.tick() * env * 0.6);
        }
    }

    buf
}

fn bios_post(sr: f32) -> Vec<f32> {
    let mut rng = rand::thread_rng();
    // Randomly pick a POST result
    let pattern: &[(f32, f32)] = match rng.gen_range(0..4) {
        0 => &[(0.0, 0.3)],                           // 1 short = success
        1 => &[(0.0, 0.8)],                           // 1 long = DRAM refresh
        2 => &[(0.0, 0.8), (1.0, 0.2), (1.4, 0.2)],  // 1 long 2 short = video
        _ => &[(0.0, 0.2), (0.4, 0.2), (0.8, 0.2)],  // 3 short = memory
    };

    let duration = pattern.last().map(|(s, l)| s + l + 0.2).unwrap_or(1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 1000.0, sr);

    for &(start, len) in pattern {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else if t > len - 0.003 { ((len - t) / 0.003).max(0.0) } else { 1.0 };
            buf[s + j] = osc.tick() * env * 0.5;
        }
    }

    buf
}
