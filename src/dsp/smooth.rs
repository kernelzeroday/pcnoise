pub struct Smoother {
    current: f32,
    target: f32,
    coeff: f32,
}

impl Smoother {
    pub fn new(initial: f32, smoothing_ms: f32, sample_rate: f32) -> Self {
        let coeff = if smoothing_ms > 0.0 {
            1.0 - (-std::f32::consts::TAU / (smoothing_ms * 0.001 * sample_rate)).exp()
        } else {
            1.0
        };
        Self {
            current: initial,
            target: initial,
            coeff,
        }
    }

    pub fn set_target(&mut self, value: f32) {
        self.target = value;
    }

    pub fn next(&mut self) -> f32 {
        self.current += self.coeff * (self.target - self.current);
        self.current
    }

    pub fn current(&self) -> f32 {
        self.current
    }

    pub fn snap(&mut self, value: f32) {
        self.current = value;
        self.target = value;
    }
}
