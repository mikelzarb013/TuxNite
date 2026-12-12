//! Core type definitions for TuxNite

use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, EnumIter};
use zvariant_derive::Type;
use zvariant::{Value, OwnedValue, Type as ZVariantType};
use std::convert::TryFrom;

/// TuxNite daemon state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum DaemonState {
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
    Unknown,
}

impl Default for DaemonState {
    fn default() -> Self {
        Self::Stopped
    }
}

impl TryFrom<OwnedValue> for DaemonState {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid DaemonState".into()))
    }
}

/// Graphics backend type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum GraphicsBackend {
    Auto,
    Venus,
    VirGL,
    Angle,
    SwiftShader,
    Unknown,
}

impl Default for GraphicsBackend {
    fn default() -> Self {
        Self::Auto
    }
}

impl TryFrom<OwnedValue> for GraphicsBackend {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid GraphicsBackend".into()))
    }
}

/// ARM translation backend
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum ArmTranslationBackend {
    Auto,
    Libndk,
    Libhoudini,
    None,
    Unknown,
}

impl Default for ArmTranslationBackend {
    fn default() -> Self {
        Self::Auto
    }
}

impl TryFrom<OwnedValue> for ArmTranslationBackend {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid ArmTranslationBackend".into()))
    }
}

/// Performance profile
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum PerformanceProfile {
    Maximum,
    Balanced,
    Compatibility,
    Custom,
}

impl Default for PerformanceProfile {
    fn default() -> Self {
        Self::Balanced
    }
}

impl TryFrom<OwnedValue> for PerformanceProfile {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid PerformanceProfile".into()))
    }
}

/// Display mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum DisplayMode {
    Fullscreen,
    Borderless,
    Windowed,
}

impl Default for DisplayMode {
    fn default() -> Self {
        Self::Fullscreen
    }
}

impl TryFrom<OwnedValue> for DisplayMode {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid DisplayMode".into()))
    }
}

/// Fortnite update source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum UpdateSource {
    EpicGamesStore,
    GooglePlay,
    Unknown,
}

impl Default for UpdateSource {
    fn default() -> Self {
        Self::EpicGamesStore
    }
}

impl TryFrom<OwnedValue> for UpdateSource {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid UpdateSource".into()))
    }
}

/// GPU vendor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum GpuVendor {
    Amd,
    Intel,
    Nvidia,
    Unknown,
}

impl Default for GpuVendor {
    fn default() -> Self {
        Self::Unknown
    }
}

impl TryFrom<OwnedValue> for GpuVendor {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid GpuVendor".into()))
    }
}

/// CPU vendor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum CpuVendor {
    AuthenticAMD,
    GenuineIntel,
    Unknown,
}

impl Default for CpuVendor {
    fn default() -> Self {
        Self::Unknown
    }
}

impl TryFrom<OwnedValue> for CpuVendor {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid CpuVendor".into()))
    }
}

/// Linux distribution
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumString, EnumIter, Type)]
#[strum(serialize_all = "PascalCase")]
#[zvariant(signature = "s")]
pub enum LinuxDistro {
    Ubuntu,
    Debian,
    LinuxMint,
    Fedora,
    Arch,
    Unknown,
}

impl Default for LinuxDistro {
    fn default() -> Self {
        Self::Unknown
    }
}

impl TryFrom<OwnedValue> for LinuxDistro {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let s: String = v.try_into()?;
        s.parse().map_err(|_| zvariant::Error::Message("Invalid LinuxDistro".into()))
    }
}

/// Resolution preset
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "(uu)")]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

impl Resolution {
    pub const PRESET_720P: Resolution = Resolution { width: 1280, height: 720 };
    pub const PRESET_900P: Resolution = Resolution { width: 1600, height: 900 };
    pub const PRESET_1080P: Resolution = Resolution { width: 1920, height: 1080 };
    pub const PRESET_1440P: Resolution = Resolution { width: 2560, height: 1440 };
    pub const PRESET_ULTRAWIDE: Resolution = Resolution { width: 3440, height: 1440 };
    pub const PRESET_4K: Resolution = Resolution { width: 3840, height: 2160 };

    pub fn presets() -> &'static [(&'static str, Resolution)] {
        &[
            ("720p", Self::PRESET_720P),
            ("900p", Self::PRESET_900P),
            ("1080p", Self::PRESET_1080P),
            ("1440p", Self::PRESET_1440P),
            ("Ultrawide", Self::PRESET_ULTRAWIDE),
            ("4K", Self::PRESET_4K),
        ]
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn is_standard(&self) -> bool {
        Self::presets().iter().any(|(_, r)| r == self)
    }
}

impl Default for Resolution {
    fn default() -> Self {
        Self::PRESET_1080P
    }
}

impl std::fmt::Display for Resolution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

impl TryFrom<OwnedValue> for Resolution {
    type Error = zvariant::Error;
    fn try_from(v: OwnedValue) -> Result<Self, zvariant::Error> {
        let dict: zvariant::Dict = v.try_into()?;
        let width: u32 = dict.get(&"width")?.ok_or(zvariant::Error::Message("Missing width".into()))?;
        let height: u32 = dict.get(&"height")?.ok_or(zvariant::Error::Message("Missing height".into()))?;
        Ok(Resolution { width, height })
    }
}

/// FPS metrics
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(dddddd)")]
pub struct FpsMetrics {
    pub fps_rendered: f64,
    pub fps_presented: f64,
    pub frame_time_p50_ms: f64,
    pub frame_time_p99_ms: f64,
    pub frame_time_worst_ms: f64,
    pub jank_percentage: f64,
}

/// System resource metrics
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(dddddduudd)")]
pub struct SystemMetrics {
    pub cpu_usage_percent: f64,
    pub cpu_temp_celsius: Option<f64>,
    pub gpu_usage_percent: f64,
    pub gpu_temp_celsius: Option<f64>,
    pub gpu_vram_used_mb: u64,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub swap_used_mb: u64,
    pub net_rx_mbps: f64,
    pub net_tx_mbps: f64,
}

/// Health status
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(bbbbbb)")]
pub struct HealthStatus {
    pub session_running: bool,
    pub container_running: bool,
    pub composer_hal_alive: bool,
    pub composer_connection_fresh: bool,
    pub android_boot_completed: bool,
    pub ip_assigned: bool,
}

/// GPU information
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(susssb)")]
pub struct GpuInfo {
    pub vendor: GpuVendor,
    pub model: String,
    pub driver: String,
    pub vulkan_version: String,
    pub mesa_version: String,
    pub venus_available: bool,
}

/// CPU information
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(susuiuu)")]
pub struct CpuInfo {
    pub vendor: CpuVendor,
    pub model: String,
    pub cores: u32,
    pub threads: u32,
    pub kvm_supported: bool,
    pub max_freq_mhz: u32,
}

/// Setup report
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(susssssssssssbb)")]
pub struct SetupReport {
    pub distro: LinuxDistro,
    pub cpu_arch: String,
    pub cpu_vendor: CpuVendor,
    pub kvm_supported: bool,
    pub binder_supported: bool,
    pub ashmem_supported: bool,
    pub gpu: GpuInfo,
    pub total_ram_gb: u64,
    pub wayland_session: bool,
    pub compatibility: CompatibilityReport,
}

/// Compatibility report
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[zvariant(signature = "(bbbbbbbb)")]
pub struct CompatibilityReport {
    pub waydroid: bool,
    pub arm_translation: bool,
    pub gpu_acceleration: bool,
    pub vulkan_support: bool,
    pub play_store_certification: bool,
    pub chrome_webview: bool,
    pub fortnite_compatible: bool,
    pub high_refresh_rate: bool,
}

/// Key mapping binding
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(sdddd)")]
pub struct KeyBinding {
    pub binding_type: String,  // "joystick", "tap", "aim"
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub sensitivity: f64,
}

/// Game profile
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(sssa{sv})")]
pub struct GameProfile {
    pub name: String,
    pub package: String,
    pub version: String,
    pub bindings: std::collections::HashMap<String, serde_json::Value>,
}

/// Display configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(uuuuibbsd)")]
pub struct DisplayConfig {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub fps_limit: u32,  // 0 = uncapped
    pub vsync: bool,
    pub frame_pacing: bool,
    pub mode: DisplayMode,
    pub scaling: f64,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            refresh_rate: 144,
            fps_limit: 0,
            vsync: false,
            frame_pacing: true,
            mode: DisplayMode::Fullscreen,
            scaling: 1.0,
        }
    }
}

/// Performance configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(suuuussssas)")]
pub struct PerformanceConfig {
    pub profile: PerformanceProfile,
    pub cpu_cores: u32,  // 0 = auto
    pub ram_mb: u64,     // 0 = auto
    pub cpu_governor: String,
    pub cpu_epp: String,
    pub gpu_backend: GraphicsBackend,
    pub translation_backend: ArmTranslationBackend,
    pub cpu_affinity: Vec<u32>,
    pub background_apps_limit: String,
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            profile: PerformanceProfile::Balanced,
            cpu_cores: 0,
            ram_mb: 0,
            cpu_governor: "auto".to_string(),
            cpu_epp: "auto".to_string(),
            gpu_backend: GraphicsBackend::Auto,
            translation_backend: ArmTranslationBackend::Auto,
            cpu_affinity: Vec::new(),
            background_apps_limit: "balanced".to_string(),
        }
    }
}

/// Input configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(sbdbs)")]
pub struct InputConfig {
    pub key_mapping_profile: String,
    pub mouse_sensitivity: f64,
    pub mouse_acceleration: bool,
    pub controller_passthrough: bool,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            key_mapping_profile: "default".to_string(),
            mouse_sensitivity: 1.0,
            mouse_acceleration: false,
            controller_passthrough: true,
        }
    }
}

/// Fortnite configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(buusus)")]
pub struct FortniteConfig {
    pub auto_check_updates: bool,
    pub check_interval_hours: u32,
    pub update_source: UpdateSource,
    pub preserve_game_data: bool,
}

impl Default for FortniteConfig {
    fn default() -> Self {
        Self {
            auto_check_updates: true,
            check_interval_hours: 24,
            update_source: UpdateSource::EpicGamesStore,
            preserve_game_data: true,
        }
    }
}

/// Google Play configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(bb)")]
pub struct GooglePlayConfig {
    pub auto_certify: bool,
    pub microg_fallback: bool,
}

impl Default for GooglePlayConfig {
    fn default() -> Self {
        Self {
            auto_certify: true,
            microg_fallback: false,
        }
    }
}

/// Monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(uuss)")]
pub struct MonitoringConfig {
    pub update_interval_ms: u32,
    pub history_size: u32,
    pub export_format: String,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            update_interval_ms: 500,
            history_size: 1000,
            export_format: "csv".to_string(),
        }
    }
}

/// Advanced configuration
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[zvariant(signature = "(ssbb)")]
pub struct AdvancedConfig {
    pub log_level: String,
    pub log_file: String,
    pub crash_reports: bool,
    pub telemetry: bool,
}

impl Default for AdvancedConfig {
    fn default() -> Self {
        Self {
            log_level: "info".to_string(),
            log_file: "".to_string(),  // Will be set to default at runtime
            crash_reports: true,
            telemetry: false,
        }
    }
}