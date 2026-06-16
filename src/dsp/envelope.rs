use super::DspNode;

#[derive(Clone, Copy)]
pub enum EnvelopeShape {
    Adsr {
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
    },
    Percussive,
    Swell,
    Linear,
}

pub struct Envelope {
    shape: EnvelopeShape,
    duration: f32,
    sample_rate: f32,
    position: usize,
    active: bool,
}

impl Envelope {
    pub fn new(shape: EnvelopeShape, duration: f32, sample_rate: f32) -> Self {
        Self {
            shape,
            duration,
            sample_rate,
            position: 0,
            active: true,
        }
    }

    pub fn trigger(&mut self) {
        self.position = 0;
        self.active = true;
    }

    pub fn elapsed(&self) -> f32 {
        self.position as f32 / self.sample_rate
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn tick(&mut self) -> f32 {
        if !self.active {
            return 0.0;
        }
        let t = self.position as f32 / self.sample_rate;
        if t >= self.duration {
            self.active = false;
            return 0.0;
        }
        self.position += 1;
        self.value_at(t)
    }

    fn value_at(&self, t: f32) -> f32 {
        match self.shape {
            EnvelopeShape::Adsr { attack, decay, sustain, release } => {
                let release_start = self.duration - release;
                if t < attack {
                    t / attack
                } else if t < attack + decay {
                    let d = (t - attack) / decay;
                    1.0 - d * (1.0 - sustain)
                } else if t < release_start {
                    sustain
                } else if t < self.duration {
                    let r = (t - release_start) / release;
                    sustain * (1.0 - r)
                } else {
                    0.0
                }
            }
            EnvelopeShape::Percussive => {
                let x = t / self.duration;
                (1.0 - x) * (1.0 - x)
            }
            EnvelopeShape::Swell => {
                let x = t / self.duration;
                let rise = (x * 3.0).min(1.0);
                let fall = if x > 0.7 { 1.0 - (x - 0.7) / 0.3 } else { 1.0 };
                rise * fall
            }
            EnvelopeShape::Linear => {
                let x = t / self.duration;
                1.0 - x
            }
        }
    }
}

impl DspNode for Envelope {
    fn process(&mut self, input: f32) -> f32 {
        input * self.tick()
    }

    fn reset(&mut self) {
        self.position = 0;
        self.active = true;
    }
}
