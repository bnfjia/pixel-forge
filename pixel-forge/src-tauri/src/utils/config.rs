use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub output: OutputConfig,
    pub opencode: OpencodeConfig,
    pub image_processing: ImageProcessingConfig,
    /// Non-empty if the config file existed but could not be parsed
    #[serde(default)]
    pub load_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub default_width: u32,
    pub default_height: u32,
    pub default_frames: usize,
    pub default_frame_duration_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpencodeConfig {
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageProcessingConfig {
    pub background_threshold: u32,
    pub edge_feathering: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            output: OutputConfig {
                default_width: 335,
                default_height: 100,
                default_frames: 12,
                default_frame_duration_ms: 100,
            },
            opencode: OpencodeConfig {
                model: "opencode/deepseek-v4-flash-free".to_string(),
            },
            image_processing: ImageProcessingConfig {
                background_threshold: 30,
                edge_feathering: true,
            },
            load_warning: None,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        directories::ProjectDirs::from("com", "noosdaily", "pixel-animation-generator")
            .map(|dirs| dirs.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        let path = match Self::config_path() {
            Some(p) if p.exists() => p,
            _ => return Self::default(),
        };

        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                let mut config = Self::default();
                config.load_warning = Some(format!("Failed to read config: {}", e));
                return config;
            }
        };

        match serde_json::from_str(&content) {
            Ok(config) => config,
            Err(e) => {
                let mut config = Self::default();
                config.load_warning = Some(format!("Config parse error (using defaults): {}", e));
                config
            }
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Strip load_warning before persisting
            let mut save_config = self.clone();
            save_config.load_warning = None;
            let content = serde_json::to_string_pretty(&save_config)?;
            std::fs::write(path, content)?;
        }
        Ok(())
    }
}
