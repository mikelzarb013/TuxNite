//! Configuration management for TuxNite

use config::{Config, File, FileFormat, Environment};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::types::*;
use crate::error::*;

/// Complete TuxNite configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuxNiteConfig {
    pub android: AndroidConfig,
    pub arm_translation: ArmTranslationConfig,
    pub graphics: GraphicsConfig,
    pub display: DisplayConfig,
    pub performance: PerformanceConfig,
    pub input: InputConfig,
    pub fortnite: FortniteConfig,
    pub google_play: GooglePlayConfig,
    pub monitoring: MonitoringConfig,
    pub advanced: AdvancedConfig,
}

impl Default for TuxNiteConfig {
    fn default() -> Self {
        Self {
            android: AndroidConfig::default(),
            arm_translation: ArmTranslationConfig::default(),
            graphics: GraphicsConfig::default(),
            display: DisplayConfig::default(),
            performance: PerformanceConfig::default(),
            input: InputConfig::default(),
            fortnite: FortniteConfig::default(),
            google_play: GooglePlayConfig::default(),
            monitoring: MonitoringConfig::default(),
            advanced: AdvancedConfig::default(),
        }
    }
}

/// Android configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidConfig {
    pub image_type: String,      // GAPPS, VANILLA, FOSS
    pub android_version: String, // e.g., "13"
    pub auto_update: bool,
}

impl Default for AndroidConfig {
    fn default() -> Self {
        Self {
            image_type: "GAPPS".to_string(),
            android_version: "13".to_string(),
            auto_update: true,
        }
    }
}

/// ARM translation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArmTranslationConfig {
    pub prefer_libndk: bool,
    pub auto_install: bool,
    pub verify_on_start: bool,
}

impl Default for ArmTranslationConfig {
    fn default() -> Self {
        Self {
            prefer_libndk: true,
            auto_install: true,
            verify_on_start: true,
        }
    }
}

/// Graphics configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    pub backend: GraphicsBackend,
    pub shader_cache: bool,
    pub shader_cache_size_mb: u64,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            backend: GraphicsBackend::Auto,
            shader_cache: true,
            shader_cache_size_mb: 512,
        }
    }
}

/// Load configuration from file
pub fn load_config(config_path: Option<PathBuf>) -> Result<TuxNiteConfig> {
    let mut builder = Config::builder();

    // Default config file locations (in order of precedence)
    let config_files = if let Some(path) = config_path {
        vec![path]
    } else {
        vec![
            dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("/etc"))
                .join("tuxnite/tuxnite.toml"),
            PathBuf::from("/etc/tuxnite/tuxnite.toml"),
        ]
    };

    // Add config files (later files override earlier ones)
    for file in config_files {
        if file.exists() {
            builder = builder.add_source(File::new(file.to_str().unwrap(), FileFormat::Toml).required(false));
        }
    }

    // Environment variables (TUXNITE_*)
    builder = builder.add_source(Environment::with_prefix("TUXNITE").separator("__"));

    let config = builder.build()?;
    let tuxnite_config: TuxNiteConfig = config.try_deserialize()?;

    Ok(tuxnite_config)
}

/// Save configuration to file
pub fn save_config(config: &TuxNiteConfig, config_path: Option<PathBuf>) -> Result<()> {
    let path = config_path.unwrap_or_else(|| {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("/etc"))
            .join("tuxnite/tuxnite.toml")
    });

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let toml = toml::to_string_pretty(config)?;
    std::fs::write(path, toml)?;

    Ok(())
}

/// Get default configuration path
pub fn default_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/etc"))
        .join("tuxnite/tuxnite.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = TuxNiteConfig::default();
        assert_eq!(config.android.image_type, "GAPPS");
        assert_eq!(config.display.width, 1920);
        assert_eq!(config.performance.profile, PerformanceProfile::Balanced);
    }

    #[test]
    fn test_config_serialization() {
        let config = TuxNiteConfig::default();
        let toml = toml::to_string(&config).unwrap();
        let parsed: TuxNiteConfig = toml::from_str(&toml).unwrap();
        assert_eq!(config.android.image_type, parsed.android.image_type);
    }
}