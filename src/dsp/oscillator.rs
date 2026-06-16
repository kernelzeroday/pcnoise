use super::DspNode;
use rand::Rng;
use std::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[derive(Clone, Copy)]
pub enum Waveform {
    Sine,
    Square,
    Saw,
    Triangle,
    Pulse(f32),
    WhiteNoise,
}

pub struct Oscillator {
    pub phase: f32,
    pub freq: f32,
    pub sample_rate: f32,
    pub waveform: Waveform,
}

impl Oscillator {
    pub fn new(waveform: Waveform, freq: f32, sample_rate: f32) -> Self {
        Self { phase: 0.0, freq, sample_rate, waveform }
    }

    pub fn set_freq(&mut self, freq: f32) {
        self.freq = freq;
    }

    pub fn tick(&mut self) -> f32 {
        let sample = self.sample_at(self.phase);
        self.phase += self.freq / self.sample_rate;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
        }
        sample
    }

    pub fn tick_with_pm(&mut self, phase_mod: f32) -> f32 {
        let sample = self.sample_at(self.phase + phase_mod);
        self.phase += self.freq / self.sample_rate;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
        }
        sample
    }

    fn sample_at(&self, phase: f32) -> f32 {
        let p = phase.fract();
        let p = if p < 0.0 { p + 1.0 } else { p };
        match self.waveform {
            Waveform::Sine => (p * TAU).sin(),
            Waveform::Square => if p < 0.5 { 1.0 } else { -1.0 },
            Waveform::Saw => 2.0 * p - 1.0,
            Waveform::Triangle => {
                if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p }
            }
            Waveform::Pulse(duty) => if p < duty { 1.0 } else { -1.0 },
            Waveform::WhiteNoise => rand::thread_rng().gen_range(-1.0..1.0),
        }
    }
}

impl DspNode for Oscillator {
    fn process(&mut self, _input: f32) -> f32 {
        self.tick()
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }
}

pub struct Lfo {
    osc: Oscillator,
    pub min: f32,
    pub max: f32,
}

impl Lfo {
    pub fn new(waveform: Waveform, freq: f32, sample_rate: f32, min: f32, max: f32) -> Self {
        Self {
            osc: Oscillator::new(waveform, freq, sample_rate),
            min,
            max,
        }
    }

    pub fn set_freq(&mut self, freq: f32) {
        self.osc.set_freq(freq);
    }

    pub fn tick(&mut self) -> f32 {
        let raw = self.osc.tick();
        let normalized = (raw + 1.0) * 0.5;
        self.min + normalized * (self.max - self.min)
    }
}

impl DspNode for Lfo {
    fn process(&mut self, _input: f32) -> f32 {
        self.tick()
    }

    fn reset(&mut self) {
        self.osc.reset();
    }
}
