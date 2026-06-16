# pcnoise

Procedural computer noise synthesizer. Generates beeps, whistles, modem handshakes, scanner sweeps, and digital artifacts — the sounds of CRT monitors, cyberdecks, and 90s sci-fi terminals. Everything is synthesized from scratch in Rust. No samples, no audio files, no external DSP libraries.

Every sound is **nondeterministic** — each play produces a unique variant. Pass `--seed` for reproducible output. Each of the 36 sounds has **4 structurally different synthesis architectures** (144 total), randomly selected per invocation. A "beep" might be a sine pip, a square-wave chirp, an FM bell sting, or a bandpass noise burst.

## Install

```
cargo install --path .
```

Or build and run directly:

```
cargo run --release -- play beep
```

## Usage

```
pcnoise play <sound> [-v 0.8] [-s 42] [-o out.wav]
pcnoise list
pcnoise demo
pcnoise random
pcnoise scene <name> [-o out.wav]
pcnoise generate [--seed 42] [-d 10] [-o out.wav]
pcnoise analyze <file.mp3> [-p] [--compare <sound>]
```

### Play a sound

```
pcnoise play beep              # different every time
pcnoise play beep              # different again
pcnoise play beep --seed 42    # reproducible
pcnoise play beep --seed 42    # identical to above
pcnoise play hack -v 0.5       # half volume
pcnoise play sonar -o ping.wav # render to WAV file
```

### Scenes

Composed multi-sound sequences mixed on a timeline:

```
pcnoise scene hacking       # typing → scanning → decryption → access granted
pcnoise scene bootup        # POST → floppy → BIOS → modem
pcnoise scene cyberdeck     # boot → dialup → download → decrypt → access
pcnoise scene deep_space    # void drone → sonar → incoming → static
pcnoise scene control_room  # server hum → typing → beeps → alert
```

### Generative mode

Picks random sounds, layers them with random timing/pitch/gain, applies fade envelope. Seed makes it reproducible and shareable:

```
pcnoise generate                     # random composition, 10s
pcnoise generate --seed 1337 -d 15   # reproducible 15-second piece
pcnoise generate -o composition.wav  # render to file
```

### Spectral analysis

Decode and FFT-analyze any audio file. Compare against pcnoise presets:

```
pcnoise analyze startup.mp3
pcnoise analyze startup.mp3 --play
pcnoise analyze startup.mp3 --compare gameboy
```

## Sounds

### classic

| Sound | Description |
|-------|-------------|
| `boot` | BIOS-style startup sequence — ascending tones with digital chirps |
| `modem` | Dial-up modem handshake negotiation |
| `scan` | Sci-fi radar/scanner frequency sweep |
| `beep` | Sharp terminal acknowledge beep |
| `burst` | Rapid data transmission burst |
| `glitch` | Digital corruption / buffer overflow artifact |
| `hum` | CRT monitor electromagnetic hum |
| `alarm` | Retro warning klaxon |
| `power` | System power-up capacitor charge |
| `transmit` | Encoded signal transmission |
| `decrypt` | Data decryption processing sequence |
| `sonar` | Sonar ping with reverb tail |

### boot

| Sound | Description |
|-------|-------------|
| `gameboy` | Descending arpeggio — square wave chip sound |
| `playstation` | Ethereal pad swell with deep bass and reverb wash |
| `dreamcast` | Warm bass tone building with harmonic shimmer |
| `dialup` | Extended modem handshake — 6-phase negotiation |
| `floppy` | Floppy disk seek — stepper motor and spindle |
| `dos` | PC speaker beep pattern |
| `bios_post` | POST diagnostic beep codes |

### scifi

| Sound | Description |
|-------|-------------|
| `access_granted` | Authentication success — rising confirmation tones |
| `access_denied` | Authentication failure — harsh descending buzz |
| `typing` | Rapid CRT terminal keystrokes |
| `scroll` | Data lines scrolling past a terminal |
| `download` | File transfer progress pips |
| `hack` | Hacking the mainframe — typing to breach |
| `alert_red` | Critical system failure klaxon |
| `incoming` | Incoming transmission notification |
| `lock_on` | Targeting acquisition lock |
| `charge_beam` | Energy weapon charging sequence |

### ambient

| Sound | Description |
|-------|-------------|
| `server_room` | Layered datacenter — fans, drives, status beeps |
| `static` | TV/radio static with occasional signal fragments |
| `interference` | EMI noise patterns near a CRT |
| `void` | Deep space ambient drone |

### musical

| Sound | Description |
|-------|-------------|
| `arpeggio` | Chip-tune rapid arpeggio — random key and style |
| `chord` | Retro synth pad — random voicing and timbre |
| `bassline` | Acid bass sequence — random pattern and character |

## Archetypes

Each sound has 4 synthesis architectures. The seed's low byte selects which one fires. Examples:

**beep** — A: pure sine pip, B: square-wave chirp with bitcrush, C: FM bell sting (3:1 ratio), D: bandpass-filtered noise burst

**hack** — A: typing→pips→burst→success chord, B: all-FM escalation, C: noise through narrowing bandpass→pure tone, D: progressive bitcrush cascade (12-bit→4-bit→clean)

**sonar** — A: classic sine ping + reverb tail, B: FM bell (1:2.76 ratio) + Schroeder reverb, C: bandpass-filtered impulse + reverb, D: dual detuned sines (beating) + feedback delay

**bassline** — A: filtered saw + resonant SVF (classic 303), B: square sub-bass + heavy distortion, C: FM synthesis with accent-driven modulation, D: pulse-width modulation with duty envelope

## DSP engine

All synthesis is hand-rolled — no external audio processing libraries:

- **Oscillators**: sine, square, sawtooth, triangle, pulse (variable duty), white noise
- **Filters**: Zavalishin state-variable filter (LP/HP/BP), one-pole lowpass
- **Effects**: delay line, feedback delay, Schroeder reverb (4 comb + 2 allpass), chorus/flanger, soft-clip distortion, bitcrusher (bit depth + rate reduction), ring modulator
- **Synthesis**: FM operator pairs (carrier + modulator), frequency sweeps (linear/logarithmic)
- **Envelopes**: ADSR, percussive, swell, linear
- **Utilities**: parameter smoother (click-free transitions), audio buffer mixer, WAV file writer
- **Analysis**: 4096-point FFT with Hann windowing, spectral peak detection, note identification, spectral comparison (cosine similarity)

## Architecture

```
src/
  main.rs              CLI entry point + audio playback via cpal
  synth.rs             Legacy DSP primitives
  analyze.rs           FFT spectral analysis + comparison
  output.rs            16-bit PCM WAV writer
  mixer.rs             Audio buffer mixing + pitch shifting
  scene.rs             Scene composition system (5 built-in scenes)
  generate.rs          Seeded generative composition engine
  dsp/
    mod.rs             DspNode trait + DspChain
    oscillator.rs      Oscillator + Waveform enum + LFO
    envelope.rs        Envelope shapes (ADSR, percussive, swell)
    filter.rs          State-variable filter + one-pole filter
    effects.rs         Delay, reverb, distortion, bitcrusher, ring mod
    fm.rs              FM synthesis operators
    chorus.rs          Chorus / flanger
    smooth.rs          Parameter smoother
  sounds/
    mod.rs             Sound registry + split_seed + shared helpers
    classic.rs         12 sounds × 4 archetypes
    boot.rs            7 sounds × 4 archetypes
    scifi.rs           10 sounds × 4 archetypes
    ambient.rs         4 sounds × 4 archetypes
    musical.rs         3 sounds × 4 archetypes
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| `cpal` | Cross-platform audio output |
| `clap` | CLI argument parsing |
| `rand` | Seeded random number generation |
| `rustfft` | FFT for spectral analysis |
| `symphonia` | Audio file decoding (mp3, wav, ogg, aac) |

All DSP and synthesis code is original — zero audio processing dependencies.

## License

MIT
