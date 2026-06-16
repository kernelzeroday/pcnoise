use super::DspNode;
use super::effects::DelayLine;
use super::oscillator::{Lfo, Waveform};

pub struct Chorus {
    delay: DelayLine,
    lfo: Lfo,
    base_delay_samples: f32,
    depth_samples: f32,
    mix: f32,
    feedback: f32,
    last_output: f32,
}

impl Chorus {
    pub fn new(
        rate_hz: f32,
        depth_ms: f32,
        base_delay_ms: f32,
        mix: f32,
        feedback: f32,
        sample_rate: f32,
    ) -> Self {
        let max_delay_ms = base_delay_ms + depth_ms + 1.0;
        let max_samples = (max_delay_ms * sample_rate / 1000.0) as usize + 2;
        Self {
            delay: DelayLine::new(max_samples),
            lfo: Lfo::new(Waveform::Triangle, rate_hz, sample_rate, 0.0, 1.0),
            base_delay_samples: base_delay_ms * sample_rate / 1000.0,
            depth_samples: depth_ms * sample_rate / 1000.0,
            mix,
            feedback: feedback.clamp(-0.95, 0.95),
            last_output: 0.0,
        }
    }

    pub fn flanger(rate_hz: f32, depth_ms: f32, feedback: f32, sample_rate: f32) -> Self {
        Self::new(rate_hz, depth_ms, 2.0, 0.5, feedback, sample_rate)
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        let lfo_val = self.lfo.tick();
        let delay_time = self.base_delay_samples + lfo_val * self.depth_samples;

        self.delay.write(input + self.last_output * self.feedback);
        let delayed = self.delay.read_interpolated(delay_time);
        self.last_output = delayed;

        input * (1.0 - self.mix) + delayed * self.mix
    }
}

impl DspNode for Chorus {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        self.delay.clear();
        self.lfo.reset();
        self.last_output = 0.0;
    }
}
