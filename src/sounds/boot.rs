use super::{split_seed, SoundDef};
use crate::dsp::effects::{Bitcrusher, FeedbackDelay, SchroederReverb, RingModulator};
use crate::dsp::filter::{FilterMode, StateVariableFilter};
use crate::dsp::fm::FmPair;
use crate::dsp::oscillator::{Oscillator, Waveform};
use crate::dsp::chorus::Chorus;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub static SOUNDS: &[SoundDef] = &[
    SoundDef { name: "gameboy", category: "boot", description: "Descending arpeggio — square wave chip sound", render: gameboy },
    SoundDef { name: "playstation", category: "boot", description: "Ethereal pad swell with deep bass and reverb wash", render: playstation },
    SoundDef { name: "dreamcast", category: "boot", description: "Warm bass tone building with harmonic shimmer", render: dreamcast },
    SoundDef { name: "dialup", category: "boot", description: "Extended modem handshake — 6-phase negotiation", render: dialup },
    SoundDef { name: "floppy", category: "boot", description: "Floppy disk seek — stepper motor and spindle", render: floppy },
    SoundDef { name: "dos", category: "boot", description: "PC speaker beep pattern", render: dos },
    SoundDef { name: "bios_post", category: "boot", description: "POST diagnostic beep codes", render: bios_post },
];

// ─── gameboy ─────────────────────────────────────────────────────────────────

fn gameboy(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => gameboy_pulse_arp(&mut rng, sr),
        1 => gameboy_tri_slide(&mut rng, sr),
        2 => gameboy_noise_pulse(&mut rng, sr),
        _ => gameboy_square_bend(&mut rng, sr),
    }
}

/// Two descending pulse notes, bitcrushed
fn gameboy_pulse_arp(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.5..1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let duty = rng.gen_range(0.12..0.5);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), 0.0, sr);
    let crush_bits = rng.gen_range(3..6);
    let rate_div = rng.gen_range(1..4);
    let mut crusher = Bitcrusher::new(crush_bits, rate_div);

    let base_note = rng.gen_range(1800.0..2400.0);
    let interval = rng.gen_range(1.8..2.2);
    let notes: [(f32, f32, f32); 2] = [
        (0.0, rng.gen_range(0.15..0.35), base_note),
        (rng.gen_range(0.2..0.4), rng.gen_range(0.25..0.5), base_note / interval),
    ];

    for &(start, len, freq) in &notes {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for i in 0..n {
            if s + i >= total { break; }
            let t = i as f32 / sr;
            let wave = osc.tick();
            let env = if t < 0.005 { t / 0.005 } else { (1.0 - (t / len)).max(0.0).powf(0.5) };
            buf[s + i] = crusher.tick(wave * env * 0.7);
        }
    }

    buf
}

/// Single triangle with portamento down, 4-bit crush
fn gameboy_tri_slide(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.4..0.8);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let start_freq = rng.gen_range(1500.0..2200.0);
    let end_freq = rng.gen_range(200.0..600.0);
    let mut osc = Oscillator::new(Waveform::Triangle, start_freq, sr);
    let mut crusher = Bitcrusher::new(4, rng.gen_range(2..5));

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let freq = start_freq + (end_freq - start_freq) * frac * frac;
        osc.set_freq(freq);
        let env = if t < 0.003 { t / 0.003 } else { (1.0 - frac).powf(0.6) };
        buf[i] = crusher.tick(osc.tick() * env * 0.7);
    }

    buf
}

/// Short noise burst then pulse descending
fn gameboy_noise_pulse(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.5..1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let noise_dur = rng.gen_range(0.04..0.1);
    let noise_cutoff = rng.gen_range(4000.0..8000.0);
    let mut noise_filt = StateVariableFilter::new(FilterMode::Highpass, noise_cutoff, rng.gen_range(0.1..0.4), sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(3..5), rng.gen_range(1..3));

    let pulse_start = rng.gen_range(0.08..0.15);
    let pulse_freq = rng.gen_range(1400.0..2000.0);
    let pulse_end_freq = rng.gen_range(400.0..800.0);
    let duty = rng.gen_range(0.15..0.45);
    let mut osc = Oscillator::new(Waveform::Pulse(duty), pulse_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let mut sample = 0.0_f32;

        if t < noise_dur {
            let noise: f32 = rng.gen_range(-1.0..1.0);
            let env = (1.0 - t / noise_dur).powf(1.5);
            sample += noise_filt.tick(noise) * env * 0.6;
        }

        if t >= pulse_start {
            let pt = t - pulse_start;
            let pulse_dur = duration - pulse_start;
            let frac = (pt / pulse_dur).min(1.0);
            let freq = pulse_freq + (pulse_end_freq - pulse_freq) * frac;
            osc.set_freq(freq);
            let env = (1.0 - frac).powf(0.5);
            sample += osc.tick() * env * 0.6;
        }

        buf[i] = crusher.tick(sample);
    }

    buf
}

/// Square bends down with triangle LFO wobble, heavy crush
fn gameboy_square_bend(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(0.5..1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let start_freq = rng.gen_range(1800.0..2600.0);
    let end_freq = rng.gen_range(300.0..700.0);
    let mut osc = Oscillator::new(Waveform::Square, start_freq, sr);
    let lfo_rate = rng.gen_range(6.0..14.0);
    let lfo_depth = rng.gen_range(50.0..200.0);
    let mut lfo = Oscillator::new(Waveform::Triangle, lfo_rate, sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(2..4), rng.gen_range(2..6));

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let base_freq = start_freq + (end_freq - start_freq) * frac;
        let wobble = lfo.tick() * lfo_depth * frac;
        osc.set_freq(base_freq + wobble);
        let env = if t < 0.003 { t / 0.003 } else { (1.0 - frac).powf(0.4) };
        buf[i] = crusher.tick(osc.tick() * env * 0.65);
    }

    buf
}

// ─── playstation ─────────────────────────────────────────────────────────────

fn playstation(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => playstation_bass_shimmer(&mut rng, sr),
        1 => playstation_filtered_pad(&mut rng, sr),
        2 => playstation_additive_choral(&mut rng, sr),
        _ => playstation_reverse_reverb(&mut rng, sr),
    }
}

/// Detuned sine bass + FM shimmer, reverb
fn playstation_bass_shimmer(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..6.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let bass_base = rng.gen_range(30.0..45.0);
    let detune = rng.gen_range(1.0..4.0);
    let mut bass1 = Oscillator::new(Waveform::Sine, bass_base, sr);
    let mut bass2 = Oscillator::new(Waveform::Sine, bass_base + detune, sr);
    let mut bass3 = Oscillator::new(Waveform::Sine, bass_base * 2.0, sr);

    let shimmer_freq = rng.gen_range(400.0..700.0);
    let mut shimmer = FmPair::new(shimmer_freq, shimmer_freq + rng.gen_range(0.3..1.0), rng.gen_range(0.1..0.5), sr);

    let room = rng.gen_range(0.8..0.95);
    let mut reverb = SchroederReverb::new(room, rng.gen_range(0.3..0.6), rng.gen_range(0.5..0.8), sr);

    let rise_time = rng.gen_range(1.0..2.0);
    let fade_time = rng.gen_range(0.8..1.5);

    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < rise_time {
            (t / rise_time).powf(0.7)
        } else if t > duration - fade_time {
            ((duration - t) / fade_time).max(0.0)
        } else {
            1.0
        };

        let bass = (bass1.tick() + bass2.tick()) * 0.25 + bass3.tick() * 0.15;
        let shimmer_env = ((t - 1.0) / 1.5).clamp(0.0, 1.0);
        let shim = shimmer.tick() * shimmer_env * rng.gen_range(0.1..0.2);

        let dry = (bass + shim) * env;
        buf[i] = reverb.tick(dry) * 0.7;
    }

    buf
}

/// Detuned saws through opening SVF lowpass, chorus, warm pad
fn playstation_filtered_pad(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..6.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let base = rng.gen_range(60.0..120.0);
    let detune = rng.gen_range(0.5..3.0);
    let mut osc1 = Oscillator::new(Waveform::Saw, base, sr);
    let mut osc2 = Oscillator::new(Waveform::Saw, base + detune, sr);
    let mut osc3 = Oscillator::new(Waveform::Saw, base - detune * 0.5, sr);
    let init_cutoff = rng.gen_range(200.0..500.0);
    let max_cutoff = rng.gen_range(3000.0..6000.0);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, init_cutoff, rng.gen_range(0.15..0.4), sr);
    let mut chorus = Chorus::new(rng.gen_range(0.5..1.5), rng.gen_range(3.0..8.0), rng.gen_range(5.0..12.0), rng.gen_range(0.3..0.5), 0.0, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.7..0.9), rng.gen_range(0.3..0.5), rng.gen_range(0.4..0.6), sr);

    let rise = rng.gen_range(1.5..2.5);
    let fade = rng.gen_range(1.0..2.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;
        let cutoff = init_cutoff + (max_cutoff - init_cutoff) * (frac * 1.5).min(1.0);
        filter.set_cutoff(cutoff);

        let raw = (osc1.tick() + osc2.tick() + osc3.tick()) * 0.2;
        let filtered = filter.tick(raw);
        let chorused = chorus.tick(filtered);

        let env = if t < rise { (t / rise).powf(0.6) }
                  else if t > duration - fade { ((duration - t) / fade).max(0.0) }
                  else { 1.0 };

        buf[i] = reverb.tick(chorused * env) * 0.65;
    }

    buf
}

/// Sine waves at harmonic intervals fading in one by one, vibrato, reverb
fn playstation_additive_choral(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..6.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let base = rng.gen_range(200.0..350.0);
    let num_harmonics = rng.gen_range(4..8);
    let ratios: Vec<f32> = (0..num_harmonics).map(|i| 1.0 + i as f32 * rng.gen_range(0.45..0.55)).collect();
    let entry_times: Vec<f32> = (0..num_harmonics).map(|i| i as f32 * rng.gen_range(0.3..0.6)).collect();
    let mut oscs: Vec<Oscillator> = ratios.iter().map(|&r| Oscillator::new(Waveform::Sine, base * r, sr)).collect();
    let mut vibrato = Oscillator::new(Waveform::Sine, rng.gen_range(4.0..7.0), sr);
    let vib_depth = rng.gen_range(2.0..6.0);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.8..0.95), rng.gen_range(0.3..0.5), rng.gen_range(0.5..0.7), sr);
    let fade_time = rng.gen_range(1.0..2.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let vib = vibrato.tick() * vib_depth;
        let mut sample = 0.0_f32;

        for (h, osc) in oscs.iter_mut().enumerate() {
            let entry = entry_times[h];
            if t >= entry {
                let harmonic_env = ((t - entry) / 1.0).min(1.0);
                osc.set_freq(base * ratios[h] + vib);
                let vol = 1.0 / (1.0 + h as f32 * 0.3);
                sample += osc.tick() * harmonic_env * vol;
            }
        }

        let env = if t > duration - fade_time { ((duration - t) / fade_time).max(0.0) } else { 1.0 };
        buf[i] = reverb.tick(sample * env * 0.3);
    }

    buf
}

/// Render FM tone, reverb, reverse buffer, crossfade back = pre-echo effect
fn playstation_reverse_reverb(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(3.0..6.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let carrier = rng.gen_range(300.0..600.0);
    let ratio = rng.gen_range(1.5..3.0);
    let index = rng.gen_range(0.5..2.0);
    let mut fm = FmPair::new(carrier, carrier * ratio, index, sr);
    let mut reverb = SchroederReverb::new(rng.gen_range(0.85..0.98), rng.gen_range(0.2..0.4), rng.gen_range(0.6..0.9), sr);

    // Render a padded tone through reverb
    let tone_dur = rng.gen_range(1.0..2.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let tone_t = t - duration * 0.5;
        let dry = if tone_t >= 0.0 && tone_t < tone_dur {
            let env = if tone_t < 0.01 { tone_t / 0.01 } else { (1.0 - tone_t / tone_dur).max(0.0).powf(0.5) };
            fm.tick() * env * 0.6
        } else {
            fm.tick();
            0.0
        };
        buf[i] = reverb.tick(dry);
    }

    // Reverse the first half of the buffer for pre-echo
    let half = total / 2;
    buf[..half].reverse();

    // Crossfade at midpoint
    let xfade = (0.05 * sr) as usize;
    for i in 0..xfade.min(half) {
        let frac = i as f32 / xfade as f32;
        let mid = half - xfade / 2 + i;
        if mid < total {
            buf[mid] *= frac.min(1.0);
        }
    }

    // Overall envelope
    let fade_in = rng.gen_range(0.1..0.3);
    let fade_out = rng.gen_range(0.5..1.0);
    for i in 0..total {
        let t = i as f32 / sr;
        let env = if t < fade_in { t / fade_in }
                  else if t > duration - fade_out { ((duration - t) / fade_out).max(0.0) }
                  else { 1.0 };
        buf[i] *= env * 0.7;
    }

    buf
}

// ─── dreamcast ───────────────────────────────────────────────────────────────

fn dreamcast(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => dreamcast_filtered_saw(&mut rng, sr),
        1 => dreamcast_fm_morph(&mut rng, sr),
        2 => dreamcast_pwm_sweep(&mut rng, sr),
        _ => dreamcast_sub_ring(&mut rng, sr),
    }
}

/// Saw through opening lowpass, shimmer
fn dreamcast_filtered_saw(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let base_freq = rng.gen_range(80.0..130.0);
    let mut osc = Oscillator::new(Waveform::Saw, base_freq, sr);
    let init_cutoff = rng.gen_range(300.0..600.0);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, init_cutoff, rng.gen_range(0.2..0.5), sr);
    let shimmer_freq = base_freq * rng.gen_range(5.0..7.0);
    let mut shimmer_osc = Oscillator::new(Waveform::Sine, shimmer_freq, sr);
    let mut mod_osc = Oscillator::new(Waveform::Sine, rng.gen_range(0.5..1.5), sr);
    let max_cutoff = rng.gen_range(2000.0..4000.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        let cutoff = init_cutoff + (max_cutoff - init_cutoff) * frac * frac;
        filter.set_cutoff(cutoff);

        let raw = osc.tick();
        let filtered = filter.tick(raw);

        let mod_val = mod_osc.tick();
        let shimmer = shimmer_osc.tick() * mod_val * frac * 0.2;

        let env = if t < 0.3 { t / 0.3 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = (filtered * 0.5 + shimmer) * env * 0.6;
    }

    buf
}

/// FmPair with rising mod index, harmonics bloom over time
fn dreamcast_fm_morph(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let carrier = rng.gen_range(100.0..200.0);
    let ratio = rng.gen_range(1.5..3.0);
    let max_index = rng.gen_range(2.0..5.0);
    let mut fm = FmPair::new(carrier, carrier * ratio, 0.0, sr);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(800.0..1500.0), rng.gen_range(0.2..0.4), sr);
    let max_cutoff = rng.gen_range(4000.0..8000.0);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        fm.set_mod_index(max_index * frac * frac);
        let cutoff = 500.0 + (max_cutoff - 500.0) * frac;
        filter.set_cutoff(cutoff);

        let raw = fm.tick();
        let filtered = filter.tick(raw);

        let env = if t < 0.5 { t / 0.5 } else if t > duration - 0.4 { ((duration - t) / 0.4).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.55;
    }

    buf
}

/// Pulse with duty sweeping 0.5 -> 0.1, through lowpass
fn dreamcast_pwm_sweep(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let freq = rng.gen_range(100.0..180.0);
    let start_duty = rng.gen_range(0.45..0.55);
    let end_duty = rng.gen_range(0.08..0.15);
    let mut phase = 0.0_f32;
    let cutoff_start = rng.gen_range(400.0..800.0);
    let cutoff_end = rng.gen_range(2500.0..5000.0);
    let mut filter = StateVariableFilter::new(FilterMode::Lowpass, cutoff_start, rng.gen_range(0.2..0.5), sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        let duty = start_duty + (end_duty - start_duty) * frac;
        phase += freq / sr;
        if phase >= 1.0 { phase -= 1.0; }
        let wave = if phase < duty { 1.0 } else { -1.0 };

        let cutoff = cutoff_start + (cutoff_end - cutoff_start) * frac * frac;
        filter.set_cutoff(cutoff);
        let filtered = filter.tick(wave);

        let env = if t < 0.3 { t / 0.3 } else if t > duration - 0.4 { ((duration - t) / 0.4).max(0.0) } else { 1.0 };
        buf[i] = filtered * env * 0.5;
    }

    buf
}

/// Sine sub + ring-modulated detuned high sines
fn dreamcast_sub_ring(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let sub_freq = rng.gen_range(50.0..90.0);
    let mut sub = Oscillator::new(Waveform::Sine, sub_freq, sr);
    let high1 = rng.gen_range(600.0..1200.0);
    let high2 = high1 + rng.gen_range(5.0..20.0);
    let mut osc1 = Oscillator::new(Waveform::Sine, high1, sr);
    let mut osc2 = Oscillator::new(Waveform::Sine, high2, sr);
    let ring_freq = rng.gen_range(80.0..200.0);
    let mut ring = RingModulator::new(ring_freq, sr);

    for i in 0..total {
        let t = i as f32 / sr;
        let frac = t / duration;

        let sub_sig = sub.tick() * 0.4;
        let high_mix = osc1.tick() + osc2.tick();
        let ring_sig = ring.tick(high_mix * 0.3) * frac;

        let env = if t < 0.4 { t / 0.4 } else if t > duration - 0.5 { ((duration - t) / 0.5).max(0.0) } else { 1.0 };
        buf[i] = (sub_sig + ring_sig) * env * 0.55;
    }

    buf
}

// ─── dialup ──────────────────────────────────────────────────────────────────

fn dialup(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => dialup_authentic(&mut rng, sr),
        1 => dialup_fm_phases(&mut rng, sr),
        2 => dialup_noise_centric(&mut rng, sr),
        _ => dialup_retro_futuristic(&mut rng, sr),
    }
}

/// 6-phase authentic: off-hook, DTMF, ring, carrier, handshake, training
fn dialup_authentic(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(4.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut crusher = Bitcrusher::new(rng.gen_range(6..10), rng.gen_range(2..5));

    // Phase 1: off-hook dial tone
    let offhook_dur = rng.gen_range(0.3..0.6);
    let mut dt1 = Oscillator::new(Waveform::Sine, 350.0 + rng.gen_range(-5.0..5.0), sr);
    let mut dt2 = Oscillator::new(Waveform::Sine, 440.0 + rng.gen_range(-5.0..5.0), sr);
    for i in 0..(offhook_dur * sr) as usize {
        let t = i as f32 / sr;
        let env = if t < 0.02 { t / 0.02 } else if t > offhook_dur - 0.05 { ((offhook_dur - t) / 0.05).max(0.0) } else { 1.0 };
        buf[i] = (dt1.tick() + dt2.tick()) * 0.25 * env;
    }

    // Phase 2: DTMF dialing
    let num_digits = rng.gen_range(5..10);
    let dial_start = (offhook_dur * sr) as usize;
    let dtmf_lo: [f32; 4] = [697.0, 770.0, 852.0, 941.0];
    let dtmf_hi: [f32; 3] = [1209.0, 1336.0, 1477.0];
    for d in 0..num_digits {
        let lo = dtmf_lo[rng.gen_range(0..4)];
        let hi = dtmf_hi[rng.gen_range(0..3)];
        let mut lo_osc = Oscillator::new(Waveform::Sine, lo, sr);
        let mut hi_osc = Oscillator::new(Waveform::Sine, hi, sr);
        let tone_start = dial_start + (d as f32 * rng.gen_range(0.08..0.12) * sr) as usize;
        let tone_len = (rng.gen_range(0.05..0.08) * sr) as usize;
        for j in 0..tone_len {
            let idx = tone_start + j;
            if idx >= total { break; }
            buf[idx] = (lo_osc.tick() + hi_osc.tick()) * 0.2;
        }
    }

    // Phase 3: ring
    let ring_start_t = offhook_dur + num_digits as f32 * 0.11;
    let ring_dur = rng.gen_range(0.5..1.0);
    let ring_start = (ring_start_t * sr) as usize;
    let mut ring_osc = Oscillator::new(Waveform::Sine, 440.0 + rng.gen_range(-20.0..20.0), sr);
    let ring_rate = rng.gen_range(2.0..3.5);
    for i in ring_start..((ring_start_t + ring_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - ring_start) as f32 / sr;
        let pulse = if (t * ring_rate) % 1.0 < 0.5 { 1.0 } else { 0.0 };
        buf[i] = ring_osc.tick() * pulse * 0.3;
    }

    // Phase 4: carrier detect
    let cd_start_t = ring_start_t + ring_dur + 0.1;
    let cd_dur = rng.gen_range(0.3..0.6);
    let cd_start = (cd_start_t * sr) as usize;
    let mut ans_osc = Oscillator::new(Waveform::Sine, 2100.0 + rng.gen_range(-50.0..50.0), sr);
    for i in cd_start..((cd_start_t + cd_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - cd_start) as f32 / sr;
        let env = if t < 0.02 { t / 0.02 } else { 1.0 };
        buf[i] = ans_osc.tick() * env * 0.4;
    }

    // Phase 5: handshake — frequency hopping
    let hs_start_t = cd_start_t + cd_dur;
    let hs_dur = rng.gen_range(1.5..2.5);
    let hs_start = (hs_start_t * sr) as usize;
    let hop_rate = rng.gen_range(10.0..20.0);
    let hop_freqs: Vec<f32> = (0..rng.gen_range(6..10)).map(|_| rng.gen_range(600.0..2600.0)).collect();
    let mut phase = 0.0_f32;
    for i in hs_start..((hs_start_t + hs_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - hs_start) as f32 / sr;
        let seg = (t * hop_rate) as usize;
        let freq = hop_freqs[seg % hop_freqs.len()];
        let phase_flip = if seg % rng.gen_range(3..6) == 0 { -1.0_f32 } else { 1.0 };
        phase += freq / sr;
        let wave = (phase * std::f32::consts::TAU).sin() * phase_flip;
        let env = if t < 0.1 { t / 0.1 } else if t > hs_dur - 0.2 { ((hs_dur - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = crusher.tick(wave * env * 0.45);
    }

    // Phase 6: training
    let tr_start_t = hs_start_t + hs_dur;
    let tr_dur = (duration - tr_start_t).max(0.3);
    let tr_start = (tr_start_t * sr) as usize;
    let train_freq = rng.gen_range(1500.0..2200.0);
    let mut carrier = Oscillator::new(Waveform::Sine, train_freq, sr);
    for i in tr_start..total {
        let t = (i - tr_start) as f32 / sr;
        let noise_amt = (1.0 - t / tr_dur).max(0.0);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let tone = carrier.tick();
        let env = if t > tr_dur - 0.1 { ((tr_dur - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = (tone * (1.0 - noise_amt * 0.5) + noise * noise_amt * 0.3) * env * 0.4;
    }

    buf
}

/// Same 6-phase structure but FM synthesis throughout
fn dialup_fm_phases(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(4.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    // Phase 1: FM dial tone
    let offhook_dur = rng.gen_range(0.3..0.5);
    let mut fm1 = FmPair::new(390.0, 350.0 + rng.gen_range(-5.0..5.0), 0.3, sr);
    for i in 0..(offhook_dur * sr) as usize {
        if i >= total { break; }
        let t = i as f32 / sr;
        let env = if t < 0.02 { t / 0.02 } else if t > offhook_dur - 0.05 { ((offhook_dur - t) / 0.05).max(0.0) } else { 1.0 };
        buf[i] = fm1.tick() * env * 0.4;
    }

    // Phase 2: FM DTMF-like tones
    let dial_end_t = offhook_dur + rng.gen_range(0.5..0.8);
    let dial_start = (offhook_dur * sr) as usize;
    let num_digits = rng.gen_range(5..9);
    for d in 0..num_digits {
        let carrier = rng.gen_range(800.0..1500.0);
        let mut fm_digit = FmPair::new(carrier, carrier * rng.gen_range(0.8..1.2), rng.gen_range(0.3..1.0), sr);
        let tone_start = dial_start + (d as f32 * rng.gen_range(0.06..0.1) * sr) as usize;
        let tone_len = (rng.gen_range(0.04..0.07) * sr) as usize;
        for j in 0..tone_len {
            let idx = tone_start + j;
            if idx >= total { break; }
            buf[idx] = fm_digit.tick() * 0.3;
        }
    }

    // Phase 3: FM ring
    let ring_start_t = dial_end_t;
    let ring_dur = rng.gen_range(0.4..0.8);
    let ring_start = (ring_start_t * sr) as usize;
    let mut fm_ring = FmPair::new(440.0, 220.0, rng.gen_range(0.5..1.5), sr);
    let ring_rate = rng.gen_range(2.0..3.0);
    for i in ring_start..((ring_start_t + ring_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - ring_start) as f32 / sr;
        let gate = if (t * ring_rate) % 1.0 < 0.5 { 1.0 } else { 0.0 };
        buf[i] = fm_ring.tick() * gate * 0.35;
    }

    // Phase 4: FM carrier detect
    let cd_start_t = ring_start_t + ring_dur + 0.1;
    let cd_dur = rng.gen_range(0.3..0.5);
    let cd_start = (cd_start_t * sr) as usize;
    let mut fm_cd = FmPair::new(2100.0 + rng.gen_range(-30.0..30.0), 100.0, rng.gen_range(0.2..0.6), sr);
    for i in cd_start..((cd_start_t + cd_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - cd_start) as f32 / sr;
        let env = if t < 0.02 { t / 0.02 } else { 1.0 };
        buf[i] = fm_cd.tick() * env * 0.4;
    }

    // Phase 5: FM handshake — sweeping mod index
    let hs_start_t = cd_start_t + cd_dur;
    let hs_dur = rng.gen_range(1.5..2.5);
    let hs_start = (hs_start_t * sr) as usize;
    let hs_carrier = rng.gen_range(1000.0..2000.0);
    let mut fm_hs = FmPair::new(hs_carrier, hs_carrier * rng.gen_range(0.5..2.0), 0.5, sr);
    for i in hs_start..((hs_start_t + hs_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - hs_start) as f32 / sr;
        let frac = t / hs_dur;
        fm_hs.set_mod_index(rng.gen_range(0.5..3.0) * (1.0 + (frac * 8.0).sin()));
        fm_hs.set_carrier_freq(hs_carrier + rng.gen_range(-200.0..200.0) * frac);
        let env = if t < 0.1 { t / 0.1 } else if t > hs_dur - 0.2 { ((hs_dur - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = fm_hs.tick() * env * 0.4;
    }

    // Phase 6: FM training convergence
    let tr_start_t = hs_start_t + hs_dur;
    let tr_start = (tr_start_t * sr) as usize;
    let tr_dur = (duration - tr_start_t).max(0.3);
    let mut fm_tr = FmPair::new(rng.gen_range(1500.0..2000.0), rng.gen_range(200.0..400.0), rng.gen_range(1.0..2.0), sr);
    for i in tr_start..total {
        let t = (i - tr_start) as f32 / sr;
        let frac = (t / tr_dur).min(1.0);
        fm_tr.set_mod_index((1.0 - frac) * 2.0);
        let env = if t > tr_dur - 0.1 { ((tr_dur - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = fm_tr.tick() * env * 0.35;
    }

    buf
}

/// All phases built from filtered noise
fn dialup_noise_centric(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(4.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut bp_filter = StateVariableFilter::new(FilterMode::Bandpass, 400.0, rng.gen_range(0.6..0.85), sr);
    let mut lp_filter = StateVariableFilter::new(FilterMode::Lowpass, 2000.0, rng.gen_range(0.2..0.4), sr);

    // Phase 1: LP noise dial tone
    let p1_dur = rng.gen_range(0.3..0.5);
    for i in 0..(p1_dur * sr) as usize {
        if i >= total { break; }
        let t = i as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        lp_filter.set_cutoff(500.0);
        let env = if t < 0.02 { t / 0.02 } else if t > p1_dur - 0.05 { ((p1_dur - t) / 0.05).max(0.0) } else { 1.0 };
        buf[i] = lp_filter.tick(noise) * env * 0.4;
    }

    // Phase 2: BP noise pips (DTMF-like)
    let p2_start = p1_dur;
    let p2_dur = rng.gen_range(0.4..0.7);
    let num_pips = rng.gen_range(5..9);
    for d in 0..num_pips {
        let center = rng.gen_range(800.0..1800.0);
        let pip_start = (p2_start * sr) as usize + (d as f32 * rng.gen_range(0.06..0.1) * sr) as usize;
        let pip_len = (rng.gen_range(0.03..0.06) * sr) as usize;
        bp_filter.set_cutoff(center);
        for j in 0..pip_len {
            let idx = pip_start + j;
            if idx >= total { break; }
            let noise: f32 = rng.gen_range(-1.0..1.0);
            buf[idx] = bp_filter.tick(noise) * 0.35;
        }
    }

    // Phase 3: ring — amplitude-modulated noise
    let p3_start = p2_start + p2_dur;
    let p3_dur = rng.gen_range(0.4..0.8);
    let ring_rate = rng.gen_range(2.0..3.5);
    let p3_s = (p3_start * sr) as usize;
    bp_filter.set_cutoff(rng.gen_range(400.0..600.0));
    for i in p3_s..((p3_start + p3_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - p3_s) as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let gate = if (t * ring_rate) % 1.0 < 0.5 { 1.0 } else { 0.0 };
        buf[i] = bp_filter.tick(noise) * gate * 0.35;
    }

    // Phase 4: carrier — high BP noise
    let p4_start = p3_start + p3_dur + 0.1;
    let p4_dur = rng.gen_range(0.3..0.5);
    let p4_s = (p4_start * sr) as usize;
    bp_filter.set_cutoff(rng.gen_range(2000.0..2400.0));
    for i in p4_s..((p4_start + p4_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - p4_s) as f32 / sr;
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = if t < 0.02 { t / 0.02 } else { 1.0 };
        buf[i] = bp_filter.tick(noise) * env * 0.4;
    }

    // Phase 5: handshake — sweeping BP noise
    let p5_start = p4_start + p4_dur;
    let p5_dur = rng.gen_range(1.5..2.5);
    let p5_s = (p5_start * sr) as usize;
    let sweep_lo = rng.gen_range(500.0..800.0);
    let sweep_hi = rng.gen_range(2500.0..4000.0);
    let sweep_rate = rng.gen_range(8.0..15.0);
    for i in p5_s..((p5_start + p5_dur) * sr) as usize {
        if i >= total { break; }
        let t = (i - p5_s) as f32 / sr;
        let center = sweep_lo + (sweep_hi - sweep_lo) * ((t * sweep_rate).sin() * 0.5 + 0.5);
        bp_filter.set_cutoff(center);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = if t < 0.1 { t / 0.1 } else if t > p5_dur - 0.2 { ((p5_dur - t) / 0.2).max(0.0) } else { 1.0 };
        buf[i] = bp_filter.tick(noise) * env * 0.4;
    }

    // Phase 6: training — narrowing noise
    let p6_start = p5_start + p5_dur;
    let p6_s = (p6_start * sr) as usize;
    let p6_dur = (duration - p6_start).max(0.3);
    let settle_freq = rng.gen_range(1500.0..2200.0);
    for i in p6_s..total {
        let t = (i - p6_s) as f32 / sr;
        let frac = (t / p6_dur).min(1.0);
        bp_filter.set_cutoff(settle_freq);
        bp_filter.set_resonance(0.4 + frac * 0.5);
        let noise: f32 = rng.gen_range(-1.0..1.0);
        let env = if t > p6_dur - 0.1 { ((p6_dur - t) / 0.1).max(0.0) } else { 1.0 };
        buf[i] = bp_filter.tick(noise) * env * 0.35;
    }

    buf
}

/// Bitcrushed saw + ring mod throughout, retro-futuristic
fn dialup_retro_futuristic(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(4.0..7.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut saw_osc = Oscillator::new(Waveform::Saw, 400.0, sr);
    let mut ring = RingModulator::new(rng.gen_range(100.0..300.0), sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(4..7), rng.gen_range(2..5));

    // Phase timing
    let p1_dur = rng.gen_range(0.3..0.5);
    let p2_dur = rng.gen_range(0.4..0.7);
    let p3_dur = rng.gen_range(0.4..0.8);
    let p4_dur = rng.gen_range(0.3..0.5);
    let p5_dur = rng.gen_range(1.5..2.5);

    let p2_start = p1_dur;
    let p3_start = p2_start + p2_dur;
    let p4_start = p3_start + p3_dur + 0.1;
    let p5_start = p4_start + p4_dur;
    let p6_start = p5_start + p5_dur;

    for i in 0..total {
        let t = i as f32 / sr;
        let mut freq = 400.0_f32;
        let mut amp = 0.0_f32;

        if t < p1_dur {
            // off-hook: dual-tone saw
            freq = 390.0 + rng.gen_range(-2.0..2.0);
            let e = if t < 0.02 { t / 0.02 } else if t > p1_dur - 0.05 { ((p1_dur - t) / 0.05).max(0.0) } else { 1.0 };
            amp = e * 0.4;
        } else if t >= p2_start && t < p2_start + p2_dur {
            // dialing: rapid freq changes
            let dt = t - p2_start;
            let digit = (dt * rng.gen_range(8.0..12.0)) as u32;
            freq = 800.0 + (digit % 5) as f32 * 200.0;
            amp = 0.35;
        } else if t >= p3_start && t < p3_start + p3_dur {
            // ring
            let dt = t - p3_start;
            let gate = if (dt * 2.5) % 1.0 < 0.5 { 1.0 } else { 0.0 };
            freq = 440.0;
            amp = gate * 0.35;
        } else if t >= p4_start && t < p4_start + p4_dur {
            // carrier
            freq = 2100.0;
            amp = 0.4;
        } else if t >= p5_start && t < p5_start + p5_dur {
            // handshake: sweeping
            let dt = t - p5_start;
            freq = 800.0 + 1200.0 * (dt * 12.0).sin().abs();
            ring.set_freq(freq * rng.gen_range(0.4..0.6));
            let e = if dt < 0.1 { dt / 0.1 } else if dt > p5_dur - 0.2 { ((p5_dur - dt) / 0.2).max(0.0) } else { 1.0 };
            amp = e * 0.45;
        } else if t >= p6_start {
            // training: settling
            let dt = t - p6_start;
            let p6_dur = (duration - p6_start).max(0.1);
            freq = rng.gen_range(1600.0..2000.0);
            let e = if dt > p6_dur - 0.1 { ((p6_dur - dt) / 0.1).max(0.0) } else { 1.0 };
            amp = e * 0.35;
        }

        saw_osc.set_freq(freq);
        let raw = saw_osc.tick();
        let ringed = ring.tick(raw);
        buf[i] = crusher.tick(ringed * amp);
    }

    buf
}

// ─── floppy ──────────────────────────────────────────────────────────────────

fn floppy(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => floppy_motor_clicks(&mut rng, sr),
        1 => floppy_stepper_resonance(&mut rng, sr),
        2 => floppy_granular_mechanical(&mut rng, sr),
        _ => floppy_bitcrushed_motor(&mut rng, sr),
    }
}

/// Filtered noise motor + bandpass clicks
fn floppy_motor_clicks(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let motor_cutoff = rng.gen_range(120.0..250.0);
    let mut motor_filter = StateVariableFilter::new(FilterMode::Lowpass, motor_cutoff, rng.gen_range(0.1..0.3), sr);

    let click_freq = rng.gen_range(2000.0..5000.0);
    let mut next_click: f32 = rng.gen_range(0.05..0.2);
    let mut click_filter = StateVariableFilter::new(FilterMode::Bandpass, click_freq, rng.gen_range(0.4..0.8), sr);
    let click_min = rng.gen_range(0.05..0.1);
    let click_max = rng.gen_range(0.15..0.3);

    for i in 0..total {
        let t = i as f32 / sr;

        let noise: f32 = rng.gen_range(-1.0..1.0);
        let motor = motor_filter.tick(noise * rng.gen_range(0.1..0.2));

        let click = if (t - next_click).abs() < 0.003 {
            let click_t = t - next_click + 0.003;
            let burst: f32 = rng.gen_range(-1.0..1.0);
            let env = (1.0 - click_t / 0.003).max(0.0);
            if click_t > 0.005 {
                next_click += rng.gen_range(click_min..click_max);
            }
            click_filter.tick(burst * env * 0.8)
        } else {
            click_filter.tick(0.0)
        };

        let env = if t < 0.2 { t / 0.2 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = (motor + click) * env * 0.7;
    }

    buf
}

/// Impulses through short FeedbackDelay + saw motor hum
fn floppy_stepper_resonance(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let delay_time = rng.gen_range(0.001..0.004);
    let delay_fb = rng.gen_range(0.4..0.7);
    let mut delay = FeedbackDelay::new(delay_time, delay_fb, rng.gen_range(0.5..0.8), 8000.0, sr);

    let motor_freq = rng.gen_range(40.0..80.0);
    let mut motor = Oscillator::new(Waveform::Saw, motor_freq, sr);
    let mut motor_filter = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(150.0..300.0), rng.gen_range(0.1..0.3), sr);

    let mut next_impulse: f32 = rng.gen_range(0.03..0.1);
    let imp_min = rng.gen_range(0.04..0.08);
    let imp_max = rng.gen_range(0.1..0.25);

    for i in 0..total {
        let t = i as f32 / sr;

        // Impulse generation
        let impulse = if (t - next_impulse).abs() < (1.0 / sr) {
            next_impulse += rng.gen_range(imp_min..imp_max);
            rng.gen_range(0.5..1.0)
        } else {
            0.0
        };

        let resonated = delay.tick(impulse);
        let motor_sig = motor_filter.tick(motor.tick()) * 0.15;

        let env = if t < 0.15 { t / 0.15 } else if t > duration - 0.25 { ((duration - t) / 0.25).max(0.0) } else { 1.0 };
        buf[i] = (resonated * 0.5 + motor_sig) * env * 0.7;
    }

    buf
}

/// Tiny noise grain clusters + HP filter + FM sine motor
fn floppy_granular_mechanical(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let mut hp_filter = StateVariableFilter::new(FilterMode::Highpass, rng.gen_range(800.0..2000.0), rng.gen_range(0.2..0.5), sr);
    let motor_freq = rng.gen_range(35.0..60.0);
    let mut fm_motor = FmPair::new(motor_freq, motor_freq * rng.gen_range(1.0..3.0), rng.gen_range(0.2..0.8), sr);

    let grain_dur_samples = (rng.gen_range(0.0005..0.002) * sr) as usize;
    let mut next_grain: f32 = rng.gen_range(0.02..0.06);
    let grain_min = rng.gen_range(0.02..0.05);
    let grain_max = rng.gen_range(0.06..0.15);
    let grains_per_cluster = rng.gen_range(2..5);

    for i in 0..total {
        let t = i as f32 / sr;

        // Grain cluster
        let mut grain = 0.0_f32;
        if (t - next_grain).abs() < grain_dur_samples as f32 / sr {
            for _ in 0..grains_per_cluster {
                grain += rng.gen_range(-1.0..1.0);
            }
            grain /= grains_per_cluster as f32;
            let gt = (t - next_grain).abs();
            let g_env = (1.0 - gt / (grain_dur_samples as f32 / sr)).max(0.0);
            grain *= g_env * 0.6;
            if gt > grain_dur_samples as f32 / sr * 0.9 {
                next_grain += rng.gen_range(grain_min..grain_max);
            }
        }

        let grain_hp = hp_filter.tick(grain);
        let motor_sig = fm_motor.tick() * 0.12;

        let env = if t < 0.2 { t / 0.2 } else if t > duration - 0.3 { ((duration - t) / 0.3).max(0.0) } else { 1.0 };
        buf[i] = (grain_hp + motor_sig) * env * 0.7;
    }

    buf
}

/// Low square through heavy bitcrush + noise clicks
fn floppy_bitcrushed_motor(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let duration = rng.gen_range(2.0..4.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    let motor_freq = rng.gen_range(30.0..70.0);
    let mut motor = Oscillator::new(Waveform::Square, motor_freq, sr);
    let mut crusher = Bitcrusher::new(rng.gen_range(2..4), rng.gen_range(3..8));

    let mut next_click: f32 = rng.gen_range(0.05..0.15);
    let click_min = rng.gen_range(0.06..0.12);
    let click_max = rng.gen_range(0.15..0.3);

    for i in 0..total {
        let t = i as f32 / sr;

        let motor_sig = crusher.tick(motor.tick() * 0.3);

        let click = if (t - next_click).abs() < 0.002 {
            let burst: f32 = rng.gen_range(-1.0..1.0);
            let env = (1.0 - (t - next_click).abs() / 0.002).max(0.0);
            if (t - next_click) > 0.001 {
                next_click += rng.gen_range(click_min..click_max);
            }
            burst * env * 0.5
        } else {
            0.0
        };

        let env = if t < 0.15 { t / 0.15 } else if t > duration - 0.25 { ((duration - t) / 0.25).max(0.0) } else { 1.0 };
        buf[i] = (motor_sig + click) * env * 0.65;
    }

    buf
}

// ─── dos ─────────────────────────────────────────────────────────────────────

fn dos(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => dos_pure_square(&mut rng, sr),
        1 => dos_freq_shifting(&mut rng, sr),
        2 => dos_harmonic_square(&mut rng, sr),
        _ => dos_noise_gated(&mut rng, sr),
    }
}

/// Pure 1-bit square beep pattern
fn dos_pure_square(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let num_beeps = rng.gen_range(2..5);
    let mut beeps: Vec<(f32, f32, f32)> = Vec::new();
    let mut t = 0.0_f32;
    for i in 0..num_beeps {
        let freq = rng.gen_range(700.0..1200.0);
        let len = if i == num_beeps - 1 { rng.gen_range(0.12..0.25) } else { rng.gen_range(0.05..0.1) };
        beeps.push((t, len, freq));
        t += len + rng.gen_range(0.03..0.08);
    }

    let duration = t + 0.1;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 0.0, sr);
    let mut crusher = Bitcrusher::new(1, 1);

    for &(start, len, freq) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.002 { t / 0.002 } else if t > len - 0.002 { ((len - t) / 0.002).max(0.0) } else { 1.0 };
            buf[s + j] = crusher.tick(osc.tick() * env * 0.6);
        }
    }

    buf
}

/// Square beeps with slight frequency ramp, unstable speaker feel
fn dos_freq_shifting(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let num_beeps = rng.gen_range(2..5);
    let mut beeps: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut t = 0.0_f32;
    for i in 0..num_beeps {
        let freq = rng.gen_range(700.0..1200.0);
        let drift = rng.gen_range(-80.0..80.0);
        let len = if i == num_beeps - 1 { rng.gen_range(0.12..0.25) } else { rng.gen_range(0.05..0.1) };
        beeps.push((t, len, freq, drift));
        t += len + rng.gen_range(0.03..0.08);
    }

    let duration = t + 0.1;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 0.0, sr);
    let mut crusher = Bitcrusher::new(1, 1);

    for &(start, len, freq, drift) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let frac = t / len;
            osc.set_freq(freq + drift * frac);
            let env = if t < 0.002 { t / 0.002 } else if t > len - 0.002 { ((len - t) / 0.002).max(0.0) } else { 1.0 };
            buf[s + j] = crusher.tick(osc.tick() * env * 0.6);
        }
    }

    buf
}

/// Two squares octave apart summed then 1-bit clipped
fn dos_harmonic_square(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let num_beeps = rng.gen_range(2..5);
    let mut beeps: Vec<(f32, f32, f32)> = Vec::new();
    let mut t = 0.0_f32;
    for i in 0..num_beeps {
        let freq = rng.gen_range(600.0..1000.0);
        let len = if i == num_beeps - 1 { rng.gen_range(0.12..0.25) } else { rng.gen_range(0.05..0.1) };
        beeps.push((t, len, freq));
        t += len + rng.gen_range(0.03..0.08);
    }

    let duration = t + 0.1;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc1 = Oscillator::new(Waveform::Square, 0.0, sr);
    let mut osc2 = Oscillator::new(Waveform::Square, 0.0, sr);

    for &(start, len, freq) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc1.set_freq(freq);
        osc2.set_freq(freq * 2.0);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let wave = (osc1.tick() * 0.5 + osc2.tick() * 0.3).signum();
            let env = if t < 0.002 { t / 0.002 } else if t > len - 0.002 { ((len - t) / 0.002).max(0.0) } else { 1.0 };
            buf[s + j] = wave * env * 0.55;
        }
    }

    buf
}

/// Square gated by noise, failing speaker effect
fn dos_noise_gated(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let num_beeps = rng.gen_range(2..5);
    let mut beeps: Vec<(f32, f32, f32)> = Vec::new();
    let mut t = 0.0_f32;
    for i in 0..num_beeps {
        let freq = rng.gen_range(700.0..1200.0);
        let len = if i == num_beeps - 1 { rng.gen_range(0.12..0.25) } else { rng.gen_range(0.05..0.1) };
        beeps.push((t, len, freq));
        t += len + rng.gen_range(0.03..0.08);
    }

    let duration = t + 0.1;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 0.0, sr);
    let mut lp = StateVariableFilter::new(FilterMode::Lowpass, rng.gen_range(30.0..80.0), 0.1, sr);
    let gate_threshold = rng.gen_range(0.0..0.3);

    for &(start, len, freq) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let noise: f32 = rng.gen_range(-1.0..1.0);
            let gate = lp.tick(noise * 0.5 + 0.5);
            let gate_val = if gate > gate_threshold { 1.0 } else { rng.gen_range(0.0..0.15) };
            let env = if t < 0.002 { t / 0.002 } else if t > len - 0.002 { ((len - t) / 0.002).max(0.0) } else { 1.0 };
            buf[s + j] = osc.tick() * env * gate_val * 0.55;
        }
    }

    buf
}

// ─── bios_post ───────────────────────────────────────────────────────────────

fn bios_post(sr: f32, seed: u64) -> Vec<f32> {
    let (arch, pseed) = split_seed(seed);
    let mut rng = StdRng::seed_from_u64(pseed);
    match arch % 4 {
        0 => bios_standard_codes(&mut rng, sr),
        1 => bios_multi_freq(&mut rng, sr),
        2 => bios_chirp_codes(&mut rng, sr),
        _ => bios_fm_speaker(&mut rng, sr),
    }
}

/// IBM POST patterns at ~1kHz
fn bios_standard_codes(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let freq = rng.gen_range(900.0..1100.0);

    let pattern_type = rng.gen_range(0..6);
    let mut beeps: Vec<(f32, f32)> = Vec::new();
    match pattern_type {
        0 => beeps.push((0.0, rng.gen_range(0.2..0.4))),
        1 => beeps.push((0.0, rng.gen_range(0.6..1.0))),
        2 => {
            beeps.push((0.0, rng.gen_range(0.6..0.9)));
            beeps.push((1.0, rng.gen_range(0.15..0.25)));
            beeps.push((1.3 + rng.gen_range(0.0..0.2), rng.gen_range(0.15..0.25)));
        }
        3 => {
            for i in 0..3 {
                beeps.push((i as f32 * rng.gen_range(0.3..0.5), rng.gen_range(0.15..0.25)));
            }
        }
        4 => {
            beeps.push((0.0, rng.gen_range(0.15..0.25)));
            beeps.push((rng.gen_range(0.3..0.5), rng.gen_range(0.15..0.25)));
        }
        _ => {
            for i in 0..rng.gen_range(4..8) {
                beeps.push((i as f32 * 0.15, 0.08));
            }
        }
    }

    let duration = beeps.last().map(|(s, l)| s + l + 0.2).unwrap_or(1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, freq, sr);

    for &(start, len) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else if t > len - 0.003 { ((len - t) / 0.003).max(0.0) } else { 1.0 };
            buf[s + j] = osc.tick() * env * 0.5;
        }
    }

    buf
}

/// Each beep at a different pitch
fn bios_multi_freq(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let pattern_type = rng.gen_range(0..4);
    let mut beeps: Vec<(f32, f32, f32)> = Vec::new();
    match pattern_type {
        0 => {
            // 1 beep
            beeps.push((0.0, rng.gen_range(0.2..0.5), rng.gen_range(800.0..1200.0)));
        }
        1 => {
            // 2 beeps different freq
            beeps.push((0.0, rng.gen_range(0.15..0.3), rng.gen_range(900.0..1100.0)));
            beeps.push((rng.gen_range(0.3..0.5), rng.gen_range(0.15..0.3), rng.gen_range(700.0..900.0)));
        }
        2 => {
            // 3 beeps ascending
            let base = rng.gen_range(600.0..800.0);
            for i in 0..3 {
                let freq = base + i as f32 * rng.gen_range(100.0..200.0);
                beeps.push((i as f32 * rng.gen_range(0.25..0.4), rng.gen_range(0.12..0.2), freq));
            }
        }
        _ => {
            // 4+ rapid beeps at different pitches
            let n = rng.gen_range(4..7);
            for i in 0..n {
                let freq = rng.gen_range(700.0..1500.0);
                beeps.push((i as f32 * 0.15, 0.08, freq));
            }
        }
    }

    let duration = beeps.last().map(|(s, l, _)| s + l + 0.2).unwrap_or(1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 1000.0, sr);

    for &(start, len, freq) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        osc.set_freq(freq);
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let env = if t < 0.003 { t / 0.003 } else if t > len - 0.003 { ((len - t) / 0.003).max(0.0) } else { 1.0 };
            buf[s + j] = osc.tick() * env * 0.5;
        }
    }

    buf
}

/// Each beep is a rapid downward chirp, AMI style
fn bios_chirp_codes(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let num_chirps = rng.gen_range(2..6);
    let mut chirps: Vec<(f32, f32, f32, f32)> = Vec::new(); // (start, dur, start_freq, end_freq)
    let mut t = 0.0_f32;
    for _ in 0..num_chirps {
        let start_freq = rng.gen_range(2000.0..3500.0);
        let end_freq = rng.gen_range(500.0..1000.0);
        let dur = rng.gen_range(0.08..0.2);
        chirps.push((t, dur, start_freq, end_freq));
        t += dur + rng.gen_range(0.1..0.3);
    }

    let duration = t + 0.15;
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];
    let mut osc = Oscillator::new(Waveform::Square, 1000.0, sr);

    for &(start, dur, start_freq, end_freq) in &chirps {
        let s = (start * sr) as usize;
        let n = (dur * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let frac = t / dur;
            let freq = start_freq + (end_freq - start_freq) * frac;
            osc.set_freq(freq);
            let env = if t < 0.003 { t / 0.003 } else { (1.0 - frac).powf(0.5) };
            buf[s + j] = osc.tick() * env * 0.5;
        }
    }

    buf
}

/// FmPair low mod index, piezo character, LFO instability
fn bios_fm_speaker(rng: &mut StdRng, sr: f32) -> Vec<f32> {
    let base_freq = rng.gen_range(900.0..1100.0);
    let mod_index = rng.gen_range(0.1..0.4);
    let mut fm = FmPair::new(base_freq, base_freq * rng.gen_range(1.0..2.0), mod_index, sr);
    let lfo_rate = rng.gen_range(3.0..8.0);
    let lfo_depth = rng.gen_range(10.0..40.0);
    let mut lfo = Oscillator::new(Waveform::Sine, lfo_rate, sr);

    let pattern_type = rng.gen_range(0..4);
    let mut beeps: Vec<(f32, f32)> = Vec::new();
    match pattern_type {
        0 => beeps.push((0.0, rng.gen_range(0.2..0.5))),
        1 => {
            beeps.push((0.0, rng.gen_range(0.5..0.8)));
            beeps.push((rng.gen_range(0.9..1.2), rng.gen_range(0.15..0.25)));
        }
        2 => {
            for i in 0..3 {
                beeps.push((i as f32 * rng.gen_range(0.25..0.4), rng.gen_range(0.1..0.2)));
            }
        }
        _ => {
            for i in 0..rng.gen_range(4..7) {
                beeps.push((i as f32 * 0.15, 0.08));
            }
        }
    }

    let duration = beeps.last().map(|(s, l)| s + l + 0.2).unwrap_or(1.0);
    let total = (sr * duration) as usize;
    let mut buf = vec![0.0; total];

    for &(start, len) in &beeps {
        let s = (start * sr) as usize;
        let n = (len * sr) as usize;
        for j in 0..n {
            if s + j >= total { break; }
            let t = j as f32 / sr;
            let wobble = lfo.tick() * lfo_depth;
            fm.set_carrier_freq(base_freq + wobble);
            let env = if t < 0.003 { t / 0.003 } else if t > len - 0.003 { ((len - t) / 0.003).max(0.0) } else { 1.0 };
            buf[s + j] = fm.tick() * env * 0.5;
        }
    }

    buf
}
