//! D-Bus interface definitions for TuxNite

use zbus::{interface, proxy, dbus_proxy, dbus_interface};
use zvariant_derive::{Type, OwnedValue, Dict, Str, Array, OwnedDict, OwnedArray};
use serde::{Deserialize, Serialize};
use crate::types::*;

// Re-export types for D-Bus
pub use crate::types::{
    DaemonState, GraphicsBackend, ArmTranslationBackend, PerformanceProfile,
    DisplayMode, UpdateSource, GpuVendor, CpuVendor, LinuxDistro,
    Resolution, FpsMetrics, SystemMetrics, HealthStatus, GpuInfo, CpuInfo,
    SetupReport, CompatibilityReport, DisplayConfig, PerformanceConfig,
    InputConfig, FortniteConfig, GooglePlayConfig, MonitoringConfig, AdvancedConfig,
};

/// TuxNite Manager D-Bus Interface
#[dbus_interface(name = "id.tuxnite.Manager1")]
pub trait Manager {
    // Properties
    #[dbus_property]
    fn state(&self) -> DaemonState;

    #[dbus_property]
    fn health_json(&self) -> String;

    #[dbus_property]
    fn graphics_backend(&self) -> GraphicsBackend;

    #[dbus_property]
    fn arm_translation(&self) -> ArmTranslationBackend;

    #[dbus_property]
    fn performance_profile(&self) -> PerformanceProfile;

    #[dbus_property]
    fn current_resolution(&self) -> Resolution;

    #[dbus_property]
    fn current_fps_limit(&self) -> u32;

    #[dbus_property]
    fn gpu_usage(&self) -> f64;

    #[dbus_property]
    fn cpu_usage(&self) -> f64;

    #[dbus_property]
    fn ram_usage(&self) -> u64;

    #[dbus_property]
    fn fps(&self) -> f64;

    #[dbus_property]
    fn frame_time_ms(&self) -> f64;

    // Methods
    /// Start Android container
    fn start_android(&self) -> zbus::Result<()>;

    /// Stop Android container
    fn stop_android(&self) -> zbus::Result<()>;

    /// Restart Android container
    fn restart_android(&self) -> zbus::Result<()>;

    /// Launch Fortnite
    fn launch_fortnite(&self) -> zbus::Result<()>;

    /// Launch Chrome
    fn launch_chrome(&self) -> zbus::Result<()>;

    /// Open Play Store
    fn open_play_store(&self) -> zbus::Result<()>;

    /// Set display resolution
    fn set_resolution(&self, width: u32, height: u32) -> zbus::Result<()>;

    /// Set FPS limit (0 = uncapped)
    fn set_fps_limit(&self, limit: u32) -> zbus::Result<()>;

    /// Set performance profile
    fn set_performance_profile(&self, profile: PerformanceProfile) -> zbus::Result<()>;

    /// Set graphics backend
    fn set_graphics_backend(&self, backend: GraphicsBackend) -> zbus::Result<()>;

    /// Run first-time setup
    fn run_first_time_setup(&self) -> zbus::Result<SetupReport>;

    /// Check for Fortnite updates
    fn check_fortnite_updates(&self) -> zbus::Result<String>;

    /// Get diagnostics
    fn get_diagnostics(&self) -> zbus::Result<String>;

    /// Get full configuration
    fn get_config(&self) -> zbus::Result<String>;

    /// Set configuration (JSON)
    fn set_config(&self, config_json: &str) -> zbus::Result<()>;

    /// Apply display configuration
    fn apply_display_config(&self, config: DisplayConfig) -> zbus::Result<()>;

    /// Apply performance configuration
    fn apply_performance_config(&self, config: PerformanceConfig) -> zbus::Result<()>;

    /// Apply input configuration
    fn apply_input_config(&self, config: InputConfig) -> zbus::Result<()>;

    /// Get available GPU backends
    fn get_available_gpu_backends(&self) -> zbus::Result<Vec<GraphicsBackend>>;

    /// Get available ARM translation backends
    fn get_available_arm_backends(&self) -> zbus::Result<Vec<ArmTranslationBackend>>;

    /// Get system information
    fn get_system_info(&self) -> zbus::Result<String>;

    // Signals
    #[dbus_signal]
    fn state_changed(&self, new_state: DaemonState) -> zbus::Result<()>;

    #[dbus_signal]
    fn health_changed(&self, health_json: &str) -> zbus::Result<()>;

    #[dbus_signal]
    fn error(&self, error_name: &str, message: &str) -> zbus::Result<()>;

    #[dbus_signal]
    fn fortnite_update_available(&self, version: &str) -> zbus::Result<()>;

    #[dbus_signal]
    fn setup_progress(&self, step: &str, progress: u32) -> zbus::Result<()>;

    #[dbus_signal]
    fn setup_complete(&self, report: SetupReport) -> zbus::Result<()>;
}

/// Proxy for the Manager interface (for clients)
#[dbus_proxy(
    interface = "id.tuxnite.Manager1",
    default_service = "id.tuxnite.Manager1",
    default_path = "/id/tuxnite/Manager1"
)]
pub trait ManagerProxy {
    // Properties
    #[dbus_property]
    fn state(&self) -> zbus::Result<DaemonState>;

    #[dbus_property]
    fn health_json(&self) -> zbus::Result<String>;

    #[dbus_property]
    fn graphics_backend(&self) -> zbus::Result<GraphicsBackend>;

    #[dbus_property]
    fn arm_translation(&self) -> zbus::Result<ArmTranslationBackend>;

    #[dbus_property]
    fn performance_profile(&self) -> zbus::Result<PerformanceProfile>;

    #[dbus_property]
    fn current_resolution(&self) -> zbus::Result<Resolution>;

    #[dbus_property]
    fn current_fps_limit(&self) -> zbus::Result<u32>;

    #[dbus_property]
    fn gpu_usage(&self) -> zbus::Result<f64>;

    #[dbus_property]
    fn cpu_usage(&self) -> zbus::Result<f64>;

    #[dbus_property]
    fn ram_usage(&self) -> zbus::Result<u64>;

    #[dbus_property]
    fn fps(&self) -> zbus::Result<f64>;

    #[dbus_property]
    fn frame_time_ms(&self) -> zbus::Result<f64>;

    // Methods
    fn start_android(&self) -> zbus::Result<()>;
    fn stop_android(&self) -> zbus::Result<()>;
    fn restart_android(&self) -> zbus::Result<()>;
    fn launch_fortnite(&self) -> zbus::Result<()>;
    fn launch_chrome(&self) -> zbus::Result<()>;
    fn open_play_store(&self) -> zbus::Result<()>;
    fn set_resolution(&self, width: u32, height: u32) -> zbus::Result<()>;
    fn set_fps_limit(&self, limit: u32) -> zbus::Result<()>;
    fn set_performance_profile(&self, profile: PerformanceProfile) -> zbus::Result<()>;
    fn set_graphics_backend(&self, backend: GraphicsBackend) -> zbus::Result<()>;
    fn run_first_time_setup(&self) -> zbus::Result<SetupReport>;
    fn check_fortnite_updates(&self) -> zbus::Result<String>;
    fn get_diagnostics(&self) -> zbus::Result<String>;
    fn get_config(&self) -> zbus::Result<String>;
    fn set_config(&self, config_json: &str) -> zbus::Result<()>;
    fn apply_display_config(&self, config: DisplayConfig) -> zbus::Result<()>;
    fn apply_performance_config(&self, config: PerformanceConfig) -> zbus::Result<()>;
    fn apply_input_config(&self, config: InputConfig) -> zbus::Result<()>;
    fn get_available_gpu_backends(&self) -> zbus::Result<Vec<GraphicsBackend>>;
    fn get_available_arm_backends(&self) -> zbus::Result<Vec<ArmTranslationBackend>>;
    fn get_system_info(&self) -> zbus::Result<String>;

    // Signals
    #[dbus_signal]
    fn state_changed(&self, new_state: DaemonState);
    #[dbus_signal]
    fn health_changed(&self, health_json: &str);
    #[dbus_signal]
    fn error(&self, error_name: &str, message: &str);
    #[dbus_signal]
    fn fortnite_update_available(&self, version: &str);
    #[dbus_signal]
    fn setup_progress(&self, step: &str, progress: u32);
    #[dbus_signal]
    fn setup_complete(&self, report: SetupReport);
}