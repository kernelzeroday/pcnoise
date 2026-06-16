use rustfft::{num_complex::Complex, FftPlanner};
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[allow(dead_code)]
pub struct AnalysisResult {
    pub sample_rate: u32,
    pub duration_secs: f32,
    pub total_samples: usize,
    pub channels: usize,
    pub peak_amplitude: f32,
    pub rms: f32,
    pub spectral_peaks: Vec<(f32, f32)>, // (frequency_hz, magnitude_db)
    pub spectral_centroid: f32,
    pub spectral_bins: Vec<(f32, f32)>, // full spectrum for display
}

pub fn decode_audio(path: &Path) -> Result<(Vec<f32>, u32, usize), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("cannot open file: {}", e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("unsupported format: {}", e))?;

    let mut format = probed.format;
    let track = format.default_track().ok_or("no audio track found")?;
    let track_id = track.id;
    let sample_rate = track
        .codec_params
        .sample_rate
        .ok_or("unknown sample rate")?;
    let channels = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(1);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("codec error: {}", e))?;

    let mut samples: Vec<f32> = Vec::new();

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(symphonia::core::errors::Error::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(_) => break,
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(_) => continue,
        };

        let spec = *decoded.spec();
        let num_frames = decoded.capacity();
        let mut sample_buf = SampleBuffer::<f32>::new(num_frames as u64, spec);
        sample_buf.copy_interleaved_ref(decoded);

        // Mix to mono
        let interleaved = sample_buf.samples();
        let ch = spec.channels.count();
        for frame_idx in 0..(interleaved.len() / ch) {
            let mut sum = 0.0;
            for c in 0..ch {
                sum += interleaved[frame_idx * ch + c];
            }
            samples.push(sum / ch as f32);
        }
    }

    Ok((samples, sample_rate, channels))
}

pub fn analyze(samples: &[f32], sample_rate: u32) -> AnalysisResult {
    let total_samples = samples.len();
    let duration_secs = total_samples as f32 / sample_rate as f32;

    let peak_amplitude = samples.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / total_samples as f32).sqrt();

    // FFT analysis — use a window from the loudest portion
    let fft_size = 4096;
    let (spectral_peaks, spectral_centroid, spectral_bins) = if total_samples >= fft_size {
        // Find the loudest window
        let window_start = find_loudest_window(samples, fft_size);
        let window = &samples[window_start..window_start + fft_size];

        // Apply Hann window
        let windowed: Vec<f32> = window
            .iter()
            .enumerate()
            .map(|(i, &s)| {
                let w = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / fft_size as f32).cos());
                s * w
            })
            .collect();

        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);
        let mut buffer: Vec<Complex<f32>> = windowed
            .iter()
            .map(|&s| Complex { re: s, im: 0.0 })
            .collect();

        fft.process(&mut buffer);

        let bin_resolution = sample_rate as f32 / fft_size as f32;
        let nyquist_bins = fft_size / 2;

        // Convert to magnitude in dB
        let magnitudes: Vec<(f32, f32)> = (0..nyquist_bins)
            .map(|i| {
                let freq = i as f32 * bin_resolution;
                let mag = buffer[i].norm() / fft_size as f32;
                let db = if mag > 1e-10 {
                    20.0 * mag.log10()
                } else {
                    -200.0
                };
                (freq, db)
            })
            .collect();

        // Find peaks (local maxima above threshold)
        let max_db = magnitudes
            .iter()
            .map(|(_, db)| *db)
            .fold(f32::NEG_INFINITY, f32::max);
        let threshold = max_db - 40.0;

        let mut peaks: Vec<(f32, f32)> = Vec::new();
        for i in 2..magnitudes.len() - 2 {
            let (freq, db) = magnitudes[i];
            if db > threshold
                && db >= magnitudes[i - 1].1
                && db >= magnitudes[i + 1].1
                && db >= magnitudes[i - 2].1
                && db >= magnitudes[i + 2].1
                && freq > 20.0
            {
                peaks.push((freq, db));
            }
        }
        peaks.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        peaks.truncate(16);
        peaks.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        // Spectral centroid
        let total_energy: f32 = magnitudes
            .iter()
            .map(|(_, db)| 10.0_f32.powf(*db / 20.0))
            .sum();
        let centroid = if total_energy > 0.0 {
            magnitudes
                .iter()
                .map(|(f, db)| f * 10.0_f32.powf(*db / 20.0))
                .sum::<f32>()
                / total_energy
        } else {
            0.0
        };

        (peaks, centroid, magnitudes)
    } else {
        (vec![], 0.0, vec![])
    };

    AnalysisResult {
        sample_rate,
        duration_secs,
        total_samples,
        channels: 1,
        peak_amplitude,
        rms,
        spectral_peaks,
        spectral_centroid,
        spectral_bins,
    }
}

fn find_loudest_window(samples: &[f32], window_size: usize) -> usize {
    let hop = window_size / 4;
    let mut best_start = 0;
    let mut best_energy = 0.0_f32;

    let mut start = 0;
    while start + window_size <= samples.len() {
        let energy: f32 = samples[start..start + window_size]
            .iter()
            .map(|s| s * s)
            .sum();
        if energy > best_energy {
            best_energy = energy;
            best_start = start;
        }
        start += hop;
    }
    best_start
}

pub fn print_analysis(result: &AnalysisResult, path: &str) {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║  pcnoise spectral analysis                                 ║");
    println!("╠══════════════════════════════════════════════════════════════╣");
    println!("║  file: {:<53}║", truncate_str(path, 53));
    println!(
        "║  duration: {:.2}s  |  rate: {}Hz  |  samples: {:<14}║",
        result.duration_secs,
        result.sample_rate,
        result.total_samples
    );
    println!(
        "║  peak: {:.4}  |  RMS: {:.4}  |  centroid: {:.0}Hz{:<12}║",
        result.peak_amplitude, result.rms, result.spectral_centroid, ""
    );
    println!("╠══════════════════════════════════════════════════════════════╣");

    if !result.spectral_peaks.is_empty() {
        println!("║  dominant frequencies:                                      ║");
        for (freq, db) in &result.spectral_peaks {
            let bar_len = ((db + 100.0) * 0.4).max(0.0).min(30.0) as usize;
            let bar: String = "█".repeat(bar_len);
            let note = freq_to_note(*freq);
            println!(
                "║  {:>7.1}Hz ({:<4}) {:>6.1}dB  {:<30}║",
                freq, note, db, bar
            );
        }
    }

    println!("╠══════════════════════════════════════════════════════════════╣");
    println!("║  spectrum:                                                  ║");
    print_spectrum_graph(&result.spectral_bins);
    println!("╚══════════════════════════════════════════════════════════════╝");
}

fn print_spectrum_graph(bins: &[(f32, f32)]) {
    if bins.is_empty() {
        println!("║  (no spectral data)                                         ║");
        return;
    }

    let display_width = 58;
    let rows = 12;

    // Logarithmic frequency bucketing from 20Hz to 20kHz
    let min_log = 20.0_f32.log2();
    let max_log = 20000.0_f32.log2();

    let mut buckets = vec![f32::NEG_INFINITY; display_width];
    for &(freq, db) in bins {
        if freq < 20.0 || freq > 20000.0 {
            continue;
        }
        let log_pos = (freq.log2() - min_log) / (max_log - min_log);
        let bucket = (log_pos * display_width as f32) as usize;
        if bucket < display_width {
            buckets[bucket] = buckets[bucket].max(db);
        }
    }

    let max_db = buckets
        .iter()
        .copied()
        .filter(|d| d.is_finite())
        .fold(f32::NEG_INFINITY, f32::max);
    let min_db = max_db - 60.0;

    let blocks = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

    for row in (0..rows).rev() {
        let row_min = min_db + (max_db - min_db) * row as f32 / rows as f32;
        let row_max = min_db + (max_db - min_db) * (row + 1) as f32 / rows as f32;
        let mut line = String::new();
        for &db in &buckets {
            if !db.is_finite() || db < row_min {
                line.push(' ');
            } else if db >= row_max {
                line.push('█');
            } else {
                let frac = (db - row_min) / (row_max - row_min);
                let idx = (frac * 8.0) as usize;
                line.push(blocks[idx.min(8)]);
            }
        }
        println!("║  {:<58}║", line);
    }
    println!("║  20Hz              200Hz           2kHz            20kHz  ║");
}

fn freq_to_note(freq: f32) -> String {
    if freq < 16.0 {
        return "---".to_string();
    }
    let notes = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let semitones = 12.0 * (freq / 440.0).log2() + 69.0;
    let note_idx = semitones.round() as i32;
    if note_idx < 0 || note_idx > 127 {
        return "---".to_string();
    }
    let octave = note_idx / 12 - 1;
    let name = notes[note_idx as usize % 12];
    format!("{}{}", name, octave)
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        let start = s.len() - (max_len - 3);
        format!("...{}", &s[start..])
    }
}

pub struct ComparisonResult {
    pub centroid_diff_hz: f32,
    pub rms_diff: f32,
    pub peak_overlap_score: f32,
    pub spectral_similarity: f32,
}

pub fn compare(a: &AnalysisResult, b: &AnalysisResult) -> ComparisonResult {
    let centroid_diff_hz = (a.spectral_centroid - b.spectral_centroid).abs();
    let rms_diff = (a.rms - b.rms).abs();

    // Peak frequency overlap: how many peaks in A have a close match in B
    let tolerance_hz = 50.0;
    let mut matches = 0;
    let total = a.spectral_peaks.len().max(1);
    for &(freq_a, _) in &a.spectral_peaks {
        if b.spectral_peaks.iter().any(|&(freq_b, _)| (freq_a - freq_b).abs() < tolerance_hz) {
            matches += 1;
        }
    }
    let peak_overlap_score = matches as f32 / total as f32;

    // Cosine similarity of spectral magnitude vectors (log-bucketed)
    let num_buckets = 64;
    let min_log = 20.0_f32.log2();
    let max_log = 20000.0_f32.log2();

    let bucket_spectrum = |bins: &[(f32, f32)]| -> Vec<f32> {
        let mut buckets = vec![0.0_f32; num_buckets];
        for &(freq, db) in bins {
            if freq < 20.0 || freq > 20000.0 { continue; }
            let log_pos = (freq.log2() - min_log) / (max_log - min_log);
            let idx = (log_pos * num_buckets as f32) as usize;
            if idx < num_buckets {
                let mag = 10.0_f32.powf(db / 20.0);
                buckets[idx] = buckets[idx].max(mag);
            }
        }
        buckets
    };

    let vec_a = bucket_spectrum(&a.spectral_bins);
    let vec_b = bucket_spectrum(&b.spectral_bins);

    let dot: f32 = vec_a.iter().zip(vec_b.iter()).map(|(a, b)| a * b).sum();
    let mag_a: f32 = vec_a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = vec_b.iter().map(|x| x * x).sum::<f32>().sqrt();
    let spectral_similarity = if mag_a > 0.0 && mag_b > 0.0 {
        (dot / (mag_a * mag_b)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    ComparisonResult {
        centroid_diff_hz,
        rms_diff,
        peak_overlap_score,
        spectral_similarity,
    }
}

pub fn print_comparison(result: &ComparisonResult, name_a: &str, name_b: &str) {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║  pcnoise spectral comparison                               ║");
    println!("╠══════════════════════════════════════════════════════════════╣");
    println!("║  A: {:<56}║", truncate_str(name_a, 56));
    println!("║  B: {:<56}║", truncate_str(name_b, 56));
    println!("╠══════════════════════════════════════════════════════════════╣");

    let sim_bar_len = (result.spectral_similarity * 40.0) as usize;
    let sim_bar: String = "█".repeat(sim_bar_len);
    println!("║  spectral similarity:  {:.1}%  {:<30}║",
        result.spectral_similarity * 100.0, sim_bar);

    let overlap_bar_len = (result.peak_overlap_score * 40.0) as usize;
    let overlap_bar: String = "█".repeat(overlap_bar_len);
    println!("║  peak freq overlap:    {:.1}%  {:<30}║",
        result.peak_overlap_score * 100.0, overlap_bar);

    println!("║  centroid difference:  {:.0}Hz{:<36}║",
        result.centroid_diff_hz, "");
    println!("║  RMS difference:       {:.4}{:<36}║",
        result.rms_diff, "");
    println!("╚══════════════════════════════════════════════════════════════╝");
}
