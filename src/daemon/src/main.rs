//! TuxNite Daemon (tuxnited)
//! Systemd user service managing Android container lifecycle and providing D-Bus API

use std::sync::Arc;
use tokio::signal;
use tracing::{info, error, warn, debug};
use zbus::{ConnectionBuilder, DBusError};
use zbus::names::{BusName, InterfaceName, MemberName, ObjectPath};
use crate::Manager;
use crate::types::*;
use crate::error::*;
use crate::util::*;

mod manager;
mod virtualization;
mod arm_translation;
mod graphics;
mod display;
mod performance;
mod input;
mod google_play;
mod fortnite;
mod chrome;
mod setup;
mod monitoring;
mod health;

use manager::ManagerImpl;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    init_logging()?;

    info!("Starting TuxNite Daemon v{}", env!("CARGO_PKG_VERSION"));

    // Ensure required directories exist
    ensure_dirs()?;

    // Load configuration
    let config = crate::config::load_config(None).unwrap_or_default();
    info!("Configuration loaded");

    // Create manager implementation
    let manager = Arc::new(ManagerImpl::new(config).await?);

    // Connect to session bus
    let connection = ConnectionBuilder::session()?
        .name(DBUS_SERVICE)?
        .serve_at(DBUS_PATH, manager.clone())?
        .build()
        .await?;

    info!("Connected to D-Bus session bus as {}", DBUS_SERVICE);

    // Register D-Bus interface
    let _ = connection.object_server().at(DBUS_PATH, manager.clone()).await?;

    // Start background tasks
    let manager_clone = manager.clone();
    tokio::spawn(async move {
        if let Err(e) = manager_clone.start_health_monitor().await {
            error!("Health monitor error: {}", e);
        }
    });

    let manager_clone = manager.clone();
    tokio::spawn(async move {
        if let Err(e) = manager_clone.start_metrics_collection().await {
            error!("Metrics collection error: {}", e);
        }
    });

    // Handle shutdown signals
    let shutdown_manager = manager.clone();
    tokio::spawn(async move {
        match signal::ctrl_c().await {
            Ok(()) => {
                info!("Received shutdown signal");
                if let Err(e) = shutdown_manager.shutdown().await {
                    error!("Shutdown error: {}", e);
                }
            }
            Err(e) => {
                error!("Failed to listen for shutdown signal: {}", e);
            }
        }
    });

    info!("TuxNite Daemon running. Press Ctrl+C to stop.");

    // Keep running until shutdown
    let _ = connection.wait_for_disconnect().await;

    info!("TuxNite Daemon stopped");
    Ok(())
}

fn init_logging() -> Result<()> {
    use tracing_subscriber::{fmt, EnvFilter};
    use tracing_subscriber::prelude::*;

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tuxnited=debug"));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    // Also log to file
    let log_file = crate::log_file();
    let file_appender = tracing_appender::rolling::daily(
        log_file.parent().unwrap_or(&std::path::PathBuf::from("/tmp")),
        log_file.file_name().unwrap_or_else(|| std::ffi::OsStr::new("tuxnite.log"))
    );
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let file_layer = fmt::layer()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(true);

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .with(file_layer)
        .init();

    Ok(())
}

fn ensure_dirs() -> Result<()> {
    let dirs = vec![
        crate::data_dir(),
        crate::cache_dir(),
        crate::config_dir(),
        crate::data_dir().join("profiles"),
        crate::data_dir().join("translation_cache"),
        crate::data_dir().join("shader_cache"),
        crate::cache_dir().join("mesa"),
    ];

    for dir in dirs {
        ensure_dir(&dir)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_daemon_startup() {
        // This would require a D-Bus session bus
        // Run only in integration test environment
    }
}