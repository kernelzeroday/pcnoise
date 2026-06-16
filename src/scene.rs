use crate::mixer::{AudioBuffer, pitch_shift};
use crate::sounds;

pub struct SceneElement {
    pub sound_name: &'static str,
    pub start_time: f32,
    pub gain: f32,
    pub pitch: f32,
}

pub struct Scene {
    pub name: &'static str,
    pub description: &'static str,
    pub elements: &'static [SceneElement],
}

impl Scene {
    pub fn render(&self, sample_rate: f32) -> Vec<f32> {
        let mut buffer = AudioBuffer::new(sample_rate);

        for elem in self.elements {
            let raw = sounds::render_sound(elem.sound_name, sample_rate, None);
            if raw.is_empty() { continue; }

            let pitched = if (elem.pitch - 1.0).abs() > 0.001 {
                pitch_shift(&raw, elem.pitch)
            } else {
                raw
            };

            let offset = (elem.start_time * sample_rate) as usize;
            buffer.mix_into(&pitched, offset, elem.gain);
        }

        buffer.normalize();
        buffer.samples
    }
}

pub fn list_scenes() -> &'static [Scene] {
    SCENES
}

pub fn find_scene(name: &str) -> Option<&'static Scene> {
    SCENES.iter().find(|s| s.name == name)
}

static SCENES: &[Scene] = &[
    Scene {
        name: "hacking",
        description: "Terminal breach — typing, scanning, decryption, access",
        elements: &[
            SceneElement { sound_name: "typing", start_time: 0.0, gain: 0.7, pitch: 1.0 },
            SceneElement { sound_name: "scroll", start_time: 0.8, gain: 0.4, pitch: 1.0 },
            SceneElement { sound_name: "decrypt", start_time: 1.5, gain: 0.6, pitch: 1.0 },
            SceneElement { sound_name: "access_granted", start_time: 4.2, gain: 0.8, pitch: 1.0 },
        ],
    },
    Scene {
        name: "bootup",
        description: "Cold boot to network — POST, floppy, BIOS, modem",
        elements: &[
            SceneElement { sound_name: "bios_post", start_time: 0.0, gain: 0.8, pitch: 1.0 },
            SceneElement { sound_name: "floppy", start_time: 1.2, gain: 0.5, pitch: 1.0 },
            SceneElement { sound_name: "boot", start_time: 2.5, gain: 0.7, pitch: 1.0 },
            SceneElement { sound_name: "hum", start_time: 3.0, gain: 0.2, pitch: 1.0 },
            SceneElement { sound_name: "modem", start_time: 5.0, gain: 0.6, pitch: 1.0 },
        ],
    },
    Scene {
        name: "control_room",
        description: "Operating a console — server hum, typing, alerts",
        elements: &[
            SceneElement { sound_name: "server_room", start_time: 0.0, gain: 0.4, pitch: 1.0 },
            SceneElement { sound_name: "typing", start_time: 1.0, gain: 0.5, pitch: 1.0 },
            SceneElement { sound_name: "beep", start_time: 3.5, gain: 0.5, pitch: 1.0 },
            SceneElement { sound_name: "download", start_time: 4.0, gain: 0.4, pitch: 1.0 },
            SceneElement { sound_name: "alert_red", start_time: 6.0, gain: 0.6, pitch: 1.0 },
        ],
    },
    Scene {
        name: "deep_space",
        description: "Void of space — ambient drone, sonar, transmissions",
        elements: &[
            SceneElement { sound_name: "void", start_time: 0.0, gain: 0.6, pitch: 1.0 },
            SceneElement { sound_name: "sonar", start_time: 2.0, gain: 0.4, pitch: 0.8 },
            SceneElement { sound_name: "incoming", start_time: 5.0, gain: 0.5, pitch: 1.0 },
            SceneElement { sound_name: "static", start_time: 6.5, gain: 0.3, pitch: 1.0 },
        ],
    },
    Scene {
        name: "cyberdeck",
        description: "Jacking in — boot sequence to full network access",
        elements: &[
            SceneElement { sound_name: "dos", start_time: 0.0, gain: 0.6, pitch: 1.0 },
            SceneElement { sound_name: "boot", start_time: 0.8, gain: 0.5, pitch: 1.0 },
            SceneElement { sound_name: "power", start_time: 1.5, gain: 0.4, pitch: 1.0 },
            SceneElement { sound_name: "dialup", start_time: 3.5, gain: 0.6, pitch: 1.0 },
            SceneElement { sound_name: "download", start_time: 9.0, gain: 0.4, pitch: 1.0 },
            SceneElement { sound_name: "decrypt", start_time: 10.5, gain: 0.5, pitch: 1.0 },
            SceneElement { sound_name: "access_granted", start_time: 13.0, gain: 0.8, pitch: 1.0 },
        ],
    },
];
