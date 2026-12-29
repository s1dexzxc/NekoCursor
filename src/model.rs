use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use windows::core::w;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_SET_VALUE, REG_SZ,
};
use crate::poses::Act;
use crate::sounds;
use crate::style::Style;
use crate::toys::Plaything;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub selected: String,
    pub look: String,
    pub lang: String,
    pub toy: Plaything,
    pub enabled: bool,
    pub hide_pointer: bool,
    pub show_dot: bool,
    pub hide_typing: bool,
    pub naps: bool,
    pub sounds: bool,
    pub paw_prints: bool,
    pub autostart: bool,
    pub start_minimized: bool,
    pub size: f64,
    pub opacity: f64,
    pub sound_volume: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            selected: "noir".into(),
            look: "dark".into(),
            lang: "ru".into(),
            toy: Plaything::Yarn,
            enabled: true,
            hide_pointer: false,
            show_dot: true,
            hide_typing: false,
            naps: true,
            sounds: true,
            paw_prints: true,
            autostart: false,
            start_minimized: false,
            size: 72.0,
            opacity: 1.0,
            sound_volume: 0.5,
        }
    }
}

pub struct AppModel {
    pub set: Settings,
    pub custom: Vec<Style>,
    pub has_yarn: bool,
    pub toggle_yarn_req: bool,
}

impl AppModel {
    pub fn folder() -> PathBuf {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
        let dir = PathBuf::from(base).join("NekoCursor");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn load() -> Self {
        let dir = Self::folder();
        let mut set: Settings = fs::read_to_string(dir.join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        set.size = set.size.clamp(36.0, 150.0);
        set.opacity = set.opacity.clamp(0.3, 1.0);
        set.sound_volume = set.sound_volume.clamp(0.05, 1.0);

        let custom: Vec<Style> = fs::read_to_string(dir.join("styles.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        Self { set, custom, has_yarn: false, toggle_yarn_req: false }
    }

    pub fn save(&self) {
        let dir = Self::folder();
        if let Ok(j) = serde_json::to_string_pretty(&self.set) {
            let _ = fs::write(dir.join("settings.json"), j);
        }
        if let Ok(j) = serde_json::to_string_pretty(&self.custom) {
            let _ = fs::write(dir.join("styles.json"), j);
        }
        Self::apply_autostart(self.set.autostart);
    }

    pub fn apply_autostart(enable: bool) {
        unsafe {
            let mut hkey = HKEY::default();
            let sub = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
            if RegOpenKeyExW(HKEY_CURRENT_USER, sub, 0, KEY_SET_VALUE, &mut hkey).is_ok() {
                if enable {
                    if let Ok(exe) = std::env::current_exe() {
                        let cmd = format!("\"{}\" --minimized", exe.display());
                        let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
                        let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                        let _ = RegSetValueExW(hkey, w!("NekoCursor_s1dex"), 0, REG_SZ, Some(bytes));
                    }
                } else {
                    let _ = RegDeleteValueW(hkey, w!("NekoCursor_s1dex"));
                }
                let _ = RegCloseKey(hkey);
            }
        }
    }

    pub fn current(&self) -> Style {
        self.custom
            .iter()
            .chain(Style::builtins().iter())
            .find(|s| s.id == self.set.selected)
            .cloned()
            .unwrap_or_default()
    }

    pub fn all_styles(&self) -> Vec<Style> {
        let mut list = Style::builtins();
        list.extend(self.custom.iter().cloned());
        list
    }

    pub fn select(&mut self, id: &str) {
        self.set.selected = id.to_string();
        self.save();
    }

    pub fn edit<F: FnOnce(&mut Style)>(&mut self, change: F) {
        let old = self.current();
        let mut s = old.clone();
        change(&mut s);
        if s == old { return; }
        if s.is_builtin() {
            s.id = format!("CUSTOM-{:08X}", (crate::maths::random(0.0, u32::MAX as f64)) as u32);
            if s.name == old.name {
                s.name = format!("My {}", old.name);
            }
            self.set.selected = s.id.clone();
            self.custom.push(s);
        } else if let Some(slot) = self.custom.iter_mut().find(|x| x.id == s.id) {
            *slot = s;
        }
        self.save();
    }

    pub fn add(&mut self, s: Style) {
        self.set.selected = s.id.clone();
        self.custom.push(s);
        self.save();
    }

    pub fn duplicate(&mut self) {
        let mut s = self.current();
        s.id = format!("CUSTOM-{:08X}", (crate::maths::random(0.0, u32::MAX as f64)) as u32);
        s.name = format!("My {}", s.name);
        self.add(s);
    }

    pub fn export_code(&self) -> String {
        serde_json::to_string(&self.current()).unwrap_or_default()
    }

    pub fn import_code(&mut self, raw: &str) -> bool {
        let trimmed = raw.trim();
        if let Ok(mut s) = serde_json::from_str::<Style>(trimmed) {
            s.id = format!("CUSTOM-{:08X}", (crate::maths::random(0.0, u32::MAX as f64)) as u32);
            if s.name.trim().is_empty() {
                s.name = "Imported".into();
            }
            self.add(s);
            return true;
        }
        false
    }

    pub fn remove(&mut self, id: &str) {
        self.custom.retain(|x| x.id != id);
        if self.set.selected == id {
            self.set.selected = "noir".into();
        }
        self.save();
    }

    pub fn sound(&self, act: Act) {
        if self.set.sounds {
            sounds::play(act, self.current().animal, self.set.sound_volume);
        }
    }
}

