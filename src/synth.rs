#![allow(dead_code)]

use rand::Rng;
use std::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

pub struct SynthParams {
    pub sample_rate: f32,
}

pub fn sine(phase: f32) -> f32 {
    (phase * TAU).sin()
}

pub fn square(phase: f32) -> f32 {
    if phase.fract() < 0.5 { 1.0 } else { -1.0 }
}

pub fn saw(phase: f32) -> f32 {
    2.0 * phase.fract() - 1.0
}

pub fn triangle(phase: f32) -> f32 {
    let t = phase.fract();
    if t < 0.5 { 4.0 * t - 1.0 } else { 3.0 - 4.0 * t }
}

pub fn white_noise() -> f32 {
    rand::thread_rng().gen_range(-1.0..1.0)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn freq_to_phase_inc(freq: f32, sample_rate: f32) -> f32 {
    freq / sample_rate
}

pub fn env_adsr(t: f32, duration: f32, attack: f32, decay: f32, sustain: f32, release: f32) -> f32 {
    let release_start = duration - release;
    if t < attack {
        t / attack
    } else if t < attack + decay {
        let d = (t - attack) / decay;
        1.0 - d * (1.0 - sustain)
    } else if t < release_start {
        sustain
    } else if t < duration {
        let r = (t - release_start) / release;
        sustain * (1.0 - r)
    } else {
        0.0
    }
}

pub fn env_percussive(t: f32, duration: f32) -> f32 {
    let x = t / duration;
    if x >= 1.0 { return 0.0; }
    (1.0 - x) * (1.0 - x)
}

pub fn env_swell(t: f32, duration: f32) -> f32 {
    let x = t / duration;
    if x >= 1.0 { return 0.0; }
    let rise = (x * 3.0).min(1.0);
    let fall = if x > 0.7 { 1.0 - (x - 0.7) / 0.3 } else { 1.0 };
    rise * fall
}

pub fn bitcrush(sample: f32, bits: u32) -> f32 {
    let levels = (1 << bits) as f32;
    (sample * levels).round() / levels
}

pub fn ring_mod(a: f32, b: f32) -> f32 {
    a * b
}

pub struct Oscillator {
    pub phase: f32,
    pub freq: f32,
    pub sample_rate: f32,
}

impl Oscillator {
    pub fn new(freq: f32, sample_rate: f32) -> Self {
        Self { phase: 0.0, freq, sample_rate }
    }

    pub fn tick(&mut self) -> f32 {
        let p = self.phase;
        self.phase += self.freq / self.sample_rate;
        p
    }

    pub fn set_freq(&mut self, freq: f32) {
        self.freq = freq;
    }
}

pub struct Sweep {
    pub start_freq: f32,
    pub end_freq: f32,
    pub duration: f32,
    pub logarithmic: bool,
}

impl Sweep {
    pub fn freq_at(&self, t: f32) -> f32 {
        let frac = (t / self.duration).clamp(0.0, 1.0);
        if self.logarithmic {
            self.start_freq * (self.end_freq / self.start_freq).powf(frac)
        } else {
            lerp(self.start_freq, self.end_freq, frac)
        }
    }
}

pub struct ResonantFilter {
    y1: f32,
    y2: f32,
}

impl ResonantFilter {
    pub fn new() -> Self {
        Self { y1: 0.0, y2: 0.0 }
    }

    pub fn process(&mut self, input: f32, cutoff: f32, resonance: f32, sample_rate: f32) -> f32 {
        let f = (cutoff / sample_rate).clamp(0.0, 0.49);
        let fb = resonance + resonance / (1.0 - f);
        let out = input + fb * (self.y1 - input);
        let lp = out * f + self.y1;
        self.y1 = lp;
        let lp2 = lp * f + self.y2;
        self.y2 = lp2;
        lp2
    }
}
