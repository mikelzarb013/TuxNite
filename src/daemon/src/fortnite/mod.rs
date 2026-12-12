//! Fortnite Manager - Installation, updates, launch

use std::sync::Arc;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct FortniteManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    config: FortniteConfig,
    current_version: String,
}

impl FortniteManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let config = FortniteConfig::default();
        let current_version = Self::get_installed_version().await.unwrap_or_default();
        
        Ok(Self {
            state,
            signals,
            config,
            current_version,
        })
    }

    pub async fn launch(&self) -> tuxnite_shared::error::Result<()> {
        info!("Launching Fortnite");
        
        // Ensure Android is running
        if !is_waydroid_session_running() {
            start_waydroid_session()?;
            tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        }

        // Launch Fortnite activity
        waydroid_shell("am start -n com.epicgames.fortnite/com.epicgames.unrealengine.GameActivity")?;
        
        Ok(())
    }

    pub async fn check_updates(&self) -> tuxnite_shared::error::Result<String> {
        info!("Checking for Fortnite updates");
        
        // Check Epic Games Store for latest version
        let latest_version = Self::fetch_latest_version().await?;
        
        if latest_version != self.current_version && !latest_version.is_empty() {
            info!("Fortnite update available: {} -> {}", self.current_version, latest_version);
            self.signals.emit_fortnite_update_available(&latest_version).await?;
            return Ok(format!("Update available: {} (current: {})", latest_version, self.current_version));
        }
        
        Ok("No updates available".to_string())
    }

    async fn fetch_latest_version() -> tuxnite_shared::error::Result<String> {
        // This would query Epic Games Store API
        // For now, return placeholder
        Ok("latest".to_string())
    }

    async fn get_installed_version() -> tuxnite_shared::error::Result<String> {
        let result = waydroid_shell("dumpsys package com.epicgames.fortnite | grep versionName");
        match result {
            Ok(o) => {
                for line in o.lines() {
                    if line.contains("versionName") {
                        return Ok(line.split('=').nth(1).unwrap_or("").trim().to_string());
                    }
                }
                Ok("unknown".to_string())
            }
            Err(_) => Ok("unknown".to_string())
        }
    }

    pub async fn is_installed(&self) -> bool {
        run_command("waydroid", &["shell", "pm", "list", "packages", "com.epicgames.fortnite"])
            .map(|o| o.contains("com.epicgames.fortnite"))
            .unwrap_or(false)
    }

    pub async fn guide_installation(&self) -> tuxnite_shared::error::Result<()> {
        info!("Guiding Fortnite installation");
        
        // Launch Chrome to Epic Games Store
        run_command("waydroid", &["shell", "am", "start", "-n", "com.android.chrome/com.google.android.apps.chrome.Main", "-d", "https://www.epicgames.com/fortnite/download"])?;
        
        Ok(())
    }

    pub async fn verify_installation(&mut self) -> tuxnite_shared::error::Result<bool> {
        let installed = self.is_installed().await;
        if installed {
            self.current_version = Self::get_installed_version().await.unwrap_or_default();
        }
        Ok(installed)
    }

    pub async fn get_status(&self) -> tuxnite_shared::error::Result<String> {
        let installed = self.is_installed().await;
        let version = if installed { self.current_version.clone() } else { "Not installed".to_string() };
        
        let status = serde_json::json!({
            "installed": installed,
            "version": version,
            "auto_check_updates": self.config.auto_check_updates,
            "update_source": format!("{:?}", self.config.update_source),
        });
        
        Ok(serde_json::to_string_pretty(&status)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fortnite_manager() {
        // Requires Fortnite installed
    }
}