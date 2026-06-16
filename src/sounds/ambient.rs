use super::SoundDef;
use crate::dsp::effects::SchroederReverb;
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::synth;
use rand::Rng;

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "server_room", category: "ambient", description: "Layered datacenter — fans, drives, status beeps", render: server_room },
    SoundDef { name: "static", category: "ambient", description: "TV/radio static with occasional signal fragments", render: tv_static },
    SoundDef { name: "interference", category: "ambient", description: "EMI noise patterns near a CRT", render: interference },
    SoundDef { name: "void", category: "ambient", description: "Deep space ambient drone", render: void },
];

fn server_room(sr: f32) -> Vec<f32> {
    let duration = 8.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    // Layer 1: fan noise (broadband, lowpassed)
    let mut noise_osc = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);
    let mut fan_filter = StateVariableFilter::new(FilterMode::Lowpass, 2000.0, 0.1, sr);

    // Layer 2: 60Hz mains hum
    let mut hum = Oscillator::new(Waveform::Sine, 60.0, sr);
    let mut hum2 = Oscillator::new(Waveform::Sine, 120.0, sr);

    // Layer 3: sporadic drive clicks (pre-schedule them)
    let mut click_times: Vec<f32> = Vec::new();
    let mut ct = rng.gen_range(0.5..2.0);
    while ct < duration - 0.5 {
        click_times.push(ct);
        ct += rng.gen_range(0.5..3.0);
    }

    // Layer 4: rare status beeps
    let mut beep_times: Vec<(f32, f32)> = Vec::new();
    let mut bt = rng.gen_range(1.0..3.0);
    while bt < duration - 1.0 {
        beep_times.push((bt, rng.gen_range(800.0..2000.0)));
        bt += rng.gen_range(2.0..5.0);
    }

    let mut click_filter = StateVariableFilter::new(FilterMode::Bandpass, 3500.0, 0.5, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        // Fan noise
        let fan = fan_filter.tick(noise_osc.tick()) * 0.12;

        // Hum
        let mains = hum.tick() * 0.04 + hum2.tick() * 0.02;

        // Drive clicks
        let mut click = 0.0_f32;
        for &ct in &click_times {
            let dt = t - ct;
            if dt >= 0.0 && dt < 0.005 {
                let burst: f32 = rng.gen_range(-1.0..1.0);
                let env = (1.0 - dt / 0.005).powf(3.0);
                click += click_filter.tick(burst * env * 0.4);
            }
        }

        // Status beeps
        let mut beep = 0.0_f32;
        for &(bt, freq) in &beep_times {
            let dt = t - bt;
            if dt >= 0.0 && dt < 0.06 {
                let env = (1.0 - dt / 0.06).powf(1.5);
                beep += synth::sine(freq * dt) * env * 0.08;
            }
        }

        let env = if t < 0.5 { t / 0.5 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = (fan + mains + click + beep) * env;
    }

    buf
}

fn tv_static(sr: f32) -> Vec<f32> {
    let duration = 5.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();
    let mut noise = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 8000.0, 0.1, sr);

    // Pre-schedule signal fragments
    let mut fragments: Vec<(f32, f32, Vec<f32>)> = Vec::new(); // (start, duration, freqs)
    let mut ft = rng.gen_range(0.5..1.5);
    while ft < duration - 1.0 {
        let frag_dur = rng.gen_range(0.1..0.3);
        let freqs: Vec<f32> = (0..rng.gen_range(2..5))
            .map(|_| rng.gen_range(200.0..1500.0))
            .collect();
        fragments.push((ft, frag_dur, freqs));
        ft += rng.gen_range(0.8..2.5);
    }

    for i in 0..total {
        let t = i as f32 / sr;

        // Shifting filter cutoff (tuning through frequencies)
        let cutoff = 4000.0 + 4000.0 * synth::sine(t * 0.3);
        filter.set_cutoff(cutoff);

        let static_noise = filter.tick(noise.tick()) * 0.25;

        // Signal fragments
        let mut signal = 0.0_f32;
        for (start, frag_dur, freqs) in &fragments {
            let dt = t - start;
            if dt >= 0.0 && dt < *frag_dur {
                let frag_env = (dt / 0.05).min(1.0) * ((frag_dur - dt) / 0.05).min(1.0);
                for &f in freqs {
                    signal += synth::sine(f * dt) * frag_env * 0.06;
                }
            }
        }

        let env = if t < 0.3 { t / 0.3 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = (static_noise + signal) * env;
    }

    buf
}

fn interference(sr: f32) -> Vec<f32> {
    let duration = 3.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    // Mains buzz with harmonics
    let mut mains: Vec<Oscillator> = (1..=6)
        .map(|h| Oscillator::new(Waveform::Sine, 60.0 * h as f32, sr))
        .collect();
    let harmonic_gains: [f32; 6] = [0.3, 0.2, 0.15, 0.1, 0.08, 0.05];

    // Digital hash bursts (pre-schedule)
    let mut bursts: Vec<(f32, f32)> = Vec::new();
    let mut bt = rng.gen_range(0.3..0.8);
    while bt < duration - 0.3 {
        bursts.push((bt, rng.gen_range(0.05..0.2)));
        bt += rng.gen_range(0.3..1.0);
    }

    let mut hash_phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;

        // Mains buzz
        let buzz: f32 = mains
            .iter_mut()
            .zip(harmonic_gains.iter())
            .map(|(osc, &gain)| osc.tick() * gain)
            .sum();

        // Digital hash
        let mut hash = 0.0_f32;
        for &(start, dur) in &bursts {
            let dt = t - start;
            if dt >= 0.0 && dt < dur {
                let freq = 400.0 + 3000.0 * ((dt * 200.0) as u32 as f32 * 0.001).fract();
                hash_phase += freq / sr;
                let env = (dt / 0.01).min(1.0) * ((dur - dt) / 0.01).min(1.0);
                hash += synth::square(hash_phase) * env * 0.15;
            }
        }

        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = (buzz + hash) * env * 0.6;
    }

    buf
}

fn void(sr: f32) -> Vec<f32> {
    let duration = 8.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut rng = rand::thread_rng();

    // Deep drone
    let mut drone = Oscillator::new(Waveform::Sine, 38.0, sr);
    let mut lfo = Oscillator::new(Waveform::Sine, 0.15, sr);

    // Filtered noise layer
    let mut noise = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);
    let mut noise_filter = StateVariableFilter::new(FilterMode::Lowpass, 150.0, 0.3, sr);

    // Deep reverberant pings (rare)
    let mut reverb = SchroederReverb::new(0.95, 0.3, 0.8, sr);
    let mut ping_times: Vec<(f32, f32)> = Vec::new();
    let mut pt = rng.gen_range(1.5..3.0);
    while pt < duration - 2.0 {
        ping_times.push((pt, rng.gen_range(400.0..800.0)));
        pt += rng.gen_range(2.0..4.0);
    }

    for i in 0..total {
        let t = i as f32 / sr;

        // LFO modulates drone pitch
        let lfo_val = lfo.tick();
        drone.set_freq(38.0 + lfo_val * 4.0);
        let drone_out = drone.tick() * 0.3;

        // Filtered noise
        let noise_out = noise_filter.tick(noise.tick()) * 0.08;

        // Pings
        let mut ping = 0.0_f32;
        for &(pt, freq) in &ping_times {
            let dt = t - pt;
            if dt >= 0.0 && dt < 0.15 {
                let env = (1.0 - dt / 0.15).powf(2.0);
                ping += synth::sine(freq * dt) * env * 0.12;
            }
        }

        let dry = drone_out + noise_out + ping;
        let wet = reverb.tick(dry);

        let env = if t < 1.0 { t / 1.0 } else if t > duration - 1.5 { ((duration - t) / 1.5).max(0.0) } else { 1.0 };
        buf[i] = wet * env;
    }

    buf
}
