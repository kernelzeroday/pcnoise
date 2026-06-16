use super::DspNode;

#[derive(Clone, Copy)]
pub enum FilterMode {
    Lowpass,
    Highpass,
    Bandpass,
}

pub struct StateVariableFilter {
    mode: FilterMode,
    cutoff: f32,
    resonance: f32,
    sample_rate: f32,
    ic1eq: f32,
    ic2eq: f32,
}

impl StateVariableFilter {
    pub fn new(mode: FilterMode, cutoff: f32, resonance: f32, sample_rate: f32) -> Self {
        Self {
            mode,
            cutoff,
            resonance,
            sample_rate,
            ic1eq: 0.0,
            ic2eq: 0.0,
        }
    }

    pub fn set_cutoff(&mut self, cutoff: f32) {
        self.cutoff = cutoff;
    }

    pub fn set_resonance(&mut self, resonance: f32) {
        self.resonance = resonance;
    }

    pub fn set_mode(&mut self, mode: FilterMode) {
        self.mode = mode;
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        // Zavalishin's improved SVF (linear trapezoidal integration)
        let g = (std::f32::consts::PI * self.cutoff / self.sample_rate).tan();
        let k = 2.0 - 2.0 * self.resonance.clamp(0.0, 0.99);

        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;

        let v3 = input - self.ic2eq;
        let v1 = a1 * self.ic1eq + a2 * v3;
        let v2 = self.ic2eq + a2 * self.ic1eq + a3 * v3;

        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;

        match self.mode {
            FilterMode::Lowpass => v2,
            FilterMode::Highpass => input - k * v1 - v2,
            FilterMode::Bandpass => v1,
        }
    }

    pub fn tick_multi(&mut self, input: f32) -> (f32, f32, f32) {
        let g = (std::f32::consts::PI * self.cutoff / self.sample_rate).tan();
        let k = 2.0 - 2.0 * self.resonance.clamp(0.0, 0.99);

        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;

        let v3 = input - self.ic2eq;
        let v1 = a1 * self.ic1eq + a2 * v3;
        let v2 = self.ic2eq + a2 * self.ic1eq + a3 * v3;

        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;

        let lp = v2;
        let bp = v1;
        let hp = input - k * v1 - v2;
        (lp, bp, hp)
    }
}

impl DspNode for StateVariableFilter {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        self.ic1eq = 0.0;
        self.ic2eq = 0.0;
    }
}

pub struct OnePoleFilter {
    coeff: f32,
    y1: f32,
}

impl OnePoleFilter {
    pub fn new(cutoff: f32, sample_rate: f32) -> Self {
        let coeff = 1.0 - (-std::f32::consts::TAU * cutoff / sample_rate).exp();
        Self { coeff, y1: 0.0 }
    }

    pub fn set_cutoff(&mut self, cutoff: f32, sample_rate: f32) {
        self.coeff = 1.0 - (-std::f32::consts::TAU * cutoff / sample_rate).exp();
    }

    pub fn tick(&mut self, input: f32) -> f32 {
        self.y1 += self.coeff * (input - self.y1);
        self.y1
    }
}

impl DspNode for OnePoleFilter {
    fn process(&mut self, input: f32) -> f32 {
        self.tick(input)
    }

    fn reset(&mut self) {
        self.y1 = 0.0;
    }
}
