use super::SoundDef;
use crate::dsp::chorus::Chorus;
use crate::dsp::effects::{Bitcrusher, SoftClip};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::dsp::smooth::Smoother;

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "arpeggio", category: "musical", description: "Chip-tune C minor rapid arpeggio", render: arpeggio },
    SoundDef { name: "chord", category: "musical", description: "Retro synth pad — Cmaj7 detuned saw", render: chord },
    SoundDef { name: "bassline", category: "musical", description: "303-style acid bass sequence", render: bassline },
];

fn arpeggio(sr: f32) -> Vec<f32> {
    let duration = 2.5;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // C minor: C4, Eb4, G4, C5
    let notes: [f32; 4] = [261.63, 311.13, 392.0, 523.25];
    let arp_rate = 10.0; // notes per second

    let mut osc = Oscillator::new(Waveform::Pulse(0.25), 261.63, sr);
    let mut crusher = Bitcrusher::new(8, 1);

    for i in 0..total {
        let t = i as f32 / sr;
        let note_idx = (t * arp_rate) as usize % notes.len();
        let note_phase = (t * arp_rate).fract();

        osc.set_freq(notes[note_idx]);
        let wave = osc.tick();

        // Per-note percussive envelope
        let env = (1.0 - note_phase).powf(1.5) * 0.7 + 0.3;

        // Overall envelope
        let overall = if t < 0.05 { t / 0.05 } else if t > duration - 0.3 {
            ((duration - t) / 0.3).max(0.0)
        } else { 1.0 };

        buf[i] = crusher.tick(wave * env * overall * 0.5);
    }

    buf
}

fn chord(sr: f32) -> Vec<f32> {
    let duration = 4.0;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // Cmaj7: C3, E3, G3, B3 — each with 2 detuned saws
    let freqs: [f32; 4] = [130.81, 164.81, 196.0, 246.94];
    let detune = 0.5; // Hz

    let mut oscs: Vec<(Oscillator, Oscillator)> = freqs
        .iter()
        .map(|&f| {
            (
                Oscillator::new(Waveform::Saw, f - detune, sr),
                Oscillator::new(Waveform::Saw, f + detune, sr),
            )
        })
        .collect();

    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 200.0, 0.2, sr);
    let mut chorus = Chorus::new(0.8, 3.0, 8.0, 0.3, 0.0, sr);

    for i in 0..total {
        let t = i as f32 / sr;

        // Filter opens slowly
        let cutoff = 200.0 + 2000.0 * (t / 1.5).min(1.0).powf(0.7);
        filter.set_cutoff(cutoff);

        let mut sum = 0.0_f32;
        for (a, b) in &mut oscs {
            sum += (a.tick() + b.tick()) * 0.5;
        }
        sum /= freqs.len() as f32;

        let filtered = filter.tick(sum);
        let chorused = chorus.tick(filtered);

        let env = if t < 0.8 {
            (t / 0.8).powf(0.5)
        } else if t > duration - 0.8 {
            ((duration - t) / 0.8).max(0.0)
        } else {
            1.0
        };

        buf[i] = chorused * env * 0.6;
    }

    buf
}

fn bassline(sr: f32) -> Vec<f32> {
    // 303-acid: 4-step pattern at ~130 BPM
    let bpm = 130.0;
    let step_dur = 60.0 / bpm; // ~0.46s per step
    let pattern: [f32; 4] = [65.41, 65.41, 77.78, 98.0]; // C2, C2, Eb2, G2
    let accents: [bool; 4] = [true, false, true, false];
    let slides: [bool; 4] = [false, false, true, false];

    let bars = 2;
    let duration = step_dur * pattern.len() as f32 * bars as f32;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut osc = Oscillator::new(Waveform::Saw, 65.41, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, 300.0, 0.7, sr);
    let mut freq_smooth = Smoother::new(65.41, 30.0, sr);
    let clip = SoftClip::new(2.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let step_idx = ((t / step_dur) as usize) % pattern.len();
        let step_phase = (t / step_dur).fract();

        let target_freq = pattern[step_idx];
        let is_accent = accents[step_idx];
        let is_slide = slides[step_idx];

        if !is_slide {
            freq_smooth.snap(target_freq);
        } else {
            freq_smooth.set_target(target_freq);
        }

        let freq = freq_smooth.next();
        osc.set_freq(freq);

        // Filter envelope per step
        let filter_env = if is_accent {
            (1.0 - step_phase * 2.5).max(0.0)
        } else {
            (1.0 - step_phase * 4.0).max(0.0) * 0.5
        };

        let cutoff = 300.0 + 3000.0 * filter_env;
        filter.set_cutoff(cutoff);

        let raw = osc.tick();
        let filtered = filter.tick(raw);
        let distorted = clip.tick(filtered);

        // Amp envelope
        let amp = if step_phase < 0.01 { step_phase / 0.01 } else {
            (1.0 - step_phase * 0.8).max(0.2)
        };
        let gain = if is_accent { 0.6 } else { 0.4 };

        let overall = if t < 0.02 { t / 0.02 } else if t > duration - 0.1 { ((duration - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = distorted * amp * gain * overall;
    }

    buf
}
