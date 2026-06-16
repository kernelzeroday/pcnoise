use crate::mixer::{AudioBuffer, pitch_shift};
use crate::sounds;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub fn generate(seed: u64, duration: f32, sample_rate: f32) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(seed);
    let all = sounds::list_sounds();

    let num_sounds = rng.gen_range(3..=7);
    let mut buffer = AudioBuffer::new(sample_rate);

    for _ in 0..num_sounds {
        let idx = rng.gen_range(0..all.len());
        let (name, _cat, _desc) = all[idx];

        let sound_seed = rng.r#gen();
        let samples = sounds::render_sound(name, sample_rate, Some(sound_seed));
        if samples.is_empty() { continue; }

        let start_time = rng.gen_range(0.0..duration * 0.6);
        let gain = rng.gen_range(0.3..0.8);
        let pitch = rng.gen_range(0.85..1.15);

        let pitched = if (pitch - 1.0_f32).abs() > 0.01 {
            pitch_shift(&samples, pitch)
        } else {
            samples
        };

        let offset = (start_time * sample_rate) as usize;
        buffer.mix_into(&pitched, offset, gain);
    }

    // Ensure minimum length
    let min_len = (duration * sample_rate) as usize;
    buffer.pad_to(min_len);

    // Fade in/out
    let fade_samples = (0.3 * sample_rate) as usize;
    let len = buffer.samples.len();
    for i in 0..fade_samples.min(len) {
        buffer.samples[i] *= i as f32 / fade_samples as f32;
    }
    for i in 0..fade_samples.min(len) {
        let idx = len - 1 - i;
        buffer.samples[idx] *= i as f32 / fade_samples as f32;
    }

    buffer.normalize();
    buffer.samples
}
