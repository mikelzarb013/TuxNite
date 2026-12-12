//! Performance Manager - CPU/RAM allocation, presets, monitoring

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct PerformanceManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    config: RwLock<PerformanceConfig>,
}

impl PerformanceManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let config = PerformanceConfig::default();
        
        let manager = Self {
            state,
            signals,
            config: RwLock::new(config.clone()),
        };

        // Apply default preset
        manager.apply_preset(PerformanceProfile::Balanced).await?;

        Ok(manager)
    }

    pub async fn get_profile(&self) -> PerformanceProfile {
        self.config.read().await.profile
    }

    pub async fn get_config(&self) -> PerformanceConfig {
        self.config.read().await.clone()
    }

    pub async fn set_profile(&self, profile: PerformanceProfile) -> tuxnite_shared::error::Result<()> {
        info!("Setting performance profile to {:?}", profile);
        self.apply_preset(profile).await
    }

    async fn apply_preset(&self, profile: PerformanceProfile) -> tuxnite_shared::error::Result<()> {
        let config = match profile {
            PerformanceProfile::Maximum => PerformanceConfig {
                profile: PerformanceProfile::Maximum,
                cpu_cores: 0,  // Auto = all - 1
                ram_mb: 0,     // Auto = 80% system
                cpu_governor: "performance".to_string(),
                cpu_epp: "performance".to_string(),
                gpu_backend: GraphicsBackend::Auto,  // Will select best
                translation_backend: ArmTranslationBackend::Auto,
                cpu_affinity: vec![],
                background_apps_limit: "minimal".to_string(),
            },
            PerformanceProfile::Balanced => PerformanceConfig {
                profile: PerformanceProfile::Balanced,
                cpu_cores: 0,
                ram_mb: 0,
                cpu_governor: "powersave".to_string(),
                cpu_epp: "balance_performance".to_string(),
                gpu_backend: GraphicsBackend::Auto,
                translation_backend: ArmTranslationBackend::Auto,
                cpu_affinity: vec![],
                background_apps_limit: "balanced".to_string(),
            },
            PerformanceProfile::Compatibility => PerformanceConfig {
                profile: PerformanceProfile::Compatibility,
                cpu_cores: 4,
                ram_mb: 4096,
                cpu_governor: "schedutil".to_string(),
                cpu_epp: "balance_power".to_string(),
                gpu_backend: GraphicsBackend::VirGL,
                translation_backend: ArmTranslationBackend::Libhoudini,
                cpu_affinity: vec![],
                background_apps_limit: "normal".to_string(),
            },
            PerformanceProfile::Custom => {
                // Keep current custom config
                return Ok(());
            }
        };

        // Apply CPU governor
        Self::apply_cpu_governor(&config.cpu_governor).await?;
        
        // Apply CPU EPP
        Self::apply_cpu_epp(&config.cpu_epp).await?;

        // Apply RAM limit via cgroup
        Self::apply_ram_limit(config.ram_mb).await?;

        // Apply CPU affinity
        Self::apply_cpu_affinity(&config.cpu_affinity).await?;

        // Store config
        *self.config.write().await = config;

        Ok(())
    }

    pub async fn apply_config(&self, config: PerformanceConfig) -> tuxnite_shared::error::Result<()> {
        if config.profile != PerformanceProfile::Custom {
            return self.apply_preset(config.profile).await;
        }

        // Apply custom config
        Self::apply_cpu_governor(&config.cpu_governor).await?;
        Self::apply_cpu_epp(&config.cpu_epp).await?;
        Self::apply_ram_limit(config.ram_mb).await?;
        Self::apply_cpu_affinity(&config.cpu_affinity).await?;

        *self.config.write().await = config;

        Ok(())
    }

    async fn apply_cpu_governor(governor: &str) -> tuxnite_shared::error::Result<()> {
        if governor == "auto" {
            return Ok(());
        }

        info!("Setting CPU governor to {}", governor);
        
        // Use cpupower or write directly to sysfs
        let cpu_dirs = std::fs::read_dir("/sys/devices/system/cpu/")?;
        for entry in cpu_dirs.flatten() {
            if entry.file_name().to_string_lossy().starts_with("cpu") {
                let gov_path = entry.path().join("cpufreq/scaling_governor");
                if gov_path.exists() {
                    std::fs::write(&gov_path, governor)
                        .map_err(|e| TuxNiteError::Performance(format!("Failed to set governor: {}", e)))?;
                }
            }
        }

        Ok(())
    }

    async fn apply_cpu_epp(epp: &str) -> tuxnite_shared::error::Result<()> {
        if epp == "auto" {
            return Ok(());
        }

        info!("Setting CPU EPP to {}", epp);
        
        let epp_dirs = std::fs::read_dir("/sys/devices/system/cpu/")?;
        for entry in epp_dirs.flatten() {
            if entry.file_name().to_string_lossy().starts_with("cpu") {
                let epp_path = entry.path().join("cpufreq/energy_performance_preference");
                if epp_path.exists() {
                    std::fs::write(&epp_path, epp)
                        .map_err(|e| TuxNiteError::Performance(format!("Failed to set EPP: {}", e)))?;
                }
            }
        }

        Ok(())
    }

    async fn apply_ram_limit(ram_mb: u64) -> tuxnite_shared::error::Result<()> {
        if ram_mb == 0 {
            return Ok(());
        }

        info!("Setting RAM limit to {} MB", ram_mb);
        
        // Create cgroup for TuxNite if not exists
        let cgroup_path = "/sys/fs/cgroup/tuxnite";
        if !std::path::Path::new(cgroup_path).exists() {
            std::fs::create_dir_all(cgroup_path)?;
        }

        // Set memory limit (in bytes)
        let limit_bytes = ram_mb * 1024 * 1024;
        std::fs::write(format!("{}/memory.max", cgroup_path), limit_bytes.to_string())
            .map_err(|e| TuxNiteError::Performance(format!("Failed to set RAM limit: {}", e)))?;

        Ok(())
    }

    async fn apply_cpu_affinity(affinity: &[u32]) -> tuxnite_shared::error::Result<()> {
        if affinity.is_empty() {
            return Ok(());
        }

        info!("Setting CPU affinity to {:?}", affinity);
        
        let cgroup_path = "/sys/fs/cgroup/tuxnite";
        let cpus = affinity.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",");
        std::fs::write(format!("{}/cpuset.cpus", cgroup_path), cpus)
            .map_err(|e| TuxNiteError::Performance(format!("Failed to set CPU affinity: {}", e)))?;

        Ok(())
    }

    pub async fn set_cpu_cores(&self, cores: u32) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.cpu_cores = cores;
        
        if config.profile == PerformanceProfile::Custom {
            Self::apply_cpu_affinity(&config.cpu_affinity).await?;
        }
        
        Ok(())
    }

    pub async fn set_ram_mb(&self, ram_mb: u64) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.ram_mb = ram_mb;
        
        if config.profile == PerformanceProfile::Custom {
            Self::apply_ram_limit(ram_mb).await?;
        }
        
        Ok(())
    }

    pub async fn set_cpu_governor(&self, governor: String) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.cpu_governor = governor.clone();
        config.profile = PerformanceProfile::Custom;
        Self::apply_cpu_governor(&governor).await
    }

    pub async fn set_cpu_epp(&self, epp: String) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.cpu_epp = epp.clone();
        config.profile = PerformanceProfile::Custom;
        Self::apply_cpu_epp(&epp).await
    }

    pub async fn set_background_apps_limit(&self, limit: String) -> tuxnite_shared::error::Result<()> {
        let mut config = self.config.write().await;
        config.background_apps_limit = limit.clone();
        config.profile = PerformanceProfile::Custom;
        
        // Apply Android-side background app limit
        match limit.as_str() {
            "minimal" => {
                waydroid_shell("settings put global background_check_enabled 0")?;
                waydroid_shell("settings put global device_idle_constants_disabled 1")?;
            }
            "balanced" => {
                waydroid_shell("settings put global background_check_enabled 1")?;
            }
            "normal" => {
                waydroid_shell("settings put global background_check_enabled 1")?;
            }
            _ => {}
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_performance_presets() {
        let config = PerformanceConfig::default();
        assert_eq!(config.profile, PerformanceProfile::Balanced);
    }
}