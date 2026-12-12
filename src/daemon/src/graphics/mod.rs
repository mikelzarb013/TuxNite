//! Graphics Backend Manager - GPU detection and backend configuration

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug, warn};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct GraphicsManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    active_backend: RwLock<GraphicsBackend>,
    gpu_info: GpuInfo,
}

impl GraphicsManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let gpu_info = Self::detect_gpu().await;
        let backend = Self::select_best_backend(&gpu_info).await;
        
        let manager = Self {
            state,
            signals,
            active_backend: RwLock::new(backend),
            gpu_info,
        };

        // Apply backend configuration
        manager.apply_backend_config(backend).await?;

        Ok(manager)
    }

    async fn detect_gpu() -> GpuInfo {
        let mut info = GpuInfo::default();

        // Detect GPU vendor and model from lspci
        if let Ok(output) = run_command("lspci", &["-nn", "-d", "::0300", "::0380"]) {
            for line in output.lines() {
                if line.contains("AMD") || line.contains("Advanced Micro Devices") {
                    info.vendor = GpuVendor::Amd;
                    info.model = line.to_string();
                } else if line.contains("Intel") {
                    info.vendor = GpuVendor::Intel;
                    info.model = line.to_string();
                } else if line.contains("NVIDIA") {
                    info.vendor = GpuVendor::Nvidia;
                    info.model = line.to_string();
                }
            }
        }

        // Detect driver
        if let Ok(output) = run_command("glxinfo", &["-B"]) {
            for line in output.lines() {
                if line.contains("OpenGL renderer string") {
                    info.driver = line.split(':').nth(1).unwrap_or("").trim().to_string();
                }
                if line.contains("OpenGL version string") {
                    // Parse version
                }
            }
        }

        // Detect Vulkan version
        if let Ok(output) = run_command("vulkaninfo", &["--summary"]) {
            for line in output.lines() {
                if line.contains("apiVersion") {
                    info.vulkan_version = line.split('=').nth(1).unwrap_or("").trim().to_string();
                }
            }
        }

        // Detect Mesa version
        if let Ok(output) = run_command("glxinfo", &["|", "grep", "Mesa"]) {
            info.mesa_version = output.trim().to_string();
        }

        // Check Venus availability
        info.venus_available = Self::check_venus_available().await;

        info
    }

    async fn check_venus_available() -> bool {
        // Check if Mesa Venus ICD is installed
        std::path::Path::new("/usr/share/vulkan/icd.d/virtio_icd.x86_64.json").exists()
            || std::path::Path::new("/usr/share/vulkan/icd.d/virtio_icd.i686.json").exists()
    }

    async fn select_best_backend(gpu_info: &GpuInfo) -> GraphicsBackend {
        match gpu_info.vendor {
            GpuVendor::Amd => {
                if gpu_info.venus_available && gpu_info.vulkan_version.as_str() >= "1.3" {
                    GraphicsBackend::Venus
                } else {
                    GraphicsBackend::VirGL
                }
            }
            GpuVendor::Intel => {
                if gpu_info.venus_available && gpu_info.vulkan_version.as_str() >= "1.3" {
                    GraphicsBackend::Venus
                } else {
                    GraphicsBackend::VirGL
                }
            }
            GpuVendor::Nvidia => {
                // Check if proprietary driver
                if Self::has_nvidia_proprietary_driver().await {
                    if gpu_info.venus_available {
                        GraphicsBackend::Angle
                    } else {
                        GraphicsBackend::SwiftShader
                    }
                } else {
                    // Nouveau
                    if gpu_info.venus_available {
                        GraphicsBackend::Venus
                    } else {
                        GraphicsBackend::VirGL
                    }
                }
            }
            _ => GraphicsBackend::VirGL,
        }
    }

    async fn has_nvidia_proprietary_driver() -> bool {
        run_command("nvidia-smi", &[]).is_ok()
    }

    async fn apply_backend_config(&self, backend: GraphicsBackend) -> tuxnite_shared::error::Result<()> {
        info!("Applying graphics backend configuration: {:?}", backend);

        match backend {
            GraphicsBackend::Venus => {
                // Native Vulkan via Venus
                set_waydroid_prop("ro.hardware.gralloc", "minigbm_gbm_mesa")?;
                set_waydroid_prop("ro.hardware.egl", "mesa")?;
                set_waydroid_prop("ro.hardware.vulkan", match self.gpu_info.vendor {
                    GpuVendor::Amd => "radeon",
                    GpuVendor::Intel => "intel",
                    _ => "amdgpu",
                })?;
            }
            GraphicsBackend::VirGL => {
                // OpenGL via VirGL
                set_waydroid_prop("ro.hardware.gralloc", "minigbm_gbm_mesa")?;
                set_waydroid_prop("ro.hardware.egl", "mesa")?;
                set_waydroid_prop("ro.hardware.vulkan", "swiftshader")?;
            }
            GraphicsBackend::Angle => {
                // ANGLE (GLES -> Vulkan) for NVIDIA
                set_waydroid_prop("ro.hardware.gralloc", "default")?;
                set_waydroid_prop("ro.hardware.egl", "angle")?;
                set_waydroid_prop("ro.hardware.vulkan", "swiftshader")?;
            }
            GraphicsBackend::SwiftShader => {
                // Software rendering fallback
                set_waydroid_prop("ro.hardware.gralloc", "default")?;
                set_waydroid_prop("ro.hardware.egl", "swiftshader")?;
                set_waydroid_prop("ro.hardware.vulkan", "swiftshader")?;
            }
            GraphicsBackend::Auto => {
                let best = Self::select_best_backend(&self.gpu_info).await;
                return Box::pin(self.apply_backend_config(best)).await;
            }
            _ => {}
        }

        // Set shader cache
        if self.gpu_info.venus_available {
            std::env::set_var("MESA_SHADER_CACHE_DIR", tuxnite_shared::cache_dir().join("mesa"));
        }

        // Restart container to apply graphics changes
        self.restart_container().await?;

        Ok(())
    }

    async fn restart_container(&self) -> tuxnite_shared::error::Result<()> {
        stop_waydroid_session()?;
        restart_waydroid_container()?;
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        start_waydroid_session()?;
        Ok(())
    }

    pub async fn get_active_backend(&self) -> GraphicsBackend {
        *self.active_backend.read().await
    }

    pub async fn set_backend(&self, backend: GraphicsBackend) -> tuxnite_shared::error::Result<()> {
        info!("Setting graphics backend to {:?}", backend);
        self.apply_backend_config(backend).await?;
        *self.active_backend.write().await = backend;
        Ok(())
    }

    pub async fn get_available_backends(&self) -> tuxnite_shared::error::Result<Vec<GraphicsBackend>> {
        let mut backends = vec![GraphicsBackend::Auto];
        
        // Check what's available
        if self.gpu_info.venus_available {
            backends.push(GraphicsBackend::Venus);
            backends.push(GraphicsBackend::VirGL);
        }
        
        if Self::has_nvidia_proprietary_driver().await {
            backends.push(GraphicsBackend::Angle);
        }
        
        backends.push(GraphicsBackend::SwiftShader);
        
        Ok(backends)
    }

    pub async fn get_gpu_info(&self) -> GpuInfo {
        self.gpu_info.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_gpu_detection() {
        // Requires GPU
    }
}