//! ARM Translation Manager - libndk/libhoudini integration

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug, warn};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct ArmTranslationManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    active_backend: RwLock<ArmTranslationBackend>,
}

impl ArmTranslationManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let manager = Self {
            state,
            signals,
            active_backend: RwLock::new(ArmTranslationBackend::Auto),
        };

        // Detect and set active backend
        let backend = manager.detect_best_backend().await;
        manager.set_backend_internal(backend).await?;

        Ok(manager)
    }

    async fn detect_best_backend(&self) -> ArmTranslationBackend {
        let cpu_vendor = detect_cpu_vendor();
        
        match cpu_vendor {
            CpuVendor::AuthenticAMD => {
                if self.is_libndk_available().await {
                    ArmTranslationBackend::Libndk
                } else if self.is_libhoudini_available().await {
                    ArmTranslationBackend::Libhoudini
                } else {
                    ArmTranslationBackend::None
                }
            }
            CpuVendor::GenuineIntel => {
                if self.is_libhoudini_available().await {
                    ArmTranslationBackend::Libhoudini
                } else if self.is_libndk_available().await {
                    ArmTranslationBackend::Libndk
                } else {
                    ArmTranslationBackend::None
                }
            }
            _ => {
                if self.is_libndk_available().await {
                    ArmTranslationBackend::Libndk
                } else if self.is_libhoudini_available().await {
                    ArmTranslationBackend::Libhoudini
                } else {
                    ArmTranslationBackend::None
                }
            }
        }
    }

    async fn is_libndk_available(&self) -> bool {
        // Check if waydroid_script can install libndk
        run_command("python3", &["-c", "import waydroid_script"])
            .is_ok()
    }

    async fn is_libhoudini_available(&self) -> bool {
        // Check if waydroid_script can install libhoudini
        run_command("python3", &["-c", "import waydroid_script"])
            .is_ok()
    }

    async fn set_backend_internal(&self, backend: ArmTranslationBackend) -> tuxnite_shared::error::Result<()> {
        let actual_backend = match backend {
            ArmTranslationBackend::Auto => self.detect_best_backend().await,
            other => other,
        };
        
        match actual_backend {
            ArmTranslationBackend::Libndk => {
                self.install_libndk().await?;
            }
            ArmTranslationBackend::Libhoudini => {
                self.install_libhoudini().await?;
            }
            ArmTranslationBackend::None => {
                info!("ARM translation disabled");
                return Ok(());
            }
            _ => return Err(TuxNiteError::ArmTranslation("Unknown backend".to_string())),
        }
        
        // Configure ABI lists
        self.configure_abi_lists().await?;
        
        // Restart container to apply changes
        self.restart_container().await?;
        
        Ok(())
    }

    async fn install_libndk(&self) -> tuxnite_shared::error::Result<()> {
        info!("Installing libndk ARM translation layer");
        
        // Use waydroid_script to install libndk
        let output = run_command("python3", &[
            "-m", "waydroid_script", "install", "libndk"
        ])?;
        
        info!("libndk installation output: {}", output);
        
        // Verify installation
        self.verify_translation("libndk_translation.so").await?;
        
        Ok(())
    }

    async fn install_libhoudini(&self) -> tuxnite_shared::error::Result<()> {
        info!("Installing libhoudini ARM translation layer");
        
        let output = run_command("python3", &[
            "-m", "waydroid_script", "install", "libhoudini"
        ])?;
        
        info!("libhoudini installation output: {}", output);
        
        self.verify_translation("libhoudini.so").await?;
        
        Ok(())
    }

    async fn verify_translation(&self, expected_bridge: &str) -> tuxnite_shared::error::Result<()> {
        let bridge = get_waydroid_prop("ro.dalvik.vm.native.bridge")?;
        
        if bridge.contains(expected_bridge) {
            info!("ARM translation verified: {}", bridge);
            Ok(())
        } else {
            Err(TuxNiteError::ArmTranslation(format!(
                "Expected {} but got {}", expected_bridge, bridge
            )))
        }
    }

    async fn configure_abi_lists(&self) -> tuxnite_shared::error::Result<()> {
        info!("Configuring CPU ABI lists for ARM64 support");
        
        set_waydroid_prop("ro.product.cpu.abilist", "x86_64,x86,arm64-v8a,armeabi-v7a,armeabi")?;
        set_waydroid_prop("ro.product.cpu.abilist32", "x86,armeabi-v7a,armeabi")?;
        set_waydroid_prop("ro.product.cpu.abilist64", "x86_64,arm64-v8a")?;
        set_waydroid_prop("ro.enable.native.bridge.exec", "1")?;
        set_waydroid_prop("ro.vendor.enable.native.bridge.exec", "1")?;
        set_waydroid_prop("ro.vendor.enable.native.bridge.exec64", "1")?;
        set_waydroid_prop("ro.ndk_translation.version", "0.2.3")?;
        set_waydroid_prop("ro.dalvik.vm.isa.arm", "x86")?;
        set_waydroid_prop("ro.dalvik.vm.isa.arm64", "x86_64")?;
        
        Ok(())
    }

    async fn restart_container(&self) -> tuxnite_shared::error::Result<()> {
        info!("Restarting Waydroid container to apply ARM translation");
        stop_waydroid_session()?;
        restart_waydroid_container()?;
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        start_waydroid_session()?;
        Ok(())
    }

    pub async fn get_active_backend(&self) -> ArmTranslationBackend {
        *self.active_backend.read().await
    }

    pub async fn set_backend(&self, backend: ArmTranslationBackend) -> tuxnite_shared::error::Result<()> {
        info!("Setting ARM translation backend to {:?}", backend);
        self.set_backend_internal(backend).await?;
        *self.active_backend.write().await = backend;
        Ok(())
    }

    pub async fn get_available_backends(&self) -> tuxnite_shared::error::Result<Vec<ArmTranslationBackend>> {
        let mut backends = vec![ArmTranslationBackend::Auto];
        
        if self.is_libndk_available().await {
            backends.push(ArmTranslationBackend::Libndk);
        }
        if self.is_libhoudini_available().await {
            backends.push(ArmTranslationBackend::Libhoudini);
        }
        backends.push(ArmTranslationBackend::None);
        
        Ok(backends)
    }

    pub async fn verify_installation(&self) -> tuxnite_shared::error::Result<bool> {
        let bridge = get_waydroid_prop("ro.dalvik.vm.native.bridge").unwrap_or_default();
        Ok(bridge.contains("libndk") || bridge.contains("libhoudini"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_arm_translation_detection() {
        // Requires waydroid_script installed
    }
}