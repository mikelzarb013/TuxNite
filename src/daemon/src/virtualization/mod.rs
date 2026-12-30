//! Virtualization Manager - Waydroid lifecycle management

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct VirtualizationManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    container_running: RwLock<bool>,
}

impl VirtualizationManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        Ok(Self {
            state,
            signals,
            container_running: RwLock::new(false),
        })
    }

    pub async fn start_android(&self) -> tuxnite_shared::error::Result<()> {
        info!("Starting Android container via Waydroid");

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - cannot start Android container");
            return Ok(());
        }

        // Ensure container service is running
        if !is_waydroid_container_running() {
            debug!("Starting waydroid-container service");
            run_sudo_command("waydroid", &["container", "start"])?;

            // Wait for container to be ready
            tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        }

        // Start session
        if !is_waydroid_session_running() {
            debug!("Starting Waydroid session");
            start_waydroid_session()?;

            // Wait for boot
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }

        *self.container_running.write().await = true;

        // Emit health changed
        self.signals.emit_health_changed(&self.state.get_health_json().await).await?;

        Ok(())
    }

    pub async fn stop_android(&self) -> tuxnite_shared::error::Result<()> {
        info!("Stopping Android container");

        if !tuxnite_shared::util::waydroid_available() {
            *self.container_running.write().await = false;
            return Ok(());
        }

        if is_waydroid_session_running() {
            debug!("Stopping Waydroid session");
            stop_waydroid_session()?;
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }

        *self.container_running.write().await = false;

        // Emit health changed
        self.signals.emit_health_changed(&self.state.get_health_json().await).await?;

        Ok(())
    }

    pub async fn restart_android(&self) -> tuxnite_shared::error::Result<()> {
        self.stop_android().await?;
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        self.start_android().await
    }

    pub async fn init_waydroid(&self, image_type: &str) -> tuxnite_shared::error::Result<()> {
        info!("Initializing Waydroid with {} image", image_type);
        init_waydroid(image_type, true)?;
        Ok(())
    }

    pub async fn upgrade_waydroid(&self) -> tuxnite_shared::error::Result<()> {
        info!("Upgrading Waydroid images");

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - skipping Waydroid upgrade");
            return Ok(());
        }

        upgrade_waydroid()?;
        Ok(())
    }

    pub async fn is_running(&self) -> bool {
        *self.container_running.read().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_virtualization_manager() {
        // Requires Waydroid installed
    }
}