//! D-Bus interface definitions for TuxNite

use zbus::{proxy, interface};
use crate::types::*;

// Re-export types for D-Bus
pub use crate::types::{
    DaemonState, GraphicsBackend, ArmTranslationBackend, PerformanceProfile,
    DisplayMode, UpdateSource, GpuVendor, CpuVendor, LinuxDistro,
    Resolution, FpsMetrics, SystemMetrics, HealthStatus, GpuInfo, CpuInfo,
    SetupReport, CompatibilityReport, DisplayConfig, PerformanceConfig,
    InputConfig, FortniteConfig, GooglePlayConfig, MonitoringConfig, AdvancedConfig,
};

/// Manager interface implementation struct
pub struct ManagerInterface;

#[interface(name = "id.tuxnite.Manager1")]
impl ManagerInterface {
    // Properties
    #[zbus(property)]
    fn state(&self) -> String {
        DaemonState::Stopped.to_string()
    }

    #[zbus(property)]
    fn health_json(&self) -> String {
        "{}".to_string()
    }

    #[zbus(property)]
    fn graphics_backend(&self) -> String {
        GraphicsBackend::Auto.to_string()
    }

    #[zbus(property)]
    fn arm_translation(&self) -> String {
        ArmTranslationBackend::Auto.to_string()
    }

    #[zbus(property)]
    fn performance_profile(&self) -> String {
        PerformanceProfile::Balanced.to_string()
    }

    #[zbus(property)]
    fn current_resolution(&self) -> String {
        Resolution::default().to_string()
    }

    #[zbus(property)]
    fn current_fps_limit(&self) -> u32 {
        0
    }

    #[zbus(property)]
    fn gpu_usage(&self) -> f64 {
        0.0
    }

    #[zbus(property)]
    fn cpu_usage(&self) -> f64 {
        0.0
    }

    #[zbus(property)]
    fn ram_usage(&self) -> u64 {
        0
    }

    #[zbus(property)]
    fn fps(&self) -> f64 {
        0.0
    }

    #[zbus(property)]
    fn frame_time_ms(&self) -> f64 {
        0.0
    }

    // Methods
    /// Start Android container
    fn start_android(&self) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Stop Android container
    fn stop_android(&self) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Restart Android container
    fn restart_android(&self) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Launch Fortnite
    fn launch_fortnite(&self) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Launch Chrome
    fn launch_chrome(&self) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Open Play Store
    fn open_play_store(&self) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Set display resolution
    fn set_resolution(&self, _width: u32, _height: u32) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Set FPS limit (0 = uncapped)
    fn set_fps_limit(&self, _limit: u32) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Set performance profile
    fn set_performance_profile(&self, _profile: PerformanceProfile) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Set graphics backend
    fn set_graphics_backend(&self, _backend: GraphicsBackend) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Run first-time setup
    fn run_first_time_setup(&self) -> zbus::fdo::Result<SetupReport> {
        Ok(SetupReport::default())
    }

    /// Check for Fortnite updates
    fn check_fortnite_updates(&self) -> zbus::fdo::Result<String> {
        Ok("No updates".to_string())
    }

    /// Get diagnostics
    fn get_diagnostics(&self) -> zbus::fdo::Result<String> {
        Ok("{}".to_string())
    }

    /// Get full configuration
    fn get_config(&self) -> zbus::fdo::Result<String> {
        Ok("{}".to_string())
    }

    /// Set configuration (JSON)
    fn set_config(&self, _config_json: &str) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Apply display configuration
    fn apply_display_config(&self, _config: DisplayConfig) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Apply performance configuration
    fn apply_performance_config(&self, _config: PerformanceConfig) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Apply input configuration
    fn apply_input_config(&self, _config: InputConfig) -> zbus::fdo::Result<()> {
        Ok(())
    }

    /// Get available GPU backends
    fn get_available_gpu_backends(&self) -> zbus::fdo::Result<Vec<GraphicsBackend>> {
        Ok(vec![GraphicsBackend::Auto])
    }

    /// Get available ARM translation backends
    fn get_available_arm_backends(&self) -> zbus::fdo::Result<Vec<ArmTranslationBackend>> {
        Ok(vec![ArmTranslationBackend::Auto])
    }

    /// Get system information
    fn get_system_info(&self) -> zbus::fdo::Result<String> {
        Ok("{}".to_string())
    }

}

/// Proxy for the Manager interface (for clients)
#[proxy(
    interface = "id.tuxnite.Manager1",
    default_service = "id.tuxnite.Manager1",
    default_path = "/id/tuxnite/Manager1"
)]
pub trait ManagerProxy {
    // Properties
    #[zbus(property)]
    fn state(&self) -> zbus::fdo::Result<String>;

    #[zbus(property)]
    fn health_json(&self) -> zbus::fdo::Result<String>;

    #[zbus(property)]
    fn graphics_backend(&self) -> zbus::fdo::Result<String>;

    #[zbus(property)]
    fn arm_translation(&self) -> zbus::fdo::Result<String>;

    #[zbus(property)]
    fn performance_profile(&self) -> zbus::fdo::Result<String>;

    #[zbus(property)]
    fn current_resolution(&self) -> zbus::fdo::Result<String>;

    #[zbus(property)]
    fn current_fps_limit(&self) -> zbus::fdo::Result<u32>;

    #[zbus(property)]
    fn gpu_usage(&self) -> zbus::fdo::Result<f64>;

    #[zbus(property)]
    fn cpu_usage(&self) -> zbus::fdo::Result<f64>;

    #[zbus(property)]
    fn ram_usage(&self) -> zbus::fdo::Result<u64>;

    #[zbus(property)]
    fn fps(&self) -> zbus::fdo::Result<f64>;

    #[zbus(property)]
    fn frame_time_ms(&self) -> zbus::fdo::Result<f64>;

    // Methods
    fn start_android(&self) -> zbus::fdo::Result<()>;
    fn stop_android(&self) -> zbus::fdo::Result<()>;
    fn restart_android(&self) -> zbus::fdo::Result<()>;
    fn launch_fortnite(&self) -> zbus::fdo::Result<()>;
    fn launch_chrome(&self) -> zbus::fdo::Result<()>;
    fn open_play_store(&self) -> zbus::fdo::Result<()>;
    fn set_resolution(&self, width: u32, height: u32) -> zbus::fdo::Result<()>;
    fn set_fps_limit(&self, limit: u32) -> zbus::fdo::Result<()>;
    fn set_performance_profile(&self, profile: PerformanceProfile) -> zbus::fdo::Result<()>;
    fn set_graphics_backend(&self, backend: GraphicsBackend) -> zbus::fdo::Result<()>;
    fn run_first_time_setup(&self) -> zbus::fdo::Result<SetupReport>;
    fn check_fortnite_updates(&self) -> zbus::fdo::Result<String>;
    fn get_diagnostics(&self) -> zbus::fdo::Result<String>;
    fn get_config(&self) -> zbus::fdo::Result<String>;
    fn set_config(&self, config_json: &str) -> zbus::fdo::Result<()>;
    fn apply_display_config(&self, config: DisplayConfig) -> zbus::fdo::Result<()>;
    fn apply_performance_config(&self, config: PerformanceConfig) -> zbus::fdo::Result<()>;
    fn apply_input_config(&self, config: InputConfig) -> zbus::fdo::Result<()>;
    fn get_available_gpu_backends(&self) -> zbus::fdo::Result<Vec<GraphicsBackend>>;
    fn get_available_arm_backends(&self) -> zbus::fdo::Result<Vec<ArmTranslationBackend>>;
    fn get_system_info(&self) -> zbus::fdo::Result<String>;
}