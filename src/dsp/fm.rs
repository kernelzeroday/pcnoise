use super::oscillator::{Oscillator, Waveform};

pub struct FmOperator {
    osc: Oscillator,
}

impl FmOperator {
    pub fn new(freq: f32, sample_rate: f32) -> Self {
        Self {
            osc: Oscillator::new(Waveform::Sine, freq, sample_rate),
        }
    }

    pub fn set_freq(&mut self, freq: f32) {
        self.osc.set_freq(freq);
    }

    pub fn tick(&mut self, mod_input: f32) -> f32 {
        self.osc.tick_with_pm(mod_input)
    }
}

pub struct FmPair {
    pub carrier: FmOperator,
    pub modulator: FmOperator,
    pub mod_index: f32,
}

impl FmPair {
    pub fn new(
        carrier_freq: f32,
        mod_freq: f32,
        mod_index: f32,
        sample_rate: f32,
    ) -> Self {
        Self {
            carrier: FmOperator::new(carrier_freq, sample_rate),
            modulator: FmOperator::new(mod_freq, sample_rate),
            mod_index,
        }
    }

    pub fn tick(&mut self) -> f32 {
        let mod_out = self.modulator.tick(0.0) * self.mod_index;
        self.carrier.tick(mod_out)
    }

    pub fn set_carrier_freq(&mut self, freq: f32) {
        self.carrier.set_freq(freq);
    }

    pub fn set_mod_freq(&mut self, freq: f32) {
        self.modulator.set_freq(freq);
    }

    pub fn set_mod_index(&mut self, index: f32) {
        self.mod_index = index;
    }
}
