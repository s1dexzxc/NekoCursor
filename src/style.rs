use serde::{Deserialize, Serialize};
use crate::maths::{random, V4};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animal { Cat = 0, Fox = 1, Bunny = 2, Bear = 3, Dog = 4, Picture = 5 }
impl Animal {
    pub const ALL: [Animal; 6] = [Self::Cat, Self::Fox, Self::Bunny, Self::Bear, Self::Dog, Self::Picture];
    pub fn label(self) -> &'static str { match self { Self::Cat => "Cat", Self::Fox => "Fox", Self::Bunny => "Bunny", Self::Bear => "Bear", Self::Dog => "Dog", Self::Picture => "Picture" } }
    pub fn word(self) -> &'static str { match self { Self::Cat => "MEOW!", Self::Fox => "YIP!", Self::Bunny => "SQUEAK!", Self::Bear => "ROAR!", Self::Dog => "WOOF!", Self::Picture => "HEY!" } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern { Solid = 0, Tabby = 1, Tuxedo = 2, Patches = 3, Points = 4, Spots = 5 }
impl Pattern {
    pub const ALL: [Pattern; 6] = [Self::Solid, Self::Tabby, Self::Tuxedo, Self::Patches, Self::Points, Self::Spots];
    pub fn label(self) -> &'static str { match self { Self::Solid => "Solid", Self::Tabby => "Tabby", Self::Tuxedo => "Tuxedo", Self::Patches => "Patches", Self::Points => "Points", Self::Spots => "Spots" } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accessory { None = 0, Collar = 1, Bow = 2, Santa = 3, Crown = 4, Glasses = 5, Halo = 6 }
impl Accessory {
    pub const ALL: [Accessory; 7] = [Self::None, Self::Collar, Self::Bow, Self::Santa, Self::Crown, Self::Glasses, Self::Halo];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Collar => "Collar",
            Self::Bow => "Bow",
            Self::Santa => "Santa hat",
            Self::Crown => "Crown",
            Self::Glasses => "Glasses",
            Self::Halo => "Halo",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub id: String, pub name: String, pub animal: Animal, pub pattern: Pattern,
    pub fur: String, pub fur2: String, pub eye: String, pub pupil: String,
    pub pupil_size: f32, pub eye_size: f32, pub outline: String, pub outline_width: f32,
    pub inner: String, pub nose: bool, pub accent: String, pub accessory: Accessory,
    pub accessory_color: String, pub chub: f32, pub head: f32, pub ears: f32,
    pub tail: f32, pub fluff: f32, pub word: String, pub emoji: String, pub image_file: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            id: "noir".into(), name: "Noir".into(), animal: Animal::Cat, pattern: Pattern::Solid,
            fur: "08080A".into(), fur2: "2A2A2E".into(), eye: "F2C14E".into(), pupil: "050505".into(),
            pupil_size: 0.68, eye_size: 1.0, outline: "FAFAF7".into(), outline_width: 1.0,
            inner: "1A1A1E".into(), nose: false, accent: "F2C14E".into(),
            accessory: Accessory::None, accessory_color: "D8392F".into(),
            chub: 1.0, head: 1.0, ears: 1.0, tail: 1.0, fluff: 1.0,
            word: "MEOW!".into(), emoji: "\u{1F438}".into(), image_file: None,
        }
    }
}

impl Style {
    pub fn display_name(&self, ru: bool) -> String {
        if !ru { return self.name.clone(); }
        match self.id.as_str() {
            "noir" => "Нуар".into(),
            "monarch" => "Монарх".into(),
            "ginger" => "Рыжик".into(),
            "agent" => "Агент Мяу".into(),
            "snowball" => "Снежок".into(),
            "angel" => "Ангел".into(),
            "taiga" => "Тайга".into(),
            "siam" => "Сиам".into(),
            "baron" => "Барон".into(),
            "smoky" => "Дымок".into(),
            "lucky" => "Лаки".into(),
            "frosty" => "Морозко".into(),
            "caramel" => "Карамель".into(),
            "panda" => "Панда".into(),
            "arctic" => "Песец".into(),
            "sticker" => "Смайл".into(),
            _ => self.name.clone(),
        }
    }

    pub fn builtins() -> Vec<Style> {
        vec![
            Style::default(),
            Style { id: "monarch".into(), name: "Monarch".into(), fur: "FCFBF7".into(), fur2: "EAE4D5".into(), eye: "4DA6FF".into(), pupil: "0B1526".into(), outline: "D4CBB8".into(), inner: "F5B8C0".into(), nose: true, accessory: Accessory::Crown, accessory_color: "F5C451".into(), ..Default::default() },
            Style { id: "ginger".into(), name: "Ginger".into(), pattern: Pattern::Tabby, fur: "F08C2E".into(), fur2: "B9531A".into(), eye: "FFFFFF".into(), pupil: "1A1210".into(), pupil_size: 0.84, inner: "F6B07A".into(), ..Default::default() },
            Style { id: "agent".into(), name: "Agent Meow".into(), pattern: Pattern::Tuxedo, fur: "141519".into(), fur2: "FBFAF6".into(), eye: "8CCB5E".into(), pupil: "0B0B0B".into(), outline: "D9DCE3".into(), inner: "E9A7A7".into(), nose: true, accessory: Accessory::Glasses, accessory_color: "1E2028".into(), ..Default::default() },
            Style { id: "snowball".into(), name: "Snowball".into(), animal: Animal::Bunny, fur: "FFF9F3".into(), fur2: "F3DCD3".into(), eye: "3A2B2B".into(), pupil: "241919".into(), pupil_size: 0.90, outline: "D9C6BF".into(), inner: "F6B8BE".into(), nose: true, accent: "F08CA0".into(), word: "SQUEAK!".into(), ..Default::default() },
            Style { id: "angel".into(), name: "Angel".into(), pattern: Pattern::Points, fur: "FFF6E8".into(), fur2: "EAD4B7".into(), eye: "79C2F2".into(), pupil: "182838".into(), outline: "E5D8C5".into(), inner: "F7C1C8".into(), nose: true, accessory: Accessory::Halo, accessory_color: "FFE066".into(), accent: "FFE066".into(), ..Default::default() },
            Style { id: "taiga".into(), name: "Taiga".into(), animal: Animal::Fox, pattern: Pattern::Tuxedo, fur: "E2642B".into(), fur2: "FFF6EA".into(), eye: "2A1712".into(), pupil: "1A0E0A".into(), pupil_size: 0.90, eye_size: 0.85, inner: "3A2019".into(), nose: true, ears: 1.05, tail: 1.05, fluff: 2.6, word: "YIP!".into(), ..Default::default() },
            Style { id: "siam".into(), name: "Siam".into(), pattern: Pattern::Points, fur: "EFE2CC".into(), fur2: "4A382F".into(), eye: "6FB6E8".into(), pupil: "14202B".into(), pupil_size: 0.62, inner: "6B5145".into(), ..Default::default() },
            Style { id: "baron".into(), name: "Baron".into(), animal: Animal::Bear, fur: "8A5A3A".into(), fur2: "D9B48C".into(), eye: "20130C".into(), pupil: "160C07".into(), pupil_size: 0.90, eye_size: 0.80, inner: "D9B48C".into(), nose: true, accessory: Accessory::Bow, accessory_color: "C83E3B".into(), chub: 1.18, word: "ROAR!".into(), ..Default::default() },
            Style { id: "smoky".into(), name: "Smoky".into(), pattern: Pattern::Tabby, fur: "8E97A3".into(), fur2: "59626F".into(), eye: "F2D24B".into(), pupil: "15181C".into(), pupil_size: 0.66, inner: "C8A3A6".into(), nose: true, accessory: Accessory::Collar, chub: 1.1, ..Default::default() },
            Style { id: "lucky".into(), name: "Lucky".into(), animal: Animal::Dog, pattern: Pattern::Patches, fur: "FFF4E2".into(), fur2: "A86A3D".into(), eye: "2A1B12".into(), pupil: "1B110B".into(), pupil_size: 0.90, outline: "CDB79C".into(), inner: "A86A3D".into(), nose: true, accessory: Accessory::Collar, accessory_color: "3E8EDE".into(), word: "WOOF!".into(), ..Default::default() },
            Style { id: "frosty".into(), name: "Frosty".into(), accessory: Accessory::Santa, ..Default::default() },
            Style { id: "caramel".into(), name: "Caramel".into(), pattern: Pattern::Patches, fur: "FBF5EA".into(), fur2: "E58A3A".into(), eye: "5B9E6B".into(), pupil: "171310".into(), pupil_size: 0.74, outline: "C9BBA6".into(), inner: "F2B6AC".into(), nose: true, ..Default::default() },
            Style { id: "panda".into(), name: "Panda".into(), animal: Animal::Bear, pattern: Pattern::Tuxedo, fur: "F7F8FA".into(), fur2: "18191E".into(), eye: "1A1A1E".into(), pupil: "050505".into(), pupil_size: 0.88, eye_size: 0.85, outline: "CFD4DC".into(), inner: "18191E".into(), nose: true, chub: 1.22, word: "BAMBOO!".into(), ..Default::default() },
            Style { id: "arctic".into(), name: "Arctic".into(), animal: Animal::Fox, pattern: Pattern::Points, fur: "F8FBFF".into(), fur2: "CFE0F5".into(), eye: "5CA8F2".into(), pupil: "12243A".into(), pupil_size: 0.86, eye_size: 0.88, outline: "C7D6EA".into(), inner: "DCE8F7".into(), nose: true, ears: 1.05, tail: 1.1, fluff: 2.7, word: "YIP!".into(), ..Default::default() },
            Style { id: "sticker".into(), name: "Sticker".into(), animal: Animal::Picture, word: "HEY!".into(), ..Default::default() },
        ]
    }
    pub fn is_builtin(&self) -> bool { Self::builtins().iter().any(|b| b.id == self.id) }
    pub fn surprise() -> Self {
        let names = ["Biscuit", "Mochi", "Oliver", "Luna", "Bean", "Cosmo", "Shadow", "Clover", "Nutmeg", "Pixel"];
        let animals = [Animal::Cat, Animal::Cat, Animal::Cat, Animal::Fox, Animal::Bunny, Animal::Bear, Animal::Dog];
        let animal = animals[(random(0.0, animals.len() as f64) as usize).min(animals.len() - 1)];
        let pattern = Pattern::ALL[(random(0.0, 6.0) as usize).min(5)];
        let accessory = Accessory::ALL[(random(0.0, 7.0) as usize).min(6)];
        let h = random(0.0, 1.0);
        let dark = random(0.0, 2.0) < 1.0;
        let fur = hsb(h, random(0.15, 0.7), if dark { random(0.1, 0.35) } else { random(0.75, 1.0) });
        let fur2 = hsb(h + random(-0.08, 0.08), random(0.2, 0.7), if dark { random(0.6, 1.0) } else { random(0.3, 0.6) });
        let eye = hsb(h + 0.5, 0.65, 0.95);
        Self {
            id: format!("CUSTOM-{:08X}", (random(0.0, u32::MAX as f64)) as u32),
            name: names[(random(0.0, names.len() as f64) as usize).min(names.len() - 1)].into(),
            animal, pattern, fur, fur2, eye: eye.clone(), pupil: "101010".into(),
            pupil_size: random(0.6, 0.85) as f32, eye_size: 1.0,
            outline: "FAFAF7".into(), outline_width: 1.0,
            inner: hsb(0.98, 0.3, 0.92), nose: random(0.0, 2.0) < 1.0, accent: eye,
            accessory, accessory_color: hsb(h + 0.35, 0.75, 0.85),
            chub: random(0.88, 1.22) as f32, head: random(0.9, 1.15) as f32,
            ears: random(0.8, 1.25) as f32, tail: random(0.7, 1.2) as f32,
            fluff: if animal == Animal::Fox { 2.4 } else { random(0.9, 1.9) as f32 },
            word: animal.word().into(), emoji: "\u{1F438}".into(), image_file: None,
        }
    }
    pub fn rgb(hex: &str) -> (u8, u8, u8) {
        let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
        (((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8)
    }
    pub fn vec(hex: &str) -> V4 {
        let (r, g, b) = Self::rgb(hex);
        V4::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
    }
}

fn hsb(mut h: f64, s: f64, b: f64) -> String {
    h = (h - h.floor()) * 6.0;
    let f = |n: f64| -> u8 {
        let k = (n + h) % 6.0;
        let v = b - b * s * k.min(4.0 - k).min(1.0).max(0.0);
        (v * 255.0).round() as u8
    };
    format!("{:02X}{:02X}{:02X}", f(5.0), f(3.0), f(1.0))
}
