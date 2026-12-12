//! Signal emission for D-Bus

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};
use zbus::{Connection, SignalContext};
use crate::types::*;
use crate::error::*;

pub struct SignalEmitter {
    connection: RwLock<Option<Arc<Connection>>>,
}

impl SignalEmitter {
    pub fn new() -> Self {
        Self {
            connection: RwLock::new(None),
        }
    }

    pub fn set_connection(&self, connection: Arc<Connection>) {
        *self.connection.blocking_write() = Some(connection);
    }

    async fn get_connection(&self) -> Option<Arc<Connection>> {
        self.connection.read().await.clone()
    }

    pub async fn emit_state_changed(&self, state: DaemonState) -> Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(&SignalContext::new(
                "id.tuxnite.Manager1",
                "/id/tuxnite/Manager1",
                "StateChanged",
                &[&state],
            )?).await;
        }
        Ok(())
    }

    pub async fn emit_health_changed(&self, health_json: &str) -> Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(&SignalContext::new(
                "id.tuxnite.Manager1",
                "/id/tuxnite/Manager1",
                "HealthChanged",
                &[&health_json],
            )?).await;
        }
        Ok(())
    }

    pub async fn emit_error(&self, error_name: &str, message: &str) -> Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(&SignalContext::new(
                "id.tuxnite.Manager1",
                "/id/tuxnite/Manager1",
                "Error",
                &[&error_name, &message],
            )?).await;
        }
        Ok(())
    }

    pub async fn emit_fortnite_update_available(&self, version: &str) -> Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(&SignalContext::new(
                "id.tuxnite.Manager1",
                "/id/tuxnite/Manager1",
                "FortniteUpdateAvailable",
                &[&version],
            )?).await;
        }
        Ok(())
    }

    pub async fn emit_setup_progress(&self, step: &str, progress: u32) -> Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(&SignalContext::new(
                "id.tuxnite.Manager1",
                "/id/tuxnite/Manager1",
                "SetupProgress",
                &[&step, &progress],
            )?).await;
        }
        Ok(())
    }

    pub async fn emit_setup_complete(&self, report: &SetupReport) -> Result<()> {
        if let Some(conn) = self.get_connection().await {
            let _ = conn.emit_signal(&SignalContext::new(
                "id.tuxnite.Manager1",
                "/id/tuxnite/Manager1",
                "SetupComplete",
                &[&report],
            )?).await;
        }
        Ok(())
    }
}

impl Default for SignalEmitter {
    fn default() -> Self {
        Self::new()
    }
}