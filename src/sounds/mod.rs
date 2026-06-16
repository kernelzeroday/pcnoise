pub mod ambient;
pub mod boot;
pub mod classic;
pub mod musical;
pub mod scifi;

use crate::dsp::effects::{Bitcrusher, FeedbackDelay, SchroederReverb};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use rand::rngs::StdRng;
use rand::Rng;

pub struct SoundDef {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub render: fn(f32, u64) -> Vec<f32>,
}

pub fn split_seed(seed: u64) -> (u32, u64) {
    let archetype = (seed & 0xFF) as u32;
    let param_seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (archetype, param_seed)
}

pub fn registry() -> Vec<&'static SoundDef> {
    let mut all: Vec<&'static SoundDef> = Vec::new();
    all.extend(classic::SOUNDS.iter());
    all.extend(boot::SOUNDS.iter());
    all.extend(scifi::SOUNDS.iter());
    all.extend(ambient::SOUNDS.iter());
    all.extend(musical::SOUNDS.iter());
    all
}

pub fn render_sound(name: &str, sample_rate: f32, seed: Option<u64>) -> Vec<f32> {
    let seed = seed.unwrap_or_else(|| {
        use rand::Rng;
        rand::thread_rng().r#gen()
    });
    for def in registry() {
        if def.name == name {
            return (def.render)(sample_rate, seed);
        }
    }
    vec![]
}

pub fn list_sounds() -> Vec<(&'static str, &'static str, &'static str)> {
    registry()
        .iter()
        .map(|d| (d.name, d.category, d.description))
        .collect()
}

// --- Shared archetype helpers ---

pub fn render_tone(rng: &mut StdRng, sr: f32, freq: f32, dur: f32, waveform: Waveform) -> Vec<f32> {
    let total = (sr * dur) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(waveform, freq, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / dur).max(0.0).powf(0.7) };
        buf[i] = osc.tick() * env * 0.7;
    }
    buf
}

pub fn render_fm_tone(rng: &mut StdRng, sr: f32, carrier: f32, ratio: f32, index: f32, dur: f32) -> Vec<f32> {
    let total = (sr * dur) as usize;
    let mut buf = vec![0.0; total];
    let mut fm = FmPair::new(carrier, carrier * ratio, index, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < 0.003 { t / 0.003 } else { (1.0 - t / dur).max(0.0).powf(0.5) };
        let idx_env = index * (1.0 - t / dur).max(0.0);
        fm.set_mod_index(idx_env);
        buf[i] = fm.tick() * env * 0.7;
    }
    buf
}

pub fn render_noise_burst(rng: &mut StdRng, sr: f32, mode: FilterMode, cutoff: f32, q: f32, dur: f32) -> Vec<f32> {
    let total = (sr * dur) as usize;
    let mut buf = vec![0.0; total];
    let mut filter = StateVariableFilter::new(mode, cutoff, q, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = if t < 0.002 { t / 0.002 } else { (1.0 - t / dur).max(0.0).powf(1.5) };
        buf[i] = filter.tick(noise) * env * 0.7;
    }
    buf
}

pub fn render_sweep(rng: &mut StdRng, sr: f32, start: f32, end: f32, dur: f32, waveform: Waveform) -> Vec<f32> {
    let total = (sr * dur) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(waveform, start, sr);
    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / dur;
        let freq = start * (end / start).powf(frac);
        osc.set_freq(freq);
        let env = if t < 0.01 { t / 0.01 } else if t > dur - 0.05 { ((dur - t) / 0.05).max(0.0) } else { 1.0 };
        buf[i] = osc.tick() * env * 0.7;
    }
    buf
}

pub fn apply_reverb(samples: &mut Vec<f32>, rng: &mut StdRng, sr: f32) {
    let room = rng.gen_range(0.4..0.8);
    let damp = rng.gen_range(0.3..0.6);
    let mix = rng.gen_range(0.3..0.6);
    let mut reverb = SchroederReverb::new(room, damp, mix, sr);
    for s in samples.iter_mut() {
        *s = reverb.tick(*s);
    }
}

pub fn apply_delay(samples: &mut Vec<f32>, rng: &mut StdRng, sr: f32) {
    let time = rng.gen_range(0.08..0.2);
    let fb = rng.gen_range(0.2..0.5);
    let mix = rng.gen_range(0.2..0.5);
    let mut delay = FeedbackDelay::new(time, fb, mix, 6000.0, sr);
    for s in samples.iter_mut() {
        *s = delay.tick(*s);
    }
}

pub fn apply_bitcrush(samples: &mut Vec<f32>, rng: &mut StdRng) {
    let bits = rng.gen_range(4..10);
    let rate = rng.gen_range(1..4);
    let mut crusher = Bitcrusher::new(bits, rate);
    for s in samples.iter_mut() {
        *s = crusher.tick(*s);
    }
}
