//! Signal emission for D-Bus

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};
use zbus::{Connection};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;

pub struct SignalEmitter {
    connection: RwLock<Option<Arc<Connection>>>,
}

impl SignalEmitter {
    pub fn new() -> Self {
        Self {
            connection: RwLock::new(None),
        }
    }

    pub async fn set_connection(&self, connection: Arc<Connection>) {
        *self.connection.write().await = Some(connection);
    }

    async fn get_connection(&self) -> Option<Arc<Connection>> {
        self.connection.read().await.clone()
    }

    pub async fn emit_state_changed(&self, state: DaemonState) -> tuxnite_shared::error::Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(
                None::<&str>,
                "/id/tuxnite/Manager1",
                "id.tuxnite.Manager1",
                "StateChanged",
                &[&state.to_string()],
            ).await?;
        }
        Ok(())
    }

    pub async fn emit_health_changed(&self, health_json: &str) -> tuxnite_shared::error::Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(
                None::<&str>,
                "/id/tuxnite/Manager1",
                "id.tuxnite.Manager1",
                "HealthChanged",
                &[&health_json],
            ).await?;
        }
        Ok(())
    }

    pub async fn emit_error(&self, error_name: &str, message: &str) -> tuxnite_shared::error::Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(
                None::<&str>,
                "/id/tuxnite/Manager1",
                "id.tuxnite.Manager1",
                "Error",
                &[&error_name, &message],
            ).await?;
        }
        Ok(())
    }

    pub async fn emit_fortnite_update_available(&self, version: &str) -> tuxnite_shared::error::Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(
                None::<&str>,
                "/id/tuxnite/Manager1",
                "id.tuxnite.Manager1",
                "FortniteUpdateAvailable",
                &[&version],
            ).await?;
        }
        Ok(())
    }

    pub async fn emit_setup_progress(&self, step: &str, progress: u32) -> tuxnite_shared::error::Result<()> {
        if let Some(conn) = self.get_connection().await {
            let progress_str = progress.to_string();
            let _ = conn.emit_signal(
                None::<&str>,
                "/id/tuxnite/Manager1",
                "id.tuxnite.Manager1",
                "SetupProgress",
                &[&step, &*progress_str],
            ).await?;
        }
        Ok(())
    }

    pub async fn emit_setup_complete(&self, report: &SetupReport) -> tuxnite_shared::error::Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(
                None::<&str>,
                "/id/tuxnite/Manager1",
                "id.tuxnite.Manager1",
                "SetupComplete",
                &[&report],
            ).await?;
        }
        Ok(())
    }
}

impl Default for SignalEmitter {
    fn default() -> Self {
        Self::new()
    }
}