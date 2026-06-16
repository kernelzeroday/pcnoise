use super::{split_seed, SoundDef};
use crate::dsp::effects::{FeedbackDelay, SchroederReverb};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::fm::FmPair;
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

// =============================================================================
// server_room — 4 archetypes
// =============================================================================

fn server_room(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => server_fan_clicks(&mut rng, sr),
        1 => server_dense_drones(&mut rng, sr),
        2 => server_rhythmic(&mut rng, sr),
        _ => server_resonant_industrial(&mut rng, sr),
    }
}

/// A: Fan noise + random disk clicks + status beeps + mains hum
fn server_fan_clicks(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(5.0..10.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let fan_cutoff = rng.gen_range(1500.0..3000.0);
    let mut fan_filter = StateVariableFilter::new(FilterMode::Lowpass, fan_cutoff, rng.gen_range(0.05..0.2), sr);
    let fan_vol = rng.gen_range(0.08..0.18);

    let mains = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum = Oscillator::new(Waveform::Sine, mains, sr);
    let mut hum2 = Oscillator::new(Waveform::Sine, mains * 2.0, sr);
    let hum_vol = rng.gen_range(0.02..0.06);

    // Pre-schedule clicks
    let mut click_times: Vec<f32> = Vec::new();
    let mut ct = rng.gen_range(0.3..1.5);
    while ct < duration - 0.5 { click_times.push(ct); ct += rng.gen_range(0.3..4.0); }
    let click_freq = rng.gen_range(2500.0..5000.0);
    let mut click_filter = StateVariableFilter::new(FilterMode::Bandpass, click_freq, rng.gen_range(0.3..0.7), sr);

    // Pre-schedule beeps
    let mut beep_times: Vec<(f32, f32)> = Vec::new();
    let mut bt = rng.gen_range(0.5..2.5);
    while bt < duration - 1.0 { beep_times.push((bt, rng.gen_range(600.0..2500.0))); bt += rng.gen_range(1.5..6.0); }

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let fan = fan_filter.tick(noise) * fan_vol;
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

/// B: Multiple filtered noise bands simulating HVAC/fans/drives, slow LFOs
fn server_dense_drones(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(5.0..10.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let num_bands = rng.gen_range(3..6);
    let mut filters: Vec<StateVariableFilter> = Vec::new();
    let mut lfo_rates: Vec<f32> = Vec::new();
    let mut lfo_depths: Vec<f32> = Vec::new();
    let mut cutoffs: Vec<f32> = Vec::new();
    let mut vols: Vec<f32> = Vec::new();

    for _ in 0..num_bands {
        let cutoff = rng.gen_range(200.0..4000.0);
        cutoffs.push(cutoff);
        filters.push(StateVariableFilter::new(FilterMode::Lowpass, cutoff, rng.gen_range(0.1..0.4), sr));
        lfo_rates.push(rng.gen_range(0.05..0.3));
        lfo_depths.push(rng.gen_range(100.0..800.0));
        vols.push(rng.gen_range(0.04..0.12));
    }

    let mains = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut hum = Oscillator::new(Waveform::Sine, mains, sr);
    let hum_vol = rng.gen_range(0.01..0.04);
    let fade = rng.gen_range(0.8..1.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let mut sample = 0.0_f32;

        for b in 0..num_bands {
            let lfo_val = (t * lfo_rates[b] * std::f32::consts::TAU).sin();
            let cutoff = cutoffs[b] + lfo_val * lfo_depths[b];
            filters[b].set_cutoff(cutoff.max(50.0));
            sample += filters[b].tick(noise) * vols[b];
        }

        sample += hum.tick() * hum_vol;
        let env = if t < fade { t / fade } else if t > duration - fade { ((duration - t) / fade).max(0.0) } else { 1.0 };
        buf[i] = sample * env;
    }
    buf
}

/// C: Patterned noise bursts (HDD seeks), motor hum, periodic status chirps
fn server_rhythmic(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(5.0..10.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let motor_freq = rng.gen_range(90.0..180.0);
    let mut motor = Oscillator::new(Waveform::Sine, motor_freq, sr);
    let motor_vol = rng.gen_range(0.04..0.08);

    // HDD seek pattern: regular interval bursts
    let seek_interval = rng.gen_range(0.3..0.8);
    let seek_dur = rng.gen_range(0.01..0.03);
    let mut seek_filter = StateVariableFilter::new(FilterMode::Bandpass, rng.gen_range(2000.0..5000.0), rng.gen_range(0.2..0.5), sr);
    let seek_vol = rng.gen_range(0.15..0.3);

    // Status chirps at exact interval
    let chirp_interval = rng.gen_range(1.5..3.0);
    let chirp_freq = rng.gen_range(1200.0..2000.0);
    let chirp_dur = 0.04;

    // Fan noise bed
    let mut fan_filter = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(1200.0..2500.0), rng.gen_range(0.05..0.15), sr);
    let fan_vol = rng.gen_range(0.05..0.1);
    let fade = rng.gen_range(0.6..1.2);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);

        let fan = fan_filter.tick(noise) * fan_vol;
        let motor_out = motor.tick() * motor_vol;

        // Seek bursts at regular intervals
        let seek_phase = t % seek_interval;
        let seek = if seek_phase < seek_dur {
            let burst: f32 = rng.gen_range(-1.0..1.0);
            let env = (1.0 - seek_phase / seek_dur).powf(2.0);
            seek_filter.tick(burst) * env * seek_vol
        } else { 0.0 };

        // Status chirps at exact intervals
        let chirp_phase = t % chirp_interval;
        let chirp = if chirp_phase < chirp_dur {
            let env = (1.0 - chirp_phase / chirp_dur).powf(1.5);
            synth::sine(chirp_freq * chirp_phase) * env * 0.08
        } else { 0.0 };

        let env = if t < fade { t / fade } else if t > duration - fade { ((duration - t) / fade).max(0.0) } else { 1.0 };
        buf[i] = (fan + motor_out + seek + chirp) * env;
    }
    buf
}

/// D: White noise through multiple SVF bandpasses at harmonic frequencies, creating pitched industrial drone
fn server_resonant_industrial(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(5.0..10.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mains = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let num_harmonics = rng.gen_range(4..8);
    let mut bp_filters: Vec<StateVariableFilter> = Vec::new();
    let mut bp_vols: Vec<f32> = Vec::new();
    for h in 1..=num_harmonics {
        let freq = mains * h as f32;
        bp_filters.push(StateVariableFilter::new(FilterMode::Bandpass, freq, rng.gen_range(0.85..0.95), sr));
        bp_vols.push(rng.gen_range(0.06..0.15) / (h as f32).sqrt());
    }

    // Pre-schedule impulse clicks
    let mut click_times: Vec<f32> = Vec::new();
    let mut ct = rng.gen_range(1.0..3.0);
    while ct < duration - 1.0 { click_times.push(ct); ct += rng.gen_range(2.0..5.0); }

    let fade = rng.gen_range(0.8..1.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let mut sample = 0.0_f32;

        for (f, v) in bp_filters.iter_mut().zip(bp_vols.iter()) {
            sample += f.tick(noise) * v;
        }

        // Occasional impulse clicks
        for &ct in &click_times {
            let dt = t - ct;
            if dt >= 0.0 && dt < 0.002 {
                let env = (1.0 - dt / 0.002).powf(4.0);
                sample += rng.gen_range(-1.0..1.0) * env * 0.3;
            }
        }

        let env = if t < fade { t / fade } else if t > duration - fade { ((duration - t) / fade).max(0.0) } else { 1.0 };
        buf[i] = sample * env;
    }
    buf
}

// =============================================================================
// static — 4 archetypes
// =============================================================================

fn tv_static(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => static_filtered_fragments(&mut rng, sr),
        1 => static_bitcrushed(&mut rng, sr),
        2 => static_interstation_sweep(&mut rng, sr),
        _ => static_crackle_pop(&mut rng, sr),
    }
}

/// A: LFO-modulated LP noise with occasional tonal signal fragments
fn static_filtered_fragments(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let base_cutoff = rng.gen_range(3000.0..6000.0);
    let cutoff_mod = rng.gen_range(2000.0..5000.0);
    let cutoff_rate = rng.gen_range(0.15..0.5);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, base_cutoff, 0.1, sr);
    let static_vol = rng.gen_range(0.15..0.35);

    // Pre-schedule signal fragments
    let mut fragments: Vec<(f32, f32, Vec<f32>)> = Vec::new();
    let mut ft = rng.gen_range(0.3..1.5);
    while ft < duration - 1.0 {
        let frag_dur = rng.gen_range(0.08..0.4);
        let freqs: Vec<f32> = (0..rng.gen_range(2..6)).map(|_| rng.gen_range(150.0..2000.0)).collect();
        fragments.push((ft, frag_dur, freqs));
        ft += rng.gen_range(0.5..3.0);
    }

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);

        let cutoff = base_cutoff + cutoff_mod * (t * cutoff_rate * std::f32::consts::TAU).sin();
        filter.set_cutoff(cutoff.max(100.0));
        let static_noise = filter.tick(noise) * static_vol;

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

/// B: Noise through bitcrusher with LFO-modulated bit depth, digital character
fn static_bitcrushed(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(4000.0..8000.0), rng.gen_range(0.05..0.2), sr);
    let lfo_rate = rng.gen_range(0.2..0.8);
    let static_vol = rng.gen_range(0.15..0.3);

    // Use manual bitcrush with varying bit depth since Bitcrusher has fixed bits
    let min_bits = 4;
    let max_bits = 12;

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let filtered = filter.tick(noise);

        // LFO modulates bit depth between 4 and 12
        let lfo_val = (t * lfo_rate * std::f32::consts::TAU).sin() * 0.5 + 0.5;
        let bits = min_bits + ((max_bits - min_bits) as f32 * lfo_val) as u32;
        let levels = (1u32 << bits) as f32;
        let crushed = (filtered * levels).round() / levels;

        let env = if t < 0.3 { t / 0.3 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = crushed * static_vol * env;
    }
    buf
}

/// C: Noise with slow BP sweep simulating tuning, signal emerges at certain frequencies
fn static_interstation_sweep(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let sweep_start = rng.gen_range(200.0..600.0);
    let sweep_end = rng.gen_range(4000.0..8000.0);
    let mut bp_filter = StateVariableFilter::new(FilterMode::Bandpass, sweep_start, rng.gen_range(0.6..0.85), sr);
    let noise_vol = rng.gen_range(0.2..0.4);

    // Pre-schedule "station" frequencies where signal emerges
    let num_stations = rng.gen_range(2..5);
    let station_freqs: Vec<f32> = (0..num_stations).map(|_| rng.gen_range(800.0..5000.0)).collect();
    let station_tones: Vec<f32> = (0..num_stations).map(|_| rng.gen_range(200.0..1500.0)).collect();
    let station_width = rng.gen_range(200.0..500.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);

        // Slow sweep across frequency range
        let frac = t / duration;
        let sweep_freq = sweep_start * (sweep_end / sweep_start).powf(frac);
        bp_filter.set_cutoff(sweep_freq);
        let static_out = bp_filter.tick(noise) * noise_vol;

        // Signal emerges when sweep crosses station frequencies
        let mut signal = 0.0_f32;
        for s in 0..num_stations {
            let dist = (sweep_freq - station_freqs[s]).abs();
            if dist < station_width {
                let proximity = 1.0 - dist / station_width;
                signal += synth::sine(station_tones[s] * t) * proximity * 0.15;
            }
        }

        let env = if t < 0.4 { t / 0.4 } else if t > duration - 0.4 { ((duration - t) / 0.4).max(0.0) } else { 1.0 };
        buf[i] = (static_out + signal) * env;
    }
    buf
}

/// D: Sparse noise impulses (vinyl crackle), intermittent very short sine fragments
fn static_crackle_pop(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // Pre-schedule crackle impulses
    let num_crackles = rng.gen_range(40..120);
    let mut crackle_times: Vec<f32> = (0..num_crackles).map(|_| rng.gen_range(0.2..duration - 0.2)).collect();
    crackle_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let crackle_dur = 0.001;

    // Pre-schedule short sine fragments
    let mut frag_times: Vec<(f32, f32, f32)> = Vec::new();
    let mut ft = rng.gen_range(0.5..2.0);
    while ft < duration - 0.5 {
        let freq = rng.gen_range(300.0..2000.0);
        let fdur = rng.gen_range(0.01..0.05);
        frag_times.push((ft, freq, fdur));
        ft += rng.gen_range(1.0..3.0);
    }

    // Low background hiss
    let mut hiss_filter = StateVariableFilter::new(FilterMode::Highpass, rng.gen_range(4000.0..8000.0), rng.gen_range(0.05..0.15), sr);
    let hiss_vol = rng.gen_range(0.03..0.08);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let hiss = hiss_filter.tick(noise) * hiss_vol;

        // Crackle impulses
        let mut crackle = 0.0_f32;
        for &ct in &crackle_times {
            let dt = t - ct;
            if dt >= 0.0 && dt < crackle_dur {
                let env = (1.0 - dt / crackle_dur).powf(4.0);
                crackle += rng.gen_range(-1.0..1.0) * env * rng.gen_range(0.1..0.35);
            }
        }

        // Short sine fragments
        let mut frag = 0.0_f32;
        for &(start, freq, fdur) in &frag_times {
            let dt = t - start;
            if dt >= 0.0 && dt < fdur {
                let env = (dt / 0.003).min(1.0) * ((fdur - dt) / 0.003).min(1.0);
                frag += synth::sine(freq * dt) * env * 0.1;
            }
        }

        let env = if t < 0.3 { t / 0.3 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = (hiss + crackle + frag) * env;
    }
    buf
}

// =============================================================================
// interference — 4 archetypes
// =============================================================================

fn interference(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => interference_mains_bursts(&mut rng, sr),
        1 => interference_crt_whine(&mut rng, sr),
        2 => interference_digital(&mut rng, sr),
        _ => interference_motor(&mut rng, sr),
    }
}

/// A: 50/60Hz with harmonic series, intermittent square-wave hash bursts
fn interference_mains_bursts(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mains_freq = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let num_harmonics = rng.gen_range(4..8);
    let mut mains: Vec<Oscillator> = (1..=num_harmonics)
        .map(|h| Oscillator::new(Waveform::Sine, mains_freq * h as f32, sr))
        .collect();
    let harmonic_gains: Vec<f32> = (0..num_harmonics).map(|i| rng.gen_range(0.05..0.35) / (i as f32 + 1.0)).collect();

    // Pre-schedule hash bursts
    let mut bursts: Vec<(f32, f32, f32)> = Vec::new();
    let mut bt = rng.gen_range(0.2..0.8);
    while bt < duration - 0.3 {
        let bdur = rng.gen_range(0.03..0.25);
        let freq = rng.gen_range(300.0..4000.0);
        bursts.push((bt, bdur, freq));
        bt += rng.gen_range(0.2..1.2);
    }

    let mut hash_phase = 0.0_f32;

    for i in 0..total {
        let t = i as f32 / sr;
        let buzz: f32 = mains.iter_mut().zip(harmonic_gains.iter()).map(|(osc, &gain)| osc.tick() * gain).sum();

        let mut hash = 0.0_f32;
        for &(start, dur, freq) in &bursts {
            let dt = t - start;
            if dt >= 0.0 && dt < dur {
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

/// B: High-freq CRT whine ~7.8kHz with frame-rate amplitude LFO, plus mains buzz
fn interference_crt_whine(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let whine_freq = rng.gen_range(7500.0..8200.0);
    let mut whine_osc = Oscillator::new(Waveform::Sine, whine_freq, sr);
    let whine_vol = rng.gen_range(0.08..0.18);

    // Frame-rate amplitude LFO (50/60Hz for PAL/NTSC frame scanning)
    let frame_rate = if rng.gen_range(0..2) == 0 { 60.0 } else { 50.0 };
    let mut frame_lfo = Oscillator::new(Waveform::Sine, frame_rate, sr);
    let lfo_depth = rng.gen_range(0.3..0.7);

    // Mains buzz undertone
    let mains_freq = frame_rate;
    let mut mains = Oscillator::new(Waveform::Sine, mains_freq, sr);
    let mut mains2 = Oscillator::new(Waveform::Sine, mains_freq * 2.0, sr);
    let mains_vol = rng.gen_range(0.04..0.1);

    // Slight noise floor
    let noise_vol = rng.gen_range(0.01..0.03);

    for i in 0..total {
        let t = i as f32 / sr;

        let lfo_val = frame_lfo.tick() * lfo_depth;
        let am_envelope = 1.0 - lfo_depth + lfo_val;
        let whine = whine_osc.tick() * whine_vol * am_envelope;

        let mains_out = mains.tick() * mains_vol + mains2.tick() * mains_vol * 0.5;
        let noise: f32 = rng.gen_range(-1.0..1.0) * noise_vol;

        let env = if t < 0.15 { t / 0.15 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = (whine + mains_out + noise) * env;
    }
    buf
}

/// C: Periodic noise bursts through short FeedbackDelay for comb/metallic character
fn interference_digital(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let burst_interval = rng.gen_range(0.08..0.2);
    let burst_dur = rng.gen_range(0.005..0.02);
    let burst_vol = rng.gen_range(0.2..0.4);

    // Short delay for comb-filter metallic character
    let delay_time = rng.gen_range(0.001..0.005);
    let mut delay = FeedbackDelay::new(delay_time, rng.gen_range(0.5..0.8), rng.gen_range(0.4..0.7), rng.gen_range(8000.0..12000.0), sr);

    // Background digital hiss
    let mut hiss_filter = StateVariableFilter::new(FilterMode::Highpass, rng.gen_range(3000.0..6000.0), rng.gen_range(0.05..0.15), sr);
    let hiss_vol = rng.gen_range(0.02..0.06);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);

        // Periodic bursts at regular intervals
        let burst_phase = t % burst_interval;
        let burst = if burst_phase < burst_dur {
            let env = (1.0 - burst_phase / burst_dur).powf(2.0);
            noise * env * burst_vol
        } else { 0.0 };

        let metallic = delay.tick(burst);
        let hiss = hiss_filter.tick(noise) * hiss_vol;

        let env = if t < 0.1 { t / 0.1 } else if t > duration - 0.15 { ((duration - t) / 0.15).max(0.0) } else { 1.0 };
        buf[i] = (metallic + hiss) * env;
    }
    buf
}

/// D: Rotating field: sine at fundamental with amplitude modulated by slow triangle LFO, plus broadband noise
fn interference_motor(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let fundamental = rng.gen_range(80.0..200.0);
    let mut osc = Oscillator::new(Waveform::Sine, fundamental, sr);
    let mut osc_h2 = Oscillator::new(Waveform::Sine, fundamental * 2.0, sr);
    let osc_vol = rng.gen_range(0.15..0.3);
    let h2_vol = rng.gen_range(0.05..0.12);

    // Slow triangle LFO for amplitude modulation (rotation wobble)
    let rotation_rate = rng.gen_range(0.5..2.0);
    let mut am_lfo = Oscillator::new(Waveform::Triangle, rotation_rate, sr);
    let am_depth = rng.gen_range(0.3..0.6);

    // Broadband noise at rotation rate (periodic bursts)
    let noise_burst_dur = rng.gen_range(0.005..0.015);
    let noise_vol = rng.gen_range(0.06..0.15);
    let rotation_period = 1.0 / rotation_rate;

    for i in 0..total {
        let t = i as f32 / sr;

        let am_val = am_lfo.tick();
        let am_env = 1.0 - am_depth + am_depth * (am_val * 0.5 + 0.5);
        let motor = (osc.tick() * osc_vol + osc_h2.tick() * h2_vol) * am_env;

        // Broadband noise burst once per rotation
        let rot_phase = t % rotation_period;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let noise_burst = if rot_phase < noise_burst_dur {
            let env = (1.0 - rot_phase / noise_burst_dur).powf(2.0);
            noise * env * noise_vol
        } else { 0.0 };

        let env = if t < 0.15 { t / 0.15 } else if t > duration - 0.2 { ((duration - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = (motor + noise_burst) * env;
    }
    buf
}

// =============================================================================
// void — 4 archetypes
// =============================================================================

fn void(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => void_drone_pings(&mut rng, sr),
        1 => void_fm_dark_pad(&mut rng, sr),
        2 => void_spectral_freeze(&mut rng, sr),
        _ => void_granular(&mut rng, sr),
    }
}

/// A: Slow LFO sine drone, filtered noise bed, sparse sine pings in heavy reverb
fn void_drone_pings(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(6.0..12.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let drone_freq = rng.gen_range(25.0..55.0);
    let lfo_rate = rng.gen_range(0.08..0.25);
    let lfo_depth = rng.gen_range(2.0..6.0);
    let mut drone = Oscillator::new(Waveform::Sine, drone_freq, sr);
    let mut lfo = Oscillator::new(Waveform::Sine, lfo_rate, sr);
    let drone_vol = rng.gen_range(0.2..0.4);

    let noise_cutoff = rng.gen_range(100.0..250.0);
    let mut noise_filter = StateVariableFilter::new(FilterMode::Lowpass, noise_cutoff, rng.gen_range(0.2..0.5), sr);
    let noise_vol = rng.gen_range(0.05..0.12);

    let room = rng.gen_range(0.9..0.98);
    let mut reverb = SchroederReverb::new(room, rng.gen_range(0.2..0.4), rng.gen_range(0.7..0.9), sr);

    // Pre-schedule pings
    let mut ping_times: Vec<(f32, f32)> = Vec::new();
    let mut pt = rng.gen_range(1.0..3.0);
    while pt < duration - 2.0 { ping_times.push((pt, rng.gen_range(300.0..1000.0))); pt += rng.gen_range(1.5..5.0); }

    let fade_in = rng.gen_range(0.8..1.5);
    let fade_out = rng.gen_range(1.0..2.0);

    for i in 0..total {
        let t = i as f32 / sr;

        let lfo_val = lfo.tick();
        drone.set_freq(drone_freq + lfo_val * lfo_depth);
        let drone_out = drone.tick() * drone_vol;

        let noise: f32 = rng.gen_range(-1.0..1.0);
        let noise_out = noise_filter.tick(noise) * noise_vol;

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

/// B: FmPair at 15-30Hz with slow mod index LFO, through heavy reverb, sub-harmonic texture
fn void_fm_dark_pad(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(6.0..12.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let carrier_freq = rng.gen_range(15.0..30.0);
    let mod_ratio = rng.gen_range(1.0..3.0);
    let max_index = rng.gen_range(1.5..4.0);
    let mut fm = FmPair::new(carrier_freq, carrier_freq * mod_ratio, 0.0, sr);
    let fm_vol = rng.gen_range(0.25..0.45);

    let lfo_rate = rng.gen_range(0.03..0.12);
    let mut index_lfo = Oscillator::new(Waveform::Sine, lfo_rate, sr);

    // Sub-harmonic reinforcement
    let sub_freq = carrier_freq * 0.5;
    let mut sub_osc = Oscillator::new(Waveform::Sine, sub_freq, sr);
    let sub_vol = rng.gen_range(0.1..0.2);

    let room = rng.gen_range(0.92..0.98);
    let mut reverb = SchroederReverb::new(room, rng.gen_range(0.15..0.3), rng.gen_range(0.6..0.85), sr);

    let fade_in = rng.gen_range(1.0..2.0);
    let fade_out = rng.gen_range(1.5..2.5);

    for i in 0..total {
        let t = i as f32 / sr;

        let lfo_val = index_lfo.tick() * 0.5 + 0.5; // 0..1
        fm.set_mod_index(lfo_val * max_index);
        let fm_out = fm.tick() * fm_vol;

        let sub_out = sub_osc.tick() * sub_vol;

        let dry = fm_out + sub_out;
        let wet = reverb.tick(dry);

        let env = if t < fade_in { t / fade_in } else if t > duration - fade_out { ((duration - t) / fade_out).max(0.0) } else { 1.0 };
        buf[i] = wet * env;
    }
    buf
}

/// C: Filtered noise through very narrow BP SVF that slowly drifts, illusion of held tone, reverb
fn void_spectral_freeze(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(6.0..12.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let base_freq = rng.gen_range(150.0..500.0);
    let drift_range = rng.gen_range(50.0..200.0);
    let drift_rate = rng.gen_range(0.02..0.08);
    let resonance = rng.gen_range(0.92..0.98); // Very narrow
    let mut bp_filter = StateVariableFilter::new(FilterMode::Bandpass, base_freq, resonance, sr);
    let bp_vol = rng.gen_range(0.4..0.7);

    // Secondary wider noise bed for atmosphere
    let mut lp_filter = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(200.0..400.0), rng.gen_range(0.1..0.3), sr);
    let bed_vol = rng.gen_range(0.03..0.08);

    let room = rng.gen_range(0.9..0.97);
    let mut reverb = SchroederReverb::new(room, rng.gen_range(0.2..0.35), rng.gen_range(0.65..0.85), sr);

    let fade_in = rng.gen_range(1.0..2.0);
    let fade_out = rng.gen_range(1.5..2.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);

        // Slowly drifting center frequency
        let drift = (t * drift_rate * std::f32::consts::TAU).sin() * drift_range;
        bp_filter.set_cutoff(base_freq + drift);
        let resonant = bp_filter.tick(noise) * bp_vol;

        let bed = lp_filter.tick(noise) * bed_vol;
        let dry = resonant + bed;
        let wet = reverb.tick(dry);

        let env = if t < fade_in { t / fade_in } else if t > duration - fade_out { ((duration - t) / fade_out).max(0.0) } else { 1.0 };
        buf[i] = wet * env;
    }
    buf
}

/// D: Sparse short sine grains (5-20ms) at random low frequencies, each through reverb, pointillist
fn void_granular(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(6.0..12.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let room = rng.gen_range(0.92..0.98);
    let mut reverb = SchroederReverb::new(room, rng.gen_range(0.15..0.3), rng.gen_range(0.7..0.9), sr);

    // Pre-schedule grains
    let mut grains: Vec<(f32, f32, f32)> = Vec::new(); // (time, freq, dur)
    let mut gt = rng.gen_range(0.3..1.0);
    while gt < duration - 2.0 {
        let freq = rng.gen_range(30.0..150.0);
        let gdur = rng.gen_range(0.005..0.020);
        grains.push((gt, freq, gdur));
        gt += rng.gen_range(0.2..1.5);
    }
    let grain_vol = rng.gen_range(0.15..0.3);

    // Very quiet noise bed
    let mut lp_filter = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(80.0..150.0), rng.gen_range(0.2..0.4), sr);
    let bed_vol = rng.gen_range(0.02..0.05);

    let fade_in = rng.gen_range(1.0..2.0);
    let fade_out = rng.gen_range(1.5..3.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let bed = lp_filter.tick(noise) * bed_vol;

        let mut grain = 0.0_f32;
        for &(start, freq, gdur) in &grains {
            let dt = t - start;
            if dt >= 0.0 && dt < gdur {
                // Hanning-like grain envelope
                let frac = dt / gdur;
                let env = (frac * std::f32::consts::PI).sin();
                grain += synth::sine(freq * dt) * env * grain_vol;
            }
        }

        let dry = bed + grain;
        let wet = reverb.tick(dry);

        let env = if t < fade_in { t / fade_in } else if t > duration - fade_out { ((duration - t) / fade_out).max(0.0) } else { 1.0 };
        buf[i] = wet * env;
    }
    buf
}
