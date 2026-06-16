pub mod ambient;
pub mod boot;
pub mod classic;
pub mod musical;
pub mod scifi;

pub struct SoundDef {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub render: fn(f32, u64) -> Vec<f32>,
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
