//! Daemon state management

use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{info, debug, warn};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;

pub struct DaemonStateManager {
    state: Arc<RwLock<DaemonState>>,
    health: Arc<RwLock<HealthStatus>>,
    last_diagnostics: Arc<RwLock<String>>,
}

impl DaemonStateManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(DaemonState::Stopped)),
            health: Arc::new(RwLock::new(HealthStatus::default())),
            last_diagnostics: Arc::new(RwLock::new(String::new())),
        }
    }

    pub async fn get_state(&self) -> DaemonState {
        *self.state.read().await
    }

    pub async fn set_state(&self, state: DaemonState) {
        let mut s = self.state.write().await;
        *s = state;
        debug!("Daemon state changed to: {:?}", state);
    }

    pub async fn get_health(&self) -> HealthStatus {
        self.health.read().await.clone()
    }

    pub async fn update_health(&self, health: HealthStatus) {
        *self.health.write().await = health;
    }

    pub async fn get_health_json(&self) -> String {
        let health = self.get_health().await;
        serde_json::to_string(&health).unwrap_or_default()
    }

    pub async fn get_diagnostics(&self) -> String {
        self.last_diagnostics.read().await.clone()
    }

    pub async fn update_diagnostics(&self, diagnostics: String) {
        *self.last_diagnostics.write().await = diagnostics;
    }

    pub async fn start_health_monitor(&self) -> tuxnite_shared::error::Result<()> {
        info!("Starting health monitor");
        let health_ref = self.health.clone();
        
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(5));
            loop {
                interval.tick().await;
                if let Err(e) = check_health(&health_ref).await {
                    warn!("Health check failed: {}", e);
                }
            }
        });

        Ok(())
    }

    pub async fn get_system_info(&self) -> tuxnite_shared::error::Result<String> {
        let cpu_vendor = detect_cpu_vendor();
        let kvm = check_kvm();
        let binder = check_binder_module();
        let ashmem = check_ashmem_module();
        let wayland = is_wayland_session();
        let ram_gb = get_total_ram_gb();
        let distro = detect_distro();

        let info = serde_json::json!({
            "cpu_vendor": format!("{:?}", cpu_vendor),
            "kvm_supported": kvm,
            "binder_supported": binder,
            "ashmem_supported": ashmem,
            "wayland_session": wayland,
            "total_ram_gb": ram_gb,
            "distro": format!("{:?}", distro),
            "waydroid_session_running": is_waydroid_session_running(),
            "waydroid_container_running": is_waydroid_container_running(),
        });

        Ok(serde_json::to_string_pretty(&info)?)
    }
}

async fn check_health(health_ref: &RwLock<HealthStatus>) -> tuxnite_shared::error::Result<()> {
    let session_running = is_waydroid_session_running();
    let container_running = is_waydroid_container_running();

    // Check composer HAL
    let composer_hal_alive = check_composer_hal().await;
    
    // Check composer connection
    let composer_connection_fresh = check_composer_connection().await;

    // Check Android boot completed
    let android_boot_completed = check_android_boot().await;

    // Check IP assigned
    let ip_assigned = check_ip_assigned().await;

    let health = HealthStatus {
        session_running,
        container_running,
        composer_hal_alive,
        composer_connection_fresh,
        android_boot_completed,
        ip_assigned,
    };

    *health_ref.write().await = health;
    Ok(())
}

async fn check_composer_hal() -> bool {
    // Check if waydroid composer process is running
    run_command("pgrep", &["-f", "waydroid.*composer"])
        .map(|_| true)
        .unwrap_or(false)
}

async fn check_composer_connection() -> bool {
    // Check if binder connection is fresh
    // This is a simplified check - in reality would check binder state
    true
}

async fn check_android_boot() -> bool {
    // Check Android boot completed property
    waydroid_shell("getprop sys.boot_completed")
        .map(|output| output.trim() == "1")
        .unwrap_or(false)
}

async fn check_ip_assigned() -> bool {
    // Check if waydroid0 interface has IP
    run_command("ip", &["addr", "show", "waydroid0"])
        .map(|output| output.contains("inet "))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_state_management() {
        let manager = DaemonStateManager::new();
        assert_eq!(manager.get_state().await, DaemonState::Stopped);
        
        manager.set_state(DaemonState::Running).await;
        assert_eq!(manager.get_state().await, DaemonState::Running);
    }
}