mod analyze;
mod dsp;
mod generate;
mod mixer;
mod output;
mod scene;
mod sounds;
mod synth;

use clap::{Parser, Subcommand};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rand::Rng;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "pcnoise")]
#[command(about = "Retrofuture computer noise synthesizer — beeps, whistles, and digital artifacts from a 90s cyberdeck")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Play a sound effect
    Play {
        /// Name of the sound to play
        sound: String,

        /// Volume (0.0 to 1.0)
        #[arg(short, long, default_value_t = 0.8)]
        volume: f32,

        /// Seed for reproducible output (random if omitted)
        #[arg(short, long)]
        seed: Option<u64>,

        /// Write to WAV file instead of playing
        #[arg(short, long)]
        output: Option<String>,
    },
    /// List all available sounds and scenes
    List,
    /// Play all sounds in sequence
    Demo,
    /// Play a random sound
    Random,
    /// Play a composed scene (layered sounds)
    Scene {
        /// Name of the scene to play
        name: Option<String>,

        /// List all available scenes
        #[arg(short, long)]
        list: bool,

        /// Volume (0.0 to 1.0)
        #[arg(short, long, default_value_t = 0.8)]
        volume: f32,

        /// Write to WAV file instead of playing
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Generate a unique composition from a seed
    Generate {
        /// Seed for reproducible generation (random if omitted)
        #[arg(short, long)]
        seed: Option<u64>,

        /// Duration in seconds
        #[arg(short, long, default_value_t = 10.0)]
        duration: f32,

        /// Volume (0.0 to 1.0)
        #[arg(short, long, default_value_t = 0.8)]
        volume: f32,

        /// Write to WAV file instead of playing
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Spectral analysis of an audio file
    Analyze {
        /// Path to an audio file (mp3, wav, ogg, etc.)
        path: String,

        /// Also play the file after analysis
        #[arg(short, long)]
        play: bool,

        /// Compare against a pcnoise sound preset
        #[arg(short, long)]
        compare: Option<String>,
    },
}

fn play_samples(samples: &[f32], volume: f32) {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .expect("no output device available");
    let config = device
        .default_output_config()
        .expect("no default output config");

    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;

    let resampled = if (sample_rate - 44100.0).abs() > 1.0 {
        resample(samples, 44100.0, sample_rate)
    } else {
        samples.to_vec()
    };

    let data = Arc::new(resampled);
    let pos = Arc::new(AtomicUsize::new(0));

    let data_clone = Arc::clone(&data);
    let pos_clone = Arc::clone(&pos);

    let stream = device
        .build_output_stream(
            &config.into(),
            move |output: &mut [f32], _: &cpal::OutputCallbackInfo| {
                for frame in output.chunks_mut(channels) {
                    let idx = pos_clone.fetch_add(1, Ordering::Relaxed);
                    let sample = if idx < data_clone.len() {
                        data_clone[idx] * volume
                    } else {
                        0.0
                    };
                    for s in frame.iter_mut() {
                        *s = sample;
                    }
                }
            },
            |err| eprintln!("audio stream error: {}", err),
            None,
        )
        .expect("failed to build output stream");

    stream.play().expect("failed to play stream");

    let total_samples = data.len();
    let duration_secs = total_samples as f64 / sample_rate as f64;
    std::thread::sleep(std::time::Duration::from_secs_f64(duration_secs + 0.1));
}

fn resample(input: &[f32], from_rate: f32, to_rate: f32) -> Vec<f32> {
    let ratio = to_rate / from_rate;
    let out_len = (input.len() as f32 * ratio) as usize;
    let mut output = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f32 / ratio;
        let idx = src_pos as usize;
        let frac = src_pos - idx as f32;
        let a = input.get(idx).copied().unwrap_or(0.0);
        let b = input.get(idx + 1).copied().unwrap_or(a);
        output.push(a + (b - a) * frac);
    }
    output
}

fn output_or_play(samples: &[f32], volume: f32, output_path: Option<String>) {
    if let Some(path) = output_path {
        let scaled: Vec<f32> = samples.iter().map(|s| s * volume).collect();
        match output::write_wav(std::path::Path::new(&path), &scaled, 44100) {
            Ok(()) => println!("wrote {}", path),
            Err(e) => {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        play_samples(samples, volume);
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Play {
            sound,
            volume,
            seed,
            output: output_path,
        } => {
            let volume = volume.clamp(0.0, 1.0);
            let samples = sounds::render_sound(&sound, 44100.0, seed);
            if samples.is_empty() {
                eprintln!("unknown sound: '{}'\n", sound);
                eprintln!("available sounds:");
                for (name, _cat, desc) in sounds::list_sounds() {
                    eprintln!("  {:<16} {}", name, desc);
                }
                std::process::exit(1);
            }
            output_or_play(&samples, volume, output_path);
        }
        Commands::List => {
            println!("pcnoise — available sounds:\n");
            let mut current_cat = "";
            for (name, cat, desc) in sounds::list_sounds() {
                if cat != current_cat {
                    if !current_cat.is_empty() {
                        println!();
                    }
                    println!("  [{}]", cat);
                    current_cat = cat;
                }
                println!("    {:<16} {}", name, desc);
            }
            println!("\n  scenes:");
            for s in scene::list_scenes() {
                println!("    {:<16} {}", s.name, s.description);
            }
            println!("\nusage: pcnoise play <sound> [-v 0.8] [-o out.wav]");
            println!("       pcnoise scene <name>");
            println!("       pcnoise generate [--seed 42]");
        }
        Commands::Demo => {
            println!("pcnoise — demo mode\n");
            for (name, cat, desc) in sounds::list_sounds() {
                println!("▸ [{}] {} — {}", cat, name, desc);
                let samples = sounds::render_sound(name, 44100.0, None);
                play_samples(&samples, 0.8);
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
            println!("\ndone.");
        }
        Commands::Random => {
            let all = sounds::list_sounds();
            if all.is_empty() {
                eprintln!("no sounds available");
                std::process::exit(1);
            }
            let idx = rand::thread_rng().gen_range(0..all.len());
            let (name, cat, desc) = all[idx];
            println!("▸ [{}] {} — {}", cat, name, desc);
            let samples = sounds::render_sound(name, 44100.0, None);
            play_samples(&samples, 0.8);
        }
        Commands::Scene {
            name,
            list,
            volume,
            output: output_path,
        } => {
            if list || name.is_none() {
                println!("pcnoise — available scenes:\n");
                for s in scene::list_scenes() {
                    println!("  {:<16} {}", s.name, s.description);
                }
                if name.is_none() && !list {
                    println!("\nusage: pcnoise scene <name> [-v 0.8] [-o out.wav]");
                }
                return;
            }
            let scene_name = name.unwrap();
            match scene::find_scene(&scene_name) {
                Some(s) => {
                    println!("▸ scene: {} — {}", s.name, s.description);
                    let samples = s.render(44100.0);
                    output_or_play(&samples, volume.clamp(0.0, 1.0), output_path);
                }
                None => {
                    eprintln!("unknown scene: '{}'\n", scene_name);
                    eprintln!("available scenes:");
                    for s in scene::list_scenes() {
                        eprintln!("  {:<16} {}", s.name, s.description);
                    }
                    std::process::exit(1);
                }
            }
        }
        Commands::Generate {
            seed,
            duration,
            volume,
            output: output_path,
        } => {
            let seed = seed.unwrap_or_else(|| rand::thread_rng().r#gen());
            let duration = duration.clamp(1.0, 60.0);
            println!("▸ generating composition (seed: {}, {:.1}s)", seed, duration);
            let samples = generate::generate(seed, duration, 44100.0);
            output_or_play(&samples, volume.clamp(0.0, 1.0), output_path);
        }
        Commands::Analyze { path, play, compare } => {
            let file_path = std::path::Path::new(&path);
            if !file_path.exists() {
                eprintln!("file not found: {}", path);
                std::process::exit(1);
            }

            let (samples, sample_rate, _channels) = match analyze::decode_audio(file_path) {
                Ok(data) => data,
                Err(e) => {
                    eprintln!("decode error: {}", e);
                    std::process::exit(1);
                }
            };

            let result = analyze::analyze(&samples, sample_rate);
            analyze::print_analysis(&result, &path);

            if let Some(ref sound_name) = compare {
                let preset_samples = sounds::render_sound(sound_name, 44100.0, None);
                if preset_samples.is_empty() {
                    eprintln!("\nunknown sound for comparison: '{}'", sound_name);
                } else {
                    let preset_result = analyze::analyze(&preset_samples, 44100);
                    println!();
                    analyze::print_analysis(&preset_result, &format!("pcnoise:{}", sound_name));
                    println!();
                    let cmp = analyze::compare(&result, &preset_result);
                    analyze::print_comparison(&cmp, &path, &format!("pcnoise:{}", sound_name));
                }
            }

            if play {
                println!("\nplaying...");
                play_samples(&samples, 0.8);
            }
        }
    }
}
