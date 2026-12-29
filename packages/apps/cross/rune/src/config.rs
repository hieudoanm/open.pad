//! Configuration model and atomic persistence.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelMode {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Config {
    pub enabled: bool,
    pub volume_edges: bool,
    pub brightness_edges: bool,
    pub edge_margin: f32,
    pub sensitivity: f32,
    pub invert_direction: bool,
    pub channel_mode: ChannelMode,
    pub launch_at_login: bool,
    pub dark_theme: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            volume_edges: true,
            brightness_edges: true,
            edge_margin: 0.12,
            sensitivity: 1.0,
            invert_direction: false,
            channel_mode: ChannelMode::Auto,
            launch_at_login: false,
            dark_theme: true,
        }
    }
}

impl Config {
    #[must_use]
    pub fn clamped(mut self) -> Self {
        self.edge_margin = self.edge_margin.clamp(0.05, 0.30);
        self.sensitivity = self.sensitivity.clamp(0.25, 4.0);
        self
    }
}

pub fn config_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        home().join("Library/Application Support/openpad/config.json")
    }
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map_or_else(|| home().join("openpad"), PathBuf::from)
            .join("openpad/config.json")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        home().join(".config/openpad/config.json")
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

pub fn load(path: &Path) -> Config {
    let Ok(contents) = std::fs::read_to_string(path) else {
        return Config::default();
    };
    if let Ok(config) = serde_json::from_str::<Config>(&contents) {
        config.clamped()
    } else {
        let broken = path.with_extension("json.broken");
        let _ = std::fs::copy(path, broken);
        Config::default()
    }
}

pub fn save(path: &Path, config: &Config) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, contents).map_err(|error| error.to_string())?;
    std::fs::rename(&temporary, path).map_err(|error| error.to_string())
}
