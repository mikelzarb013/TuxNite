//! Manager implementation - core daemon logic

use std::sync::Arc;
use tokio::sync::{RwLock, Mutex, broadcast};
use tokio::time::{interval, Duration};
use tracing::{info, error, warn, debug, instrument};
use zbus::{interface, Connection, SignalContext};
use zvariant::OwnedValue;
use crate::types::*;
use crate::error::*;
use crate::util::*;
use crate::config::TuxNiteConfig;

mod state;
mod signals;

use state::DaemonStateManager;
use signals::SignalEmitter;

pub struct ManagerImpl {
    config: RwLock<TuxNiteConfig>,
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    connection: Option<Arc<Connection>>,
    // Component managers
    virtualization: Arc<VirtualizationManager>,
    arm_translation: Arc<ArmTranslationManager>,
    graphics: Arc<GraphicsManager>,
    display: Arc<DisplayManager>,
    performance: Arc<PerformanceManager>,
    input: Arc<InputManager>,
    google_play: Arc<GooglePlayManager>,
    fortnite: Arc<FortniteManager>,
    chrome: Arc<ChromeManager>,
    setup: Arc<SetupManager>,
    monitoring: Arc<MonitoringManager>,
}

impl ManagerImpl {
    pub async fn new(config: TuxNiteConfig) -> Result<Self> {
        let config = RwLock::new(config);
        let state = Arc::new(DaemonStateManager::new());
        let signals = Arc::new(SignalEmitter::new());

        // Initialize component managers (will be fully implemented in their modules)
        let virtualization = Arc::new(VirtualizationManager::new(state.clone(), signals.clone()).await?);
        let arm_translation = Arc::new(ArmTranslationManager::new(state.clone(), signals.clone()).await?);
        let graphics = Arc::new(GraphicsManager::new(state.clone(), signals.clone()).await?);
        let display = Arc::new(DisplayManager::new(state.clone(), signals.clone()).await?);
        let performance = Arc::new(PerformanceManager::new(state.clone(), signals.clone()).await?);
        let input = Arc::new(InputManager::new(state.clone(), signals.clone()).await?);
        let google_play = Arc::new(GooglePlayManager::new(state.clone(), signals.clone()).await?);
        let fortnite = Arc::new(FortniteManager::new(state.clone(), signals.clone()).await?);
        let chrome = Arc::new(ChromeManager::new(state.clone(), signals.clone()).await?);
        let setup = Arc::new(SetupManager::new(state.clone(), signals.clone()).await?);
        let monitoring = Arc::new(MonitoringManager::new(state.clone(), signals.clone()).await?);

        Ok(Self {
            config,
            state,
            signals,
            connection: None,
            virtualization,
            arm_translation,
            graphics,
            display,
            performance,
            input,
            google_play,
            fortnite,
            chrome,
            setup,
            monitoring,
        })
    }

    pub fn set_connection(&mut self, connection: Arc<Connection>) {
        self.connection = Some(connection);
        self.signals.set_connection(connection);
    }

    pub async fn start_health_monitor(&self) -> Result<()> {
        self.state.start_health_monitor().await
    }

    pub async fn start_metrics_collection(&self) -> Result<()> {
        self.monitoring.start_collection().await
    }

    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down TuxNite daemon...");
        self.state.set_state(DaemonState::Stopping).await;
        self.virtualization.stop_android().await?;
        self.state.set_state(DaemonState::Stopped).await;
        Ok(())
    }

    // Property getters
    async fn get_state(&self) -> DaemonState {
        self.state.get_state().await
    }

    async fn get_health_json(&self) -> String {
        self.state.get_health_json().await
    }

    async fn get_graphics_backend(&self) -> GraphicsBackend {
        self.graphics.get_active_backend().await
    }

    async fn get_arm_translation(&self) -> ArmTranslationBackend {
        self.arm_translation.get_active_backend().await
    }

    async fn get_performance_profile(&self) -> PerformanceProfile {
        self.performance.get_profile().await
    }

    async fn get_current_resolution(&self) -> Resolution {
        self.display.get_resolution().await
    }

    async fn get_current_fps_limit(&self) -> u32 {
        self.display.get_fps_limit().await
    }

    async fn get_gpu_usage(&self) -> f64 {
        self.monitoring.get_gpu_usage().await
    }

    async fn get_cpu_usage(&self) -> f64 {
        self.monitoring.get_cpu_usage().await
    }

    async fn get_ram_usage(&self) -> u64 {
        self.monitoring.get_ram_usage().await
    }

    async fn get_fps(&self) -> f64 {
        self.monitoring.get_fps().await
    }

    async fn get_frame_time_ms(&self) -> f64 {
        self.monitoring.get_frame_time_ms().await
    }
}

// D-Bus interface implementation
#[interface(name = "id.tuxnite.Manager1")]
impl ManagerImpl {
    // Properties
    #[dbus_property]
    async fn state(&self) -> DaemonState {
        self.get_state().await
    }

    #[dbus_property]
    async fn health_json(&self) -> String {
        self.get_health_json().await
    }

    #[dbus_property]
    async fn graphics_backend(&self) -> GraphicsBackend {
        self.get_graphics_backend().await
    }

    #[dbus_property]
    async fn arm_translation(&self) -> ArmTranslationBackend {
        self.get_arm_translation().await
    }

    #[dbus_property]
    async fn performance_profile(&self) -> PerformanceProfile {
        self.get_performance_profile().await
    }

    #[dbus_property]
    async fn current_resolution(&self) -> Resolution {
        self.get_current_resolution().await
    }

    #[dbus_property]
    async fn current_fps_limit(&self) -> u32 {
        self.get_current_fps_limit().await
    }

    #[dbus_property]
    async fn gpu_usage(&self) -> f64 {
        self.get_gpu_usage().await
    }

    #[dbus_property]
    async fn cpu_usage(&self) -> f64 {
        self.get_cpu_usage().await
    }

    #[dbus_property]
    async fn ram_usage(&self) -> u64 {
        self.get_ram_usage().await
    }

    #[dbus_property]
    async fn fps(&self) -> f64 {
        self.get_fps().await
    }

    #[dbus_property]
    async fn frame_time_ms(&self) -> f64 {
        self.get_frame_time_ms().await
    }

    // Methods
    #[instrument(skip(self))]
    async fn start_android(&self) -> zbus::Result<()> {
        info!("Starting Android container");
        self.state.set_state(DaemonState::Starting).await;
        self.signals.emit_state_changed(DaemonState::Starting).await?;

        match self.virtualization.start_android().await {
            Ok(()) => {
                self.state.set_state(DaemonState::Running).await;
                self.signals.emit_state_changed(DaemonState::Running).await?;
                info!("Android container started successfully");
                Ok(())
            }
            Err(e) => {
                self.state.set_state(DaemonState::Error).await;
                self.signals.emit_state_changed(DaemonState::Error).await?;
                self.signals.emit_error("StartFailed", &e.to_string()).await?;
                error!("Failed to start Android: {}", e);
                Err(zbus::Error::Failure(e.to_string()))
            }
        }
    }

    #[instrument(skip(self))]
    async fn stop_android(&self) -> zbus::Result<()> {
        info!("Stopping Android container");
        self.state.set_state(DaemonState::Stopping).await;
        self.signals.emit_state_changed(DaemonState::Stopping).await?;

        match self.virtualization.stop_android().await {
            Ok(()) => {
                self.state.set_state(DaemonState::Stopped).await;
                self.signals.emit_state_changed(DaemonState::Stopped).await?;
                info!("Android container stopped successfully");
                Ok(())
            }
            Err(e) => {
                self.state.set_state(DaemonState::Error).await;
                self.signals.emit_error("StopFailed", &e.to_string()).await?;
                error!("Failed to stop Android: {}", e);
                Err(zbus::Error::Failure(e.to_string()))
            }
        }
    }

    #[instrument(skip(self))]
    async fn restart_android(&self) -> zbus::Result<()> {
        info!("Restarting Android container");
        self.stop_android().await?;
        tokio::time::sleep(Duration::from_secs(2)).await;
        self.start_android().await
    }

    async fn launch_fortnite(&self) -> zbus::Result<()> {
        info!("Launching Fortnite");
        self.fortnite.launch().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn launch_chrome(&self) -> zbus::Result<()> {
        info!("Launching Chrome");
        self.chrome.launch().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn open_play_store(&self) -> zbus::Result<()> {
        info!("Opening Play Store");
        self.google_play.open_store().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    #[instrument(skip(self))]
    async fn set_resolution(&self, width: u32, height: u32) -> zbus::Result<()> {
        info!("Setting resolution to {}x{}", width, height);
        self.display.set_resolution(width, height).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    #[instrument(skip(self))]
    async fn set_fps_limit(&self, limit: u32) -> zbus::Result<()> {
        info!("Setting FPS limit to {}", limit);
        self.display.set_fps_limit(limit).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    #[instrument(skip(self))]
    async fn set_performance_profile(&self, profile: PerformanceProfile) -> zbus::Result<()> {
        info!("Setting performance profile to {:?}", profile);
        self.performance.set_profile(profile).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    #[instrument(skip(self))]
    async fn set_graphics_backend(&self, backend: GraphicsBackend) -> zbus::Result<()> {
        info!("Setting graphics backend to {:?}", backend);
        self.graphics.set_backend(backend).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    #[instrument(skip(self))]
    async fn run_first_time_setup(&self) -> zbus::Result<SetupReport> {
        info!("Running first-time setup");
        self.setup.run_first_time_setup().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn check_fortnite_updates(&self) -> zbus::Result<String> {
        info!("Checking Fortnite updates");
        self.fortnite.check_updates().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn get_diagnostics(&self) -> zbus::Result<String> {
        info!("Getting diagnostics");
        self.state.get_diagnostics().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn get_config(&self) -> zbus::Result<String> {
        let config = self.config.read().await;
        serde_json::to_string_pretty(&*config)
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn set_config(&self, config_json: &str) -> zbus::Result<()> {
        let config: TuxNiteConfig = serde_json::from_str(config_json)
            .map_err(|e| zbus::Error::Failure(e.to_string()))?;
        
        // Save to file
        crate::config::save_config(&config, None)
            .map_err(|e| zbus::Error::Failure(e.to_string()))?;

        // Update in-memory config
        *self.config.write().await = config;

        Ok(())
    }

    async fn apply_display_config(&self, config: DisplayConfig) -> zbus::Result<()> {
        self.display.apply_config(config).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn apply_performance_config(&self, config: PerformanceConfig) -> zbus::Result<()> {
        self.performance.apply_config(config).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn apply_input_config(&self, config: InputConfig) -> zbus::Result<()> {
        self.input.apply_config(config).await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn get_available_gpu_backends(&self) -> zbus::Result<Vec<GraphicsBackend>> {
        self.graphics.get_available_backends().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn get_available_arm_backends(&self) -> zbus::Result<Vec<ArmTranslationBackend>> {
        self.arm_translation.get_available_backends().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }

    async fn get_system_info(&self) -> zbus::Result<String> {
        self.state.get_system_info().await
            .map_err(|e| zbus::Error::Failure(e.to_string()))
    }
}