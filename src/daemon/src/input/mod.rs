//! Input Manager - Keyboard, mouse, controller mapping

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct InputManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    config: RwLock<InputConfig>,
}

impl InputManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let config = InputConfig::default();
        
        Ok(Self {
            state,
            signals,
            config: RwLock::new(config),
        })
    }

    pub async fn get_config(&self) -> InputConfig {
        self.config.read().await.clone()
    }

    pub async fn apply_config(&self, config: InputConfig) -> tuxnite_shared::error::Result<()> {
        info!("Applying input config: profile={}", config.key_mapping_profile);
        
        // Load key mapping profile
        self.load_profile(&config.key_mapping_profile).await?;
        
        // Configure mouse sensitivity
        self.set_mouse_sensitivity(config.mouse_sensitivity).await?;
        
        // Configure mouse acceleration
        self.set_mouse_acceleration(config.mouse_acceleration).await?;
        
        // Configure controller passthrough
        self.set_controller_passthrough(config.controller_passthrough).await?;

        *self.config.write().await = config;

        Ok(())
    }

    async fn load_profile(&self, profile_name: &str) -> tuxnite_shared::error::Result<()> {
        let profile_path = tuxnite_shared::data_dir().join("profiles").join(format!("{}.toml", profile_name));
        
        if !profile_path.exists() {
            // Create default profile if not exists
            self.create_default_profile(&profile_path).await?;
        }

        info!("Loaded key mapping profile: {}", profile_name);
        Ok(())
    }

    async fn create_default_profile(&self, path: &std::path::Path) -> tuxnite_shared::error::Result<()> {
        let default_profile = r#"
[metadata]
name = "Default"
package = ""
version = "1.0"

[bindings.move]
type = "joystick"
up = { Key = 17 }
down = { Key = 31 }
left = { Key = 30 }
right = { Key = 32 }
center = { x = 0.15, y = 0.75 }
radius = 0.08

[bindings.look]
type = "aim"
origin = { x = 0.5, y = 0.5 }
sensitivity = 0.0006
unbounded = true

[bindings.fire]
type = "tap"
position = { x = 0.85, y = 0.85 }
key = { Btn = 1 }

[bindings.ads]
type = "tap"
position = { x = 0.15, y = 0.85 }
key = { Btn = 2 }
"#;

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, default_profile)?;

        Ok(())
    }

    pub async fn set_mouse_sensitivity(&self, sensitivity: f64) -> tuxnite_shared::error::Result<()> {
        // This would configure the keymapper sensitivity
        info!("Setting mouse sensitivity to {}", sensitivity);
        Ok(())
    }

    pub async fn set_mouse_acceleration(&self, enabled: bool) -> tuxnite_shared::error::Result<()> {
        info!("Setting mouse acceleration to {}", enabled);
        Ok(())
    }

    pub async fn set_controller_passthrough(&self, enabled: bool) -> tuxnite_shared::error::Result<()> {
        info!("Setting controller passthrough to {}", enabled);
        // Configure evdev passthrough for controllers
        Ok(())
    }

    pub async fn set_key_mapping_profile(&self, profile: String) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.key_mapping_profile = profile.clone();
        self.load_profile(&profile).await
    }

    pub async fn start_keymapper(&self) -> tuxnite_shared::error::Result<()> {
        info!("Starting keymapper");
        // Start liwinux keymapper or similar
        Ok(())
    }

    pub async fn stop_keymapper(&self) -> tuxnite_shared::error::Result<()> {
        info!("Stopping keymapper");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_input_config() {
        let config = InputConfig::default();
        assert_eq!(config.key_mapping_profile, "default");
        assert_eq!(config.mouse_sensitivity, 1.0);
    }
}