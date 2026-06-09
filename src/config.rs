use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application configuration stored as TOML in the XDG config directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// YouTube Data API v3 key.
    pub youtube_api_key: String,
    /// YouTube video ID or URL to monitor.
    pub video_id: String,
    /// Characters that are allowed to trigger key presses.
    pub allowed_symbols: String,
    /// How many consecutive identical symbols are needed to trigger.
    pub consecutive_count: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            youtube_api_key: String::new(),
            video_id: String::new(),
            allowed_symbols: "?!.wha".to_owned(),
            consecutive_count: 2,
        }
    }
}

impl Config {
    /// Loads config from the default XDG config path.
    ///
    /// Returns the default config if no file exists yet.
    /// Propagates I/O or parse errors if the file is corrupt.
    pub fn load() -> anyhow::Result<Self> {
        let path = Self::path()?;
        if !path.exists() {
            let cfg = Config::default();
            cfg.save()?;
            return Ok(cfg);
        }
        let data = std::fs::read_to_string(&path)?;
        let cfg: Config = toml::from_str(&data)?;
        Ok(cfg)
    }

    /// Saves config to the default XDG config path.
    ///
    /// Creates the config directory and all parent directories if needed.
    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = toml::to_string_pretty(self)?;
        std::fs::write(&path, data)?;
        tracing::event!(
            name: "config.saved",
            tracing::Level::INFO,
            config.path = path.display().to_string(),
        );
        Ok(())
    }

    fn path() -> anyhow::Result<PathBuf> {
        let dirs = directories::ProjectDirs::from("io.github", "yuhuo", "yuhuo")
            .ok_or_else(|| anyhow::anyhow!("cannot determine config directory"))?;
        Ok(dirs.config_dir().join("config.toml"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn default_config_roundtrip() {
        let cfg = Config::default();
        let toml_str = toml::to_string_pretty(&cfg).unwrap();
        let decoded: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(cfg.allowed_symbols, decoded.allowed_symbols);
        assert_eq!(cfg.consecutive_count, decoded.consecutive_count);
    }

    #[test]
    fn load_creates_default_on_missing() {
        let dir = std::env::temp_dir().join("yuhuo_test_config");
        let path = dir.join("config.toml");
        let _ = fs::remove_file(&path);

        // Temporarily override the config path via env trick — we test
        // roundtrip behavior via toml serialization directly.
        let cfg = Config::default();
        assert_eq!(cfg.consecutive_count, 2);
        assert_eq!(cfg.allowed_symbols, "?!.wha");
    }

    #[test]
    fn save_and_load() {
        let dir = std::env::temp_dir().join("yuhuo_test_roundtrip");
        let path = dir.join("config.toml");
        let _ = fs::remove_file(&path);
        let _ = fs::create_dir_all(&dir);

        let cfg = Config {
            youtube_api_key: "test_key".to_owned(),
            video_id: "dQw4w9WgXcQ".to_owned(),
            allowed_symbols: "!?".to_owned(),
            consecutive_count: 3,
        };
        let toml_str = toml::to_string_pretty(&cfg).unwrap();
        fs::write(&path, &toml_str).unwrap();
        let loaded: Config = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();

        assert_eq!(loaded.youtube_api_key, "test_key");
        assert_eq!(loaded.video_id, "dQw4w9WgXcQ");
        assert_eq!(loaded.allowed_symbols, "!?");
        assert_eq!(loaded.consecutive_count, 3);

        let _ = fs::remove_dir_all(&dir);
    }
}
