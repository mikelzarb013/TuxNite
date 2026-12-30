//! TuxNite Daemon (tuxnited)
//! Systemd user service managing Android container lifecycle and providing D-Bus API

use std::sync::Arc;
use tokio::signal;
use tracing::{info, error, warn};
use zbus::connection::Builder;
use tuxnite_shared::{DBUS_SERVICE, DBUS_PATH, types::*, error::*, util::*};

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
use virtualization::VirtualizationManager;
use arm_translation::ArmTranslationManager;
use graphics::GraphicsManager;
use display::DisplayManager;
use performance::PerformanceManager;
use input::InputManager;
use google_play::GooglePlayManager;
use fortnite::FortniteManager;

#[tokio::main]
async fn main() -> tuxnite_shared::error::Result<()> {
    // Initialize logging
    init_logging()?;

    info!("Starting TuxNite Daemon v{}", env!("CARGO_PKG_VERSION"));

    // Ensure required directories exist
    ensure_dirs()?;

    // Load configuration
    let config = tuxnite_shared::config::load_config(None).unwrap_or_default();
    info!("Configuration loaded");

    // Create manager implementation
    let mut manager = ManagerImpl::new(config.clone()).await?;

    // Connect to session bus
    let connection = Builder::session()?
        .name(DBUS_SERVICE)?
        .build()
        .await?;

    info!("Connected to D-Bus session bus as {}", DBUS_SERVICE);

    // Keep connection for signal emission
    let connection_arc = Arc::new(connection);

    // Set connection on manager for signal emission
    manager.set_connection(connection_arc.clone()).await;

    // Register D-Bus interface (takes ownership of manager, wraps in Arc<RwLock> internally)
    let _ = connection_arc.object_server().at(DBUS_PATH, manager).await?;

    // D-Bus interface is registered via object_server().at()

    // Create a separate manager instance for background tasks
    let mut bg_manager = ManagerImpl::new(config).await?;
    // Also set connection on background manager for signal emission
    bg_manager.set_connection(connection_arc.clone()).await;
    let bg_manager = Arc::new(bg_manager);

    // Start background tasks
    let manager_clone = bg_manager.clone();
    tokio::spawn(async move {
        if let Err(e) = manager_clone.start_health_monitor().await {
            error!("Health monitor error: {}", e);
        }
    });

    let manager_clone = bg_manager.clone();
    tokio::spawn(async move {
        if let Err(e) = manager_clone.start_metrics_collection().await {
            error!("Metrics collection error: {}", e);
        }
    });

    // Handle shutdown signals
    let shutdown_manager = bg_manager.clone();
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
    <zbus::Connection as Clone>::clone(&connection_arc).graceful_shutdown().await;

    info!("TuxNite Daemon stopped");
    Ok(())
}

fn init_logging() -> tuxnite_shared::error::Result<()> {
    use tracing_subscriber::{fmt, EnvFilter};
    use tracing_subscriber::prelude::*;
    use tracing_appender;

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tuxnited=debug"));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true);

    // Also log to file
    let log_file = tuxnite_shared::log_file();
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

fn ensure_dirs() -> tuxnite_shared::error::Result<()> {
    let dirs: Vec<std::path::PathBuf> = vec![
        tuxnite_shared::data_dir(),
        tuxnite_shared::cache_dir(),
        tuxnite_shared::config_dir(),
        tuxnite_shared::data_dir().join("profiles"),
        tuxnite_shared::data_dir().join("translation_cache"),
        tuxnite_shared::data_dir().join("shader_cache"),
        tuxnite_shared::cache_dir().join("mesa"),
    ];

    for dir in dirs {
        tuxnite_shared::ensure_dir(&dir)?;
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