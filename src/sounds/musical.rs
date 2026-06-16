use super::SoundDef;
use crate::dsp::chorus::Chorus;
use crate::dsp::effects::{Bitcrusher, SoftClip};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::dsp::smooth::Smoother;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "arpeggio", category: "musical", description: "Chip-tune rapid arpeggio — random key each time", render: arpeggio },
    SoundDef { name: "chord", category: "musical", description: "Retro synth pad — detuned saw chord", render: chord },
    SoundDef { name: "bassline", category: "musical", description: "303-style acid bass sequence", render: bassline },
];

fn arpeggio(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // Pick a random root note (C3-C5 range) and chord type
    let roots: [f32; 12] = [130.81, 138.59, 146.83, 155.56, 164.81, 174.61, 185.0, 196.0, 207.65, 220.0, 233.08, 246.94];
    let root = roots[rng.gen_range(0..12)] * if rng.gen_range(0..2) == 0 { 2.0 } else { 1.0 };

    let chord_type = rng.gen_range(0..4);
    let intervals: &[f32] = match chord_type {
        0 => &[1.0, 1.189, 1.498, 2.0],   // minor
        1 => &[1.0, 1.26, 1.498, 2.0],     // major
        2 => &[1.0, 1.26, 1.498, 1.888],   // major 7
        _ => &[1.0, 1.189, 1.498, 1.782],  // minor 7
    };
    let notes: Vec<f32> = intervals.iter().map(|&i| root * i).collect();

    let arp_rate = rng.gen_range(6.0..15.0);
    let duty = rng.gen_range(0.15..0.5);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), notes[0], sr);
    let crush_bits = rng.gen_range(6..10);
    let mut crusher = Bitcrusher::new(crush_bits, 1);

    for i in 0..total {
        let t = i as f32 / sr;
        let note_idx = (t * arp_rate) as usize % notes.len();
        let note_phase = (t * arp_rate).fract();

        osc.set_freq(notes[note_idx]);
        let wave = osc.tick();

        let env = (1.0 - note_phase).powf(1.5) * 0.7 + 0.3;
        let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.3 {
            ((duration - t) / 0.3).max(0.0)
        } else { 1.0 };

        buf[i] = crusher.tick(wave * env * overall * 0.5);
    }

    buf
}

fn chord(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // Random root and chord type
    let root = rng.gen_range(100.0..200.0);
    let chord_type = rng.gen_range(0..3);
    let intervals: &[f32] = match chord_type {
        0 => &[1.0, 1.26, 1.498, 1.888],   // major 7
        1 => &[1.0, 1.189, 1.498, 1.782],   // minor 7
        _ => &[1.0, 1.335, 1.498, 2.0],     // sus4
    };

    let detune = rng.gen_range(0.3..1.0);
    let mut oscs: Vec<(Oscillator, Oscillator)> = intervals
        .iter()
        .map(|&i| {
            let f = root * i;
            (
                Oscillator::new(Waveform::Saw, f - detune, sr),
                Oscillator::new(Waveform::Saw, f + detune, sr),
            )
        })
        .collect();

    let init_cutoff = rng.gen_range(150.0..300.0);
    let max_cutoff = rng.gen_range(1500.0..3000.0);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, init_cutoff, rng.gen_range(0.1..0.3), sr);
    let chorus_rate = rng.gen_range(0.5..1.5);
    let mut chorus = Chorus::new(chorus_rate, rng.gen_range(2.0..5.0), rng.gen_range(5.0..12.0), rng.gen_range(0.2..0.4), 0.0, sr);
    let rise_time = rng.gen_range(0.5..1.5);
    let fade_time = rng.gen_range(0.5..1.0);

    for i in 0..total {
        let t = i as f32 / sr;

        let cutoff = init_cutoff + (max_cutoff - init_cutoff) * (t / rise_time).min(1.0).powf(0.7);
        filter.set_cutoff(cutoff);

        let mut sum = 0.0_f32;
        for (a, b) in &mut oscs {
            sum += (a.tick() + b.tick()) * 0.5;
        }
        sum /= intervals.len() as f32;

        let filtered = filter.tick(sum);
        let chorused = chorus.tick(filtered);

        let env = if t < rise_time {
            (t / rise_time).powf(0.5)
        } else if t > duration - fade_time {
            ((duration - t) / fade_time).max(0.0)
        } else {
            1.0
        };

        buf[i] = chorused * env * 0.6;
    }

    buf
}

fn bassline(sr: f32, seed: u64) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let bpm = rng.gen_range(115.0..145.0);
    let step_dur = 60.0 / bpm;
    let num_steps = rng.gen_range(4..8);

    // Random bass pattern from a scale
    let root = rng.gen_range(55.0..80.0);
    let scale = [1.0, 1.122, 1.189, 1.335, 1.498, 1.682, 1.782]; // minor scale ratios
    let pattern: Vec<f32> = (0..num_steps).map(|_| root * scale[rng.gen_range(0..scale.len())]).collect();
    let accents: Vec<bool> = (0..num_steps).map(|_| rng.gen_range(0..3) == 0).collect();
    let slides: Vec<bool> = (0..num_steps).map(|_| rng.gen_range(0..4) == 0).collect();

    let bars = rng.gen_range(2..4);
    let duration = step_dur * pattern.len() as f32 * bars as f32;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut osc = Oscillator::new(Waveform::Saw, pattern[0], sr);
    let res = rng.gen_range(0.5..0.85);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 300.0, res, sr);
    let slide_ms = rng.gen_range(20.0..50.0);
    let mut freq_smooth = Smoother::new(pattern[0], slide_ms, sr);
    let drive = rng.gen_range(1.5..4.0);
    let clip = SoftClip::new(drive);
    let base_cutoff = rng.gen_range(200.0..500.0);
    let accent_cutoff = rng.gen_range(2000.0..4000.0);
    let normal_cutoff = rng.gen_range(1000.0..2000.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let step_idx = ((t / step_dur) as usize) % pattern.len();
        let step_phase = (t / step_dur).fract();

        let target_freq = pattern[step_idx];
        let is_accent = accents[step_idx];
        let is_slide = slides[step_idx];

        if !is_slide { freq_smooth.snap(target_freq); } else { freq_smooth.set_target(target_freq); }

        let freq = freq_smooth.next();
        osc.set_freq(freq);

        let filter_env = if is_accent {
            (1.0 - step_phase * 2.5).max(0.0)
        } else {
            (1.0 - step_phase * 4.0).max(0.0) * 0.5
        };

        let max_cut = if is_accent { accent_cutoff } else { normal_cutoff };
        let cutoff = base_cutoff + (max_cut - base_cutoff) * filter_env;
        filter.set_cutoff(cutoff);

        let raw = osc.tick();
        let filtered = filter.tick(raw);
        let distorted = clip.tick(filtered);

        let amp = if step_phase < 0.01 { step_phase / 0.01 } else { (1.0 - step_phase * 0.8).max(0.2) };
        let gain = if is_accent { 0.6 } else { 0.4 };

        let overall = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = distorted * amp * gain * overall;
    }

    buf
}
