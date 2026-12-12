//! Display & FPS Manager - Resolution, refresh rate, FPS limits

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct DisplayManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    config: RwLock<DisplayConfig>,
}

impl DisplayManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let config = DisplayConfig::default();
        
        let manager = Self {
            state,
            signals,
            config: RwLock::new(config.clone()),
        };

        // Apply default config
        manager.apply_config_internal(&config).await?;

        Ok(manager)
    }

    async fn apply_config_internal(&self, config: &DisplayConfig) -> tuxnite_shared::error::Result<()> {
        info!("Applying display config: {}x{}@{}Hz, FPS limit: {}, VSync: {}, Mode: {:?}", 
            config.width, config.height, config.refresh_rate, config.fps_limit, config.vsync, config.mode);

        // Set Waydroid properties for resolution
        set_waydroid_prop("persist.waydroid.width", &config.width.to_string())?;
        set_waydroid_prop("persist.waydroid.height", &config.height.to_string())?;
        
        // Set FPS limit
        set_waydroid_prop("persist.waydroid.fps_limit", &config.fps_limit.to_string())?;
        
        // Set VSync
        set_waydroid_prop("persist.waydroid.vsync", if config.vsync { "1" } else { "0" })?;
        
        // Set frame pacing
        set_waydroid_prop("persist.waydroid.frame_pacing", if config.frame_pacing { "1" } else { "0" })?;

        // For uncapped FPS, configure SurfaceFlinger
        if config.fps_limit == 0 {
            set_waydroid_prop("debug.sf.enable_hwc_vds", "1")?;
            set_waydroid_prop("debug.sf.latch_unsignaled", "1")?;
        }

        // Display mode is handled by the compositor (KWin/GNOME/etc.)
        // TuxNite GUI will handle window state

        // Restart session to apply display changes
        if is_waydroid_session_running() {
            stop_waydroid_session()?;
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            start_waydroid_session()?;
        }

        Ok(())
    }

    pub async fn get_resolution(&self) -> Resolution {
        let config = self.config.read().await;
        Resolution { width: config.width, height: config.height }
    }

    pub async fn get_fps_limit(&self) -> u32 {
        self.config.read().await.fps_limit
    }

    pub async fn get_config(&self) -> DisplayConfig {
        self.config.read().await.clone()
    }

    pub async fn set_resolution(&self, width: u32, height: u32) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.width = width;
        config.height = height;
        self.apply_config_internal(&config).await
    }

    pub async fn set_fps_limit(&self, limit: u32) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.fps_limit = limit;
        self.apply_config_internal(&config).await
    }

    pub async fn set_refresh_rate(&self, rate: u32) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.refresh_rate = rate;
        self.apply_config_internal(&config).await
    }

    pub async fn set_vsync(&self, enabled: bool) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.vsync = enabled;
        self.apply_config_internal(&config).await
    }

    pub async fn set_mode(&self, mode: DisplayMode) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.mode = mode;
        self.apply_config_internal(&config).await
    }

    pub async fn set_scaling(&self, scaling: f64) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.scaling = scaling;
        self.apply_config_internal(&config).await
    }

    pub async fn apply_config(&self, config: DisplayConfig) -> tuxnite_shared::error::Result<()> {
        *self.config.write().await = config.clone();
        self.apply_config_internal(&config).await
    }

    pub async fn get_presets(&self) -> Vec<(&'static str, Resolution)> {
        Resolution::presets().to_vec()
    }

    pub async fn validate_resolution(&self, width: u32, height: u32) -> bool {
        // Basic validation
        width >= 640 && height >= 480 && width <= 7680 && height <= 4320
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_display_config() {
        let config = DisplayConfig::default();
        assert_eq!(config.width, 1920);
        assert_eq!(config.height, 1080);
        assert_eq!(config.fps_limit, 0);
    }
}