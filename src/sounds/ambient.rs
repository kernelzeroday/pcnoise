use super::SoundDef;
use crate::dsp::effects::SchroederReverb;
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::synth;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "server_room", category: "ambient", description: "Layered datacenter — fans, drives, status beeps", render: server_room },
    SoundDef { name: "static", category: "ambient", description: "TV/radio static with occasional signal fragments", render: tv_static },
    SoundDef { name: "interference", category: "ambient", description: "EMI noise patterns near a CRT", render: interference },
    SoundDef { name: "void", category: "ambient", description: "Deep space ambient drone", render: void },
];

fn server_room(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(6.0..10.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let fan_cutoff = rng.gen_range(1500.0..3000.0);
    let mut noise_osc = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);
    let mut fan_filter = StateVariableFilter::new(FilterMode::Lowpass, fan_cutoff, rng.gen_range(0.05..0.2), sr);

    let mains = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum = Oscillator::new(Waveform::Sine, mains, sr);
    let mut hum2 = Oscillator::new(Waveform::Sine, mains * 2.0, sr);
    let hum_vol = rng.gen_range(0.02..0.06);

    let mut click_times: Vec<f32> = Vec::new();
    let mut ct = rng.gen_range(0.3..1.5);
    while ct < duration - 0.5 { click_times.push(ct); ct += rng.gen_range(0.3..4.0); }

    let mut beep_times: Vec<(f32, f32)> = Vec::new();
    let mut bt = rng.gen_range(0.5..2.5);
    while bt < duration - 1.0 { beep_times.push((bt, rng.gen_range(600.0..2500.0))); bt += rng.gen_range(1.5..6.0); }

    let click_freq = rng.gen_range(2500.0..5000.0);
    let mut click_filter = StateVariableFilter::new(FilterMode::Bandpass, click_freq, rng.gen_range(0.3..0.7), sr);
    let fan_vol = rng.gen_range(0.08..0.18);

    for i in 0..total {
        let t = i as f32 / sr;

        let fan = fan_filter.tick(noise_osc.tick()) * fan_vol;
        let mains_out = hum.tick() * hum_vol + hum2.tick() * hum_vol * 0.5;

        let mut click = 0.0_f32;
        for &ct in &click_times {
            let dt = t - ct;
            if dt >= 0.0 && dt < 0.005 {
                let burst: f32 = rng.gen_range(-1.0..1.0);
                let env = (1.0 - dt / 0.005).powf(3.0);
                click += click_filter.tick(burst * env * 0.4);
            }
        }

        let mut beep = 0.0_f32;
        for &(bt, freq) in &beep_times {
            let dt = t - bt;
            if dt >= 0.0 && dt < 0.06 {
                let env = (1.0 - dt / 0.06).powf(1.5);
                beep += synth::sine(freq * dt) * env * rng.gen_range(0.05..0.1);
            }
        }

        let env = if t < 0.5 { t / 0.5 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = (fan + mains_out + click + beep) * env;
    }

    buf
}

fn tv_static(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(3.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut noise = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);
    let base_cutoff = rng.gen_range(3000.0..6000.0);
    let cutoff_mod = rng.gen_range(2000.0..5000.0);
    let cutoff_rate = rng.gen_range(0.15..0.5);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, base_cutoff, 0.1, sr);

    let mut fragments: Vec<(f32, f32, Vec<f32>)> = Vec::new();
    let mut ft = rng.gen_range(0.3..1.5);
    while ft < duration - 1.0 {
        let frag_dur = rng.gen_range(0.08..0.4);
        let freqs: Vec<f32> = (0..rng.gen_range(2..6)).map(|_| rng.gen_range(150.0..2000.0)).collect();
        fragments.push((ft, frag_dur, freqs));
        ft += rng.gen_range(0.5..3.0);
    }

    let static_vol = rng.gen_range(0.15..0.35);

    for i in 0..total {
        let t = i as f32 / sr;

        let cutoff = base_cutoff + cutoff_mod * synth::sine(t * cutoff_rate);
        filter.set_cutoff(cutoff);

        let static_noise = filter.tick(noise.tick()) * static_vol;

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

fn interference(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mains_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let num_harmonics = rng.gen_range(4..8);
    let mut mains: Vec<Oscillator> = (1..=num_harmonics)
        .map(|h| Oscillator::new(Waveform::Sine, mains_freq * h as f32, sr))
        .collect();
    let harmonic_gains: Vec<f32> = (0..num_harmonics).map(|i| rng.gen_range(0.05..0.35) / (i as f32 + 1.0)).collect();

    let mut bursts: Vec<(f32, f32)> = Vec::new();
    let mut bt = rng.gen_range(0.2..0.8);
    while bt < duration - 0.3 { bursts.push((bt, rng.gen_range(0.03..0.25))); bt += rng.gen_range(0.2..1.2); }

    let mut hash_phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;

        let buzz: f32 = mains.iter_mut().zip(harmonic_gains.iter()).map(|(osc, &gain)| osc.tick() * gain).sum();

        let mut hash = 0.0_f32;
        for &(start, dur) in &bursts {
            let dt = t - start;
            if dt >= 0.0 && dt < dur {
                let freq = rng.gen_range(300.0..4000.0);
                hash_phase += freq / sr;
                let env = (dt / 0.01).min(1.0) * ((dur - dt) / 0.01).min(1.0);
                hash += synth::square(hash_phase) * env * rng.gen_range(0.1..0.2);
            }
        }

        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = (buzz + hash) * env * 0.6;
    }

    buf
}

fn void(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(6.0..12.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let drone_freq = rng.gen_range(25.0..55.0);
    let lfo_rate = rng.gen_range(0.08..0.25);
    let lfo_depth = rng.gen_range(2.0..6.0);
    let mut drone = Oscillator::new(Waveform::Sine, drone_freq, sr);
    let mut lfo = Oscillator::new(Waveform::Sine, lfo_rate, sr);

    let noise_cutoff = rng.gen_range(100.0..250.0);
    let mut noise = Oscillator::new(Waveform::WhiteNoise, 0.0, sr);
    let mut noise_filter = StateVariableFilter::new(FilterMode::Lowpass, noise_cutoff, rng.gen_range(0.2..0.5), sr);

    let room = rng.gen_range(0.9..0.98);
    let mut reverb = SchroederReverb::new(room, rng.gen_range(0.2..0.4), rng.gen_range(0.7..0.9), sr);

    let mut ping_times: Vec<(f32, f32)> = Vec::new();
    let mut pt = rng.gen_range(1.0..3.0);
    while pt < duration - 2.0 { ping_times.push((pt, rng.gen_range(300.0..1000.0))); pt += rng.gen_range(1.5..5.0); }

    let drone_vol = rng.gen_range(0.2..0.4);
    let noise_vol = rng.gen_range(0.05..0.12);
    let fade_in = rng.gen_range(0.8..1.5);
    let fade_out = rng.gen_range(1.0..2.0);

    for i in 0..total {
        let t = i as f32 / sr;

        let lfo_val = lfo.tick();
        drone.set_freq(drone_freq + lfo_val * lfo_depth);
        let drone_out = drone.tick() * drone_vol;

        let noise_out = noise_filter.tick(noise.tick()) * noise_vol;

        let mut ping = 0.0_f32;
        for &(pt, freq) in &ping_times {
            let dt = t - pt;
            if dt >= 0.0 && dt < 0.15 {
                let env = (1.0 - dt / 0.15).powf(2.0);
                ping += synth::sine(freq * dt) * env * rng.gen_range(0.08..0.15);
            }
        }

        let dry = drone_out + noise_out + ping;
        let wet = reverb.tick(dry);

        let env = if t < fade_in { t / fade_in } else if t > duration - fade_out { ((duration - t) / fade_out).max(0.0) } else { 1.0 };
        buf[i] = wet * env;
    }

    buf
}
