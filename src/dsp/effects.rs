use super::DspNode;
use super::filter::OnePoleFilter;

pub struct DelayLine {
    buffer: Vec<f32>,
    write_pos: usize,
}

impl DelayLine {
    pub fn new(max_samples: usize) -> Self {
        Self {
            buffer: vec![0.0; max_samples],
            write_pos: 0,
        }
    }

    pub fn from_seconds(max_seconds: f32, sample_rate: f32) -> Self {
        Self::new((max_seconds * sample_rate) as usize + 1)
    }

    pub fn write(&mut self, sample: f32) {
        self.buffer[self.write_pos] = sample;
        self.write_pos = (self.write_pos + 1) % self.buffer.len();
    }

    pub fn read_at(&self, delay_samples: usize) -> f32 {
        let n = self.buffer.len();
        let idx = (self.write_pos + n - delay_samples.min(n)) % n;
        self.buffer[idx]
    }

    pub fn read_interpolated(&self, delay_samples: f32) -> f32 {
        let int_part = delay_samples as usize;
        let frac = delay_samples - int_part as f32;
        let a = self.read_at(int_part);
        let b = self.read_at(int_part + 1);
        a + (b - a) * frac
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.write_pos = 0;
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }
}

pub struct FeedbackDelay {
    delay: DelayLine,
    delay_samples: usize,
    feedback: f32,
    mix: f32,
    damping: OnePoleFilter,
}

impl FeedbackDelay {
    pub fn new(delay_secs: f32, feedback: f32, mix: f32, damping_freq: f32, sample_rate: f32) -> Self {
        let delay_samples = (delay_secs * sample_rate) as usize;
        Self {
            delay: DelayLine::new(delay_samples + 1),
            delay_samples,
            feedback: feedback.clamp(0.0, 0.95),
            mix,
            damping: OnePoleFilter::new(damping_freq, sample_rate),
        }
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        let delayed = self.delay.read_at(self.delay_samples);
        let damped = self.damping.tick(delayed);
        self.delay.write(input + damped * self.feedback);
        input * (1.0 - self.mix) + delayed * self.mix
    }
}

impl DspNode for FeedbackDelay {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        self.delay.clear();
        self.damping.reset();
    }
}

struct CombFilter {
    delay: DelayLine,
    delay_samples: usize,
    feedback: f32,
    damp1: f32,
    damp2: f32,
    filter_store: f32,
}

impl CombFilter {
    fn new(delay_samples: usize, feedback: f32, damping: f32) -> Self {
        Self {
            delay: DelayLine::new(delay_samples + 1),
            delay_samples,
            feedback,
            damp1: damping,
            damp2: 1.0 - damping,
            filter_store: 0.0,
        }
    }

    fn tick(&mut self, input: f32) -> f32 {
        let output = self.delay.read_at(self.delay_samples);
        self.filter_store = output * self.damp2 + self.filter_store * self.damp1;
        self.delay.write(input + self.filter_store * self.feedback);
        output
    }
}

struct AllpassFilter {
    delay: DelayLine,
    delay_samples: usize,
    feedback: f32,
}

impl AllpassFilter {
    fn new(delay_samples: usize, feedback: f32) -> Self {
        Self {
            delay: DelayLine::new(delay_samples + 1),
            delay_samples,
            feedback,
        }
    }

    fn tick(&mut self, input: f32) -> f32 {
        let delayed = self.delay.read_at(self.delay_samples);
        let output = -input + delayed;
        self.delay.write(input + delayed * self.feedback);
        output
    }
}

pub struct SchroederReverb {
    combs: Vec<CombFilter>,
    allpasses: Vec<AllpassFilter>,
    mix: f32,
}

impl SchroederReverb {
    pub fn new(room_size: f32, damping: f32, mix: f32, sample_rate: f32) -> Self {
        let scale = sample_rate / 44100.0;
        let room = room_size.clamp(0.0, 1.0);
        let feedback = 0.7 + room * 0.28;

        let comb_lengths: [usize; 4] = [
            (1116.0 * scale) as usize,
            (1188.0 * scale) as usize,
            (1277.0 * scale) as usize,
            (1356.0 * scale) as usize,
        ];

        let allpass_lengths: [usize; 2] = [
            (556.0 * scale) as usize,
            (441.0 * scale) as usize,
        ];

        let combs = comb_lengths
            .iter()
            .map(|&len| CombFilter::new(len, feedback, damping))
            .collect();

        let allpasses = allpass_lengths
            .iter()
            .map(|&len| AllpassFilter::new(len, 0.5))
            .collect();

        Self { combs, allpasses, mix }
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        let mut comb_sum = 0.0;
        for comb in &mut self.combs {
            comb_sum += comb.tick(input);
        }
        comb_sum /= self.combs.len() as f32;

        let mut output = comb_sum;
        for ap in &mut self.allpasses {
            output = ap.tick(output);
        }

        input * (1.0 - self.mix) + output * self.mix
    }
}

impl DspNode for SchroederReverb {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        for comb in &mut self.combs {
            comb.delay.clear();
            comb.filter_store = 0.0;
        }
        for ap in &mut self.allpasses {
            ap.delay.clear();
        }
    }
}

pub struct SoftClip {
    pub drive: f32,
}

impl SoftClip {
    pub fn new(drive: f32) -> Self {
        Self { drive }
    }

    pub fn tick(&self, input: f32) -> f32 {
        (input * self.drive).tanh()
    }
}

impl DspNode for SoftClip {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {}
}

pub struct Bitcrusher {
    bits: u32,
    rate_reduction: u32,
    counter: u32,
    held_sample: f32,
}

impl Bitcrusher {
    pub fn new(bits: u32, rate_reduction: u32) -> Self {
        Self {
            bits,
            rate_reduction: rate_reduction.max(1),
            counter: 0,
            held_sample: 0.0,
        }
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        self.counter += 1;
        if self.counter >= self.rate_reduction {
            self.counter = 0;
            let levels = (1 << self.bits) as f32;
            self.held_sample = (input * levels).round() / levels;
        }
        self.held_sample
    }
}

impl DspNode for Bitcrusher {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        self.counter = 0;
        self.held_sample = 0.0;
    }
}

pub struct RingModulator {
    osc: super::oscillator::Oscillator,
}

impl RingModulator {
    pub fn new(freq: f32, sample_rate: f32) -> Self {
        Self {
            osc: super::oscillator::Oscillator::new(
                super::oscillator::Waveform::Sine,
                freq,
                sample_rate,
            ),
        }
    }

    pub fn set_freq(&mut self, freq: f32) {
        self.osc.set_freq(freq);
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        input * self.osc.tick()
    }
}

impl DspNode for RingModulator {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        self.osc.reset();
    }
}
