use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub mmo_client: String,
    pub realmlist: String,
    #[serde(default = "default_mmo_manifest")]
    pub mmo_manifest: String,
    pub survivors_bin: String,
    pub wow_data: String,
    pub wow_data_335: String,
    pub survivors_state: String,
    pub relay: String,
    pub manifest: String,
    #[serde(default = "default_launcher_manifest")]
    pub launcher_manifest: String,
    #[serde(default = "default_api")]
    pub api_base: String,
    #[serde(default = "default_true")]
    pub sync_saves: bool,
}

fn default_api() -> String {
    "https://mortalwarcraft.cc/api".into()
}

fn default_mmo_manifest() -> String {
    "https://mortalwarcraft.cc/downloads/mmo/latest.json".into()
}

fn default_launcher_manifest() -> String {
    if cfg!(windows) {
        "https://mortalwarcraft.cc/mw/launcher/latest-windows.json".into()
    } else {
        "https://mortalwarcraft.cc/mw/launcher/latest.json".into()
    }
}

fn default_survivors_manifest() -> String {
    if cfg!(windows) {
        "https://mortalwarcraft.cc/mw/survivors/latest-windows.json".into()
    } else {
        "https://mortalwarcraft.cc/mw/survivors/latest.json".into()
    }
}

/// File name of the Survivors binary on this OS.
fn survivors_exe() -> &'static str {
    if cfg!(windows) {
        "warcraft-survivors.exe"
    } else {
        "warcraft-survivors"
    }
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        Self {
            mmo_client: detect_mmo_client(),
            realmlist: "mortalwarcraft.cc".into(),
            mmo_manifest: default_mmo_manifest(),
            survivors_bin: detect_survivors(),
            wow_data: detect_wow_data(),
            wow_data_335: std::env::var("WOW_DATA_335").unwrap_or_default(),
            survivors_state: std::env::var("BENILLA_HOME")
                .unwrap_or_else(|_| home.join(".mortal-warcraft").display().to_string()),
            relay: "relay.mortalwarcraft.cc:7070".into(),
            manifest: default_survivors_manifest(),
            launcher_manifest: default_launcher_manifest(),
            api_base: default_api(),
            sync_saves: true,
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("mortalwarcraft")
            .join("launcher.toml")
    }

    pub fn load() -> Self {
        let path = Self::path();
        let mut settings: Self = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default();
        // A config carried over from a Linux install points at the Linux manifests; the
        // launcher would refuse them (wrong target), so move such entries to this OS's default.
        if cfg!(windows) {
            if settings.manifest.ends_with("/mw/survivors/latest.json") {
                settings.manifest = default_survivors_manifest();
            }
            if settings.launcher_manifest.ends_with("/mw/launcher/latest.json") {
                settings.launcher_manifest = default_launcher_manifest();
            }
        }
        settings
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(self)?;
        std::fs::write(&path, text)?;
        Ok(())
    }

    pub fn mmo_path(&self) -> Option<PathBuf> {
        let p = PathBuf::from(self.mmo_client.trim());
        (!p.as_os_str().is_empty()).then_some(p)
    }

    pub fn survivors_path(&self) -> PathBuf {
        PathBuf::from(self.survivors_bin.trim())
    }

    pub fn wow_data_path(&self) -> Option<PathBuf> {
        let p = PathBuf::from(self.wow_data.trim());
        (!p.as_os_str().is_empty()).then_some(p)
    }

    pub fn wow_data_335_path(&self) -> Option<PathBuf> {
        let p = PathBuf::from(self.wow_data_335.trim());
        (!p.as_os_str().is_empty()).then_some(p)
    }
}

pub fn has_client(dir: &Path) -> bool {
    dir.join("Wow.exe").is_file() || dir.join("WowClassic.exe").is_file()
}

fn detect_mmo_client() -> String {
    if let Ok(path) = std::env::var("WOW_PATH") {
        let p = PathBuf::from(path);
        if has_client(&p) {
            return p.display().to_string();
        }
    }
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let candidates = [
        home.join("Games/World of Warcraft"),
        home.join(".wine/drive_c/Program Files/World of Warcraft"),
        home.join(".wine/drive_c/Program Files (x86)/World of Warcraft"),
        PathBuf::from("C:/Program Files/World of Warcraft"),
        PathBuf::from("C:/Program Files (x86)/World of Warcraft"),
        PathBuf::from("gameclientfiles/World of Warcraft - WoTLK"),
    ];
    for p in candidates {
        if has_client(&p) {
            return p.display().to_string();
        }
    }
    String::new()
}

fn detect_survivors() -> String {
    if let Ok(path) = std::env::var("MW_SURVIVORS_TARGET") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return p.display().to_string();
        }
    }
    let mut candidates = Vec::new();
    if let Some(data) = dirs::data_dir() {
        candidates.push(data.join("mortalwarcraft/survivors").join(survivors_exe()));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(survivors_exe()));
            candidates.push(dir.join("../azeroth-survivors-re/target/play").join(survivors_exe()));
        }
    }
    candidates.push(PathBuf::from("src/azeroth-survivors-re/target/play").join(survivors_exe()));
    for p in candidates {
        if p.is_file() {
            return p.display().to_string();
        }
    }
    String::new()
}

fn detect_wow_data() -> String {
    if let Ok(path) = std::env::var("WOW_DATA") {
        return path;
    }
    let candidates = [PathBuf::from("Data"), PathBuf::from("../Data")];
    for p in candidates {
        if p.join("patch-5.MPQ").is_file() || p.join("common.MPQ").is_file() {
            return p.display().to_string();
        }
    }
    String::new()
}
