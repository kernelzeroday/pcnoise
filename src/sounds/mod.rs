pub mod ambient;
pub mod boot;
pub mod classic;
pub mod musical;
pub mod scifi;

pub struct SoundDef {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub render: fn(f32) -> Vec<f32>,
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

pub fn render_sound(name: &str, sample_rate: f32) -> Vec<f32> {
    for def in registry() {
        if def.name == name {
            return (def.render)(sample_rate);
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

pub fn _list_categories() -> Vec<&'static str> {
    let mut cats: Vec<&'static str> = registry().iter().map(|d| d.category).collect();
    cats.sort();
    cats.dedup();
    cats
}
