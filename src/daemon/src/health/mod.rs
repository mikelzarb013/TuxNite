//! Health monitoring and crash recovery

use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{info, warn, error};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct HealthManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
}

impl HealthManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        Ok(Self { state, signals })
    }

    pub async fn start(&self) -> tuxnite_shared::error::Result<()> {
        info!("Starting health monitor with crash recovery");
        
        let state = self.state.clone();
        let signals = self.signals.clone();
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(10));
            loop {
                interval.tick().await;
                
                if let Err(e) = Self::check_and_recover(&state, &signals).await {
                    error!("Health check failed: {}", e);
                }
            }
        });

        Ok(())
    }

    async fn check_and_recover(state: &Arc<DaemonStateManager>, signals: &Arc<SignalEmitter>) -> tuxnite_shared::error::Result<()> {
        let current_state = state.get_state().await;
        
        // Only recover if we're supposed to be running
        if current_state != DaemonState::Running && current_state != DaemonState::Starting {
            return Ok(());
        }

        // Check container
        if !is_waydroid_container_running() {
            warn!("Waydroid container not running, attempting recovery");
            signals.emit_error("ContainerStopped", "Waydroid container stopped unexpectedly").await?;
            
            run_sudo_command("systemctl", &["--user", "start", "waydroid-container"])?;
            tokio::time::sleep(Duration::from_secs(5)).await;
        }

        // Check session
        if !is_waydroid_session_running() {
            warn!("Waydroid session not running, attempting recovery");
            signals.emit_error("SessionStopped", "Waydroid session stopped unexpectedly").await?;
            
            start_waydroid_session()?;
            tokio::time::sleep(Duration::from_secs(10)).await;
        }

        // Check composer HAL
        let composer_alive = check_composer_hal().await;
        if !composer_alive {
            warn!("Composer HAL not responding, attempting recovery");
            signals.emit_error("ComposerDead", "Android composer HAL died").await?;
            
            // Restart audio HAL as it often fixes composer issues
            Self::restart_audio_hal().await?;
        }

        // Check Android boot
        let boot_completed = check_android_boot().await;
        if !boot_completed {
            warn!("Android boot not completed");
        }

        // Check network
        let ip_assigned = check_ip_assigned().await;
        if !ip_assigned {
            warn!("No IP assigned, attempting network repair");
            Self::repair_network().await?;
        }

        // Update health status
        let health = HealthStatus {
            session_running: is_waydroid_session_running(),
            container_running: is_waydroid_container_running(),
            composer_hal_alive: composer_alive,
            composer_connection_fresh: true, // Would check binder
            android_boot_completed: boot_completed,
            ip_assigned,
        };
        
        state.update_health(health).await;
        signals.emit_health_changed(&state.get_health_json().await).await?;

        Ok(())
    }

    async fn restart_audio_hal() -> tuxnite_shared::error::Result<()> {
        info!("Restarting Android audio HAL");
        waydroid_shell("setprop ctl.restart audioserver")?;
        tokio::time::sleep(Duration::from_secs(3)).await;
        Ok(())
    }

    async fn repair_network() -> tuxnite_shared::error::Result<()> {
        info!("Repairing network (DNS, nftables)");
        // This would run the net-doctor script from liwinux
        run_command("bash", &["-c", "scripts/liw-net-doctor.sh"])?;
        Ok(())
    }
}

async fn check_composer_hal() -> bool {
    run_command("pgrep", &["-f", "waydroid.*composer"])
        .map(|_| true)
        .unwrap_or(false)
}

async fn check_android_boot() -> bool {
    waydroid_shell("getprop sys.boot_completed")
        .map(|output| output.trim() == "1")
        .unwrap_or(false)
}

async fn check_ip_assigned() -> bool {
    run_command("ip", &["addr", "show", "waydroid0"])
        .map(|output| output.contains("inet "))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_manager() {
        // Requires Waydroid
    }
}