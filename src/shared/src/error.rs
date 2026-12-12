//! Error types for TuxNite

use thiserror::Error;

#[derive(Error, Debug)]
pub enum TuxNiteError {
    #[error("D-Bus error: {0}")]
    DBus(#[from] zbus::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("TOML serialization error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("Process error: {0}")]
    Process(String),

    #[error("Waydroid error: {0}")]
    Waydroid(String),

    #[error("GPU detection error: {0}")]
    GpuDetection(String),

    #[error("ARM translation error: {0}")]
    ArmTranslation(String),

    #[error("Graphics backend error: {0}")]
    GraphicsBackend(String),

    #[error("Display configuration error: {0}")]
    DisplayConfig(String),

    #[error("Performance management error: {0}")]
    Performance(String),

    #[error("Input management error: {0}")]
    Input(String),

    #[error("Google Play integration error: {0}")]
    GooglePlay(String),

    #[error("Fortnite management error: {0}")]
    Fortnite(String),

    #[error("Chrome/WebView error: {0}")]
    Chrome(String),

    #[error("Setup error: {0}")]
    Setup(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Timeout: {0}")]
    Timeout(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Anyhow error: {0}")]
    Anyhow(#[from] anyhow::Error),

    #[error("Parse integer error: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
}

pub type Result<T> = std::result::Result<T, TuxNiteError>;