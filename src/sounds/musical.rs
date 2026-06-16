use super::{split_seed, apply_reverb, SoundDef};
use crate::dsp::chorus::Chorus;
use crate::dsp::effects::{Bitcrusher, SoftClip};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::dsp::smooth::Smoother;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "arpeggio", category: "musical", description: "Chip-tune rapid arpeggio — random key and style", render: arpeggio },
    SoundDef { name: "chord", category: "musical", description: "Retro synth pad — random voicing and timbre", render: chord },
    SoundDef { name: "bassline", category: "musical", description: "Acid bass sequence — random pattern and character", render: bassline },
];

fn random_chord(rng: &mut StdRng) -> (f32, Vec<f32>) {
    let roots: [f32; 12] = [130.81, 138.59, 146.83, 155.56, 164.81, 174.61, 185.0, 196.0, 207.65, 220.0, 233.08, 246.94];
    let root = roots[rng.gen_range(0..12)] * if rng.gen_range(0..2) == 0 { 2.0 } else { 1.0 };
    let intervals: &[f32] = match rng.gen_range(0..5) {
        0 => &[1.0, 1.189, 1.498, 2.0],
        1 => &[1.0, 1.26, 1.498, 2.0],
        2 => &[1.0, 1.26, 1.498, 1.888],
        3 => &[1.0, 1.189, 1.498, 1.782],
        _ => &[1.0, 1.335, 1.498, 2.0],
    };
    let notes: Vec<f32> = intervals.iter().map(|&i| root * i).collect();
    (root, notes)
}

fn random_bass_pattern(rng: &mut StdRng) -> (Vec<f32>, Vec<bool>, Vec<bool>) {
    let root = rng.gen_range(55.0..80.0);
    let scale = [1.0, 1.122, 1.189, 1.335, 1.498, 1.682, 1.782];
    let n = rng.gen_range(4..8);
    let pattern: Vec<f32> = (0..n).map(|_| root * scale[rng.gen_range(0..scale.len())]).collect();
    let accents: Vec<bool> = (0..n).map(|_| rng.gen_range(0..3) == 0).collect();
    let slides: Vec<bool> = (0..n).map(|_| rng.gen_range(0..4) == 0).collect();
    (pattern, accents, slides)
}

// === ARPEGGIO ===

fn arpeggio(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => arp_pulse_chip(&mut rng, sr),
        1 => arp_triangle(&mut rng, sr),
        2 => arp_fm(&mut rng, sr),
        _ => arp_saw_filter(&mut rng, sr),
    }
}

fn arp_pulse_chip(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let rate = rng.gen_range(6.0..15.0);
    let duty = rng.gen_range(0.12..0.5);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), notes[0], sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(5..9), 1);

    for i in 0..total {
        let t = i as f32 / sr;
        let idx = (t * rate) as usize % notes.len();
        osc.set_freq(notes[idx]);
        let note_phase = (t * rate).fract();
        let env = (1.0 - note_phase).powf(1.5) * 0.7 + 0.3;
        let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(osc.tick() * env * overall * 0.5);
    }
    buf
}

fn arp_triangle(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(1.5..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let rate = rng.gen_range(6.0..12.0);
    let mut osc = Oscillator::new(Waveform::Triangle, notes[0], sr);
    let mut smoother = Smoother::new(notes[0], rng.gen_range(5.0..20.0), sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(6..10), 1);

    for i in 0..total {
        let t = i as f32 / sr;
        let idx = (t * rate) as usize % notes.len();
        smoother.set_target(notes[idx]);
        osc.set_freq(smoother.next());
        let note_phase = (t * rate).fract();
        let env = (1.0 - note_phase).powf(1.0) * 0.6 + 0.4;
        let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(osc.tick() * env * overall * 0.5);
    }
    buf
}

fn arp_fm(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let rate = rng.gen_range(5.0..10.0);
    let ratio = rng.gen_range(1.5..3.5);
    let index = rng.gen_range(0.5..2.0);
    let mut fm = FmPair::new(notes[0], notes[0] * ratio, index, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let idx = (t * rate) as usize % notes.len();
        let note_phase = (t * rate).fract();
        fm.set_carrier_freq(notes[idx]);
        fm.set_mod_freq(notes[idx] * ratio);
        fm.set_mod_index(index * (1.0 - note_phase * 0.7));
        let env = (1.0 - note_phase).powf(0.8) * 0.6 + 0.4;
        let overall = if t < 0.1 { t / 0.1 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = fm.tick() * env * overall * 0.5;
    }
    apply_reverb(&mut buf, rng, sr);
    buf
}

fn arp_saw_filter(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..3.5);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let rate = rng.gen_range(6.0..12.0);
    let mut osc = Oscillator::new(Waveform::Saw, notes[0], sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 800.0, rng.gen_range(0.2..0.5), sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let idx = (t * rate) as usize % notes.len();
        osc.set_freq(notes[idx]);
        let note_phase = (t * rate).fract();
        let cutoff = 400.0 + 3000.0 * (1.0 - note_phase).powf(0.5);
        filter.set_cutoff(cutoff);
        let env = (1.0 - note_phase * 0.6).max(0.3);
        let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = filter.tick(osc.tick()) * env * overall * 0.5;
    }
    buf
}

// === CHORD ===

fn chord(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => chord_detuned_saw(&mut rng, sr),
        1 => chord_fm_pad(&mut rng, sr),
        2 => chord_pwm_pad(&mut rng, sr),
        _ => chord_additive_organ(&mut rng, sr),
    }
}

fn chord_detuned_saw(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let detune = rng.gen_range(0.3..1.0);
    let mut oscs: Vec<(Oscillator, Oscillator)> = notes.iter()
        .map(|&f| (Oscillator::new(Waveform::Saw, f - detune, sr), Oscillator::new(Waveform::Saw, f + detune, sr)))
        .collect();
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 200.0, rng.gen_range(0.1..0.3), sr);
    let mut chorus = Chorus::new(rng.gen_range(0.5..1.5), rng.gen_range(2.0..5.0), rng.gen_range(5.0..12.0), rng.gen_range(0.2..0.4), 0.0, sr);
    let rise = rng.gen_range(0.5..1.5);
    let max_cut = rng.gen_range(1500.0..3000.0);

    for i in 0..total {
        let t = i as f32 / sr;
        filter.set_cutoff(200.0 + (max_cut - 200.0) * (t / rise).min(1.0).powf(0.7));
        let mut sum = 0.0_f32;
        for (a, b) in &mut oscs { sum += (a.tick() + b.tick()) * 0.5; }
        sum /= notes.len() as f32;
        let env = if t < rise { (t / rise).powf(0.5) } else if t > duration - 0.8 { ((duration - t) / 0.8).max(0.0) } else { 1.0 };
        buf[i] = chorus.tick(filter.tick(sum)) * env * 0.6;
    }
    buf
}

fn chord_fm_pad(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let ratio = rng.gen_range(1.0..3.0);
    let base_idx = rng.gen_range(0.3..1.5);
    let mut fms: Vec<FmPair> = notes.iter().map(|&f| FmPair::new(f, f * ratio, base_idx, sr)).collect();
    let lfo_rate = rng.gen_range(0.2..0.8);
    let rise = rng.gen_range(0.8..2.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let lfo = (t * lfo_rate * std::f32::consts::TAU).sin() * 0.3 + 0.7;
        let mut sum = 0.0_f32;
        for fm in &mut fms { fm.set_mod_index(base_idx * lfo); sum += fm.tick(); }
        sum /= notes.len() as f32;
        let env = if t < rise { (t / rise).powf(0.7) } else if t > duration - 1.0 { ((duration - t) / 1.0).max(0.0) } else { 1.0 };
        buf[i] = sum * env * 0.5;
    }
    apply_reverb(&mut buf, rng, sr);
    buf
}

fn chord_pwm_pad(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let lfo_rate = rng.gen_range(0.3..1.2);
    let mut phases: Vec<f32> = notes.iter().map(|_| 0.0_f32).collect();
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 300.0, rng.gen_range(0.1..0.3), sr);
    let max_cut = rng.gen_range(1200.0..2500.0);
    let rise = rng.gen_range(0.8..1.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let duty = 0.3 + 0.2 * (t * lfo_rate * std::f32::consts::TAU).sin();
        let mut sum = 0.0_f32;
        for (j, &freq) in notes.iter().enumerate() {
            phases[j] += freq / sr;
            let p = phases[j].fract();
            sum += if p < duty { 1.0 } else { -1.0 };
        }
        sum /= notes.len() as f32;
        filter.set_cutoff(300.0 + (max_cut - 300.0) * (t / rise).min(1.0));
        let env = if t < rise { (t / rise).powf(0.5) } else if t > duration - 0.8 { ((duration - t) / 0.8).max(0.0) } else { 1.0 };
        buf[i] = filter.tick(sum) * env * 0.5;
    }
    buf
}

fn chord_additive_organ(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..5.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let (_, notes) = random_chord(rng);
    let harmonics: [f32; 4] = [1.0, 2.0, 3.0, 8.0];
    let gains: [f32; 4] = [0.5, rng.gen_range(0.2..0.4), rng.gen_range(0.1..0.3), rng.gen_range(0.05..0.15)];

    let mut oscs: Vec<Vec<Oscillator>> = notes.iter()
        .map(|&f| harmonics.iter().map(|&h| Oscillator::new(Waveform::Sine, f * h, sr)).collect())
        .collect();
    let mut chorus = Chorus::new(rng.gen_range(0.5..1.0), rng.gen_range(1.0..3.0), rng.gen_range(5.0..10.0), 0.2, 0.0, sr);
    let rise = rng.gen_range(0.3..0.8);

    for i in 0..total {
        let t = i as f32 / sr;
        let mut sum = 0.0_f32;
        for note_oscs in &mut oscs {
            for (h, osc) in note_oscs.iter_mut().enumerate() {
                sum += osc.tick() * gains[h];
            }
        }
        sum /= notes.len() as f32;
        let env = if t < rise { (t / rise).powf(0.5) } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = chorus.tick(sum) * env * 0.4;
    }
    buf
}

// === BASSLINE ===

fn bassline(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => bass_filtered_saw(&mut rng, sr),
        1 => bass_square_sub(&mut rng, sr),
        2 => bass_fm(&mut rng, sr),
        _ => bass_pwm(&mut rng, sr),
    }
}

fn bass_step_loop(rng: &mut StdRng, sr: f32, pattern: &[f32], accents: &[bool], slides: &[bool], bars: usize, bpm: f32,
    mut tick_fn: impl FnMut(f32, f32, bool, bool, f32) -> f32) -> Vec<f32>
{
    let step_dur = 60.0 / bpm;
    let duration = step_dur * pattern.len() as f32 * bars as f32;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut smoother = Smoother::new(pattern[0], rng.gen_range(20.0..50.0), sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let step_idx = ((t / step_dur) as usize) % pattern.len();
        let step_phase = (t / step_dur).fract();
        let is_slide = slides[step_idx];
        if !is_slide { smoother.snap(pattern[step_idx]); } else { smoother.set_target(pattern[step_idx]); }
        let freq = smoother.next();
        let amp = if step_phase < 0.01 { step_phase / 0.01 } else { (1.0 - step_phase * 0.8).max(0.2) };
        let overall = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = tick_fn(freq, step_phase, accents[step_idx], is_slide, sr) * amp * overall;
    }
    buf
}

fn bass_filtered_saw(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let (pattern, accents, slides) = random_bass_pattern(rng);
    let bpm = rng.gen_range(115.0..145.0);
    let bars = rng.gen_range(2..4);
    let res = rng.gen_range(0.5..0.85);
    let base_cut = rng.gen_range(200.0..500.0);
    let accent_cut = rng.gen_range(2000.0..4000.0);
    let normal_cut = rng.gen_range(1000.0..2000.0);
    let drive = rng.gen_range(1.5..4.0);
    let mut osc = Oscillator::new(Waveform::Saw, pattern[0], sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, base_cut, res, sr);
    let clip = SoftClip::new(drive);

    bass_step_loop(rng, sr, &pattern, &accents, &slides, bars, bpm, |freq, phase, accent, _, _sr| {
        osc.set_freq(freq);
        let fenv = if accent { (1.0 - phase * 2.5).max(0.0) } else { (1.0 - phase * 4.0).max(0.0) * 0.5 };
        let max = if accent { accent_cut } else { normal_cut };
        filter.set_cutoff(base_cut + (max - base_cut) * fenv);
        let gain = if accent { 0.6 } else { 0.4 };
        clip.tick(filter.tick(osc.tick())) * gain
    })
}

fn bass_square_sub(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let (pattern, accents, slides) = random_bass_pattern(rng);
    let bpm = rng.gen_range(115.0..145.0);
    let bars = rng.gen_range(2..4);
    let mut osc = Oscillator::new(Waveform::Square, pattern[0], sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 400.0, rng.gen_range(0.2..0.5), sr);
    let clip = SoftClip::new(rng.gen_range(3.0..6.0));

    bass_step_loop(rng, sr, &pattern, &accents, &slides, bars, bpm, |freq, phase, accent, _, _sr| {
        osc.set_freq(freq);
        let fenv = (1.0 - phase * 3.0).max(0.0);
        let cut = 300.0 + 1200.0 * fenv;
        filter.set_cutoff(cut);
        let gain = if accent { 0.6 } else { 0.35 };
        clip.tick(filter.tick(osc.tick())) * gain
    })
}

fn bass_fm(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let (pattern, accents, slides) = random_bass_pattern(rng);
    let bpm = rng.gen_range(115.0..145.0);
    let bars = rng.gen_range(2..4);
    let ratio = rng.gen_range(1.0..3.0);
    let max_idx = rng.gen_range(2.0..5.0);
    let mut fm = FmPair::new(pattern[0], pattern[0] * ratio, 0.0, sr);

    bass_step_loop(rng, sr, &pattern, &accents, &slides, bars, bpm, |freq, phase, accent, _, _sr| {
        fm.set_carrier_freq(freq);
        fm.set_mod_freq(freq * ratio);
        let idx = if accent { max_idx * (1.0 - phase * 2.0).max(0.0) } else { max_idx * 0.3 * (1.0 - phase * 3.0).max(0.0) };
        fm.set_mod_index(idx);
        let gain = if accent { 0.5 } else { 0.35 };
        fm.tick() * gain
    })
}

fn bass_pwm(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let (pattern, accents, slides) = random_bass_pattern(rng);
    let bpm = rng.gen_range(115.0..145.0);
    let bars = rng.gen_range(2..4);
    let mut phase_acc = 0.0_f32;
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 500.0, rng.gen_range(0.2..0.4), sr);

    bass_step_loop(rng, sr, &pattern, &accents, &slides, bars, bpm, |freq, step_phase, accent, _, sr| {
        phase_acc += freq / sr;
        let duty = if accent { 0.15 + 0.35 * (1.0 - step_phase * 2.0).max(0.0) } else { 0.35 };
        let wave = if phase_acc.fract() < duty { 1.0 } else { -1.0 };
        let cut = 400.0 + 1500.0 * (1.0 - step_phase * 2.5).max(0.0);
        filter.set_cutoff(cut);
        let gain = if accent { 0.5 } else { 0.35 };
        filter.tick(wave) * gain
    })
}
