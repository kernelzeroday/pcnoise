#[allow(dead_code)]
pub struct AudioBuffer {
    pub samples: Vec<f32>,
    pub sample_rate: f32,
}

#[allow(dead_code)]
impl AudioBuffer {
    pub fn new(sample_rate: f32) -> Self {
        Self { samples: Vec::new(), sample_rate }
    }

    pub fn from_samples(samples: Vec<f32>, sample_rate: f32) -> Self {
        Self { samples, sample_rate }
    }

    pub fn duration_secs(&self) -> f32 {
        self.samples.len() as f32 / self.sample_rate
    }

    pub fn mix_into(&mut self, other: &[f32], offset_samples: usize, gain: f32) {
        let needed = offset_samples + other.len();
        if needed > self.samples.len() {
            self.samples.resize(needed, 0.0);
        }
        for (i, &s) in other.iter().enumerate() {
            self.samples[offset_samples + i] += s * gain;
        }
    }

    pub fn pad_to(&mut self, length: usize) {
        if length > self.samples.len() {
            self.samples.resize(length, 0.0);
        }
    }

    pub fn normalize(&mut self) {
        let peak = self.samples.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
        if peak > 0.0 && peak > 1.0 {
            let scale = 0.95 / peak;
            for s in &mut self.samples {
                *s *= scale;
            }
        }
    }

    pub fn apply_gain(&mut self, gain: f32) {
        for s in &mut self.samples {
            *s *= gain;
        }
    }
}

pub fn pitch_shift(samples: &[f32], factor: f32) -> Vec<f32> {
    if (factor - 1.0).abs() < 0.001 {
        return samples.to_vec();
    }
    let out_len = (samples.len() as f32 / factor) as usize;
    let mut output = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f32 * factor;
        let idx = src_pos as usize;
        let frac = src_pos - idx as f32;
        let a = samples.get(idx).copied().unwrap_or(0.0);
        let b = samples.get(idx + 1).copied().unwrap_or(a);
        output.push(a + (b - a) * frac);
    }
    output
}
