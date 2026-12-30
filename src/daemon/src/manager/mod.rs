//! Manager implementation - core daemon logic

use std::sync::Arc;
use tokio::sync::{RwLock, Mutex, broadcast};
use tokio::time::{interval, Duration};
use tracing::{info, error, warn, debug, instrument};
use zbus::{interface, Connection, fdo};
use zvariant::OwnedValue;
use tuxnite_shared::{types::*, error::*, util::*, config::TuxNiteConfig};

pub mod state;
pub mod signals;

use state::DaemonStateManager;
use signals::SignalEmitter;
use crate::virtualization::VirtualizationManager;
use crate::arm_translation::ArmTranslationManager;
use crate::graphics::GraphicsManager;
use crate::display::DisplayManager;
use crate::performance::PerformanceManager;
use crate::input::InputManager;
use crate::google_play::GooglePlayManager;
use crate::fortnite::FortniteManager;
use crate::chrome::ChromeManager;
use crate::setup::SetupManager;
use crate::monitoring::MonitoringManager;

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
    pub async fn new(config: TuxNiteConfig) -> tuxnite_shared::error::Result<Self> {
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

    pub async fn set_connection(&mut self, connection: Arc<Connection>) {
        self.connection = Some(connection.clone());
        self.signals.set_connection(connection).await;
    }

    pub async fn start_health_monitor(&self) -> tuxnite_shared::error::Result<()> {
        self.state.start_health_monitor().await
    }

    pub async fn start_metrics_collection(&self) -> tuxnite_shared::error::Result<()> {
        self.monitoring.start_collection().await
    }

    pub async fn shutdown(&self) -> tuxnite_shared::error::Result<()> {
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
    #[zbus(property)]
    async fn state(&self) -> String {
        self.get_state().await.to_string()
    }

    #[zbus(property)]
    async fn health_json(&self) -> String {
        self.get_health_json().await
    }

    #[zbus(property)]
    async fn graphics_backend(&self) -> String {
        self.get_graphics_backend().await.to_string()
    }

    #[zbus(property)]
    async fn arm_translation(&self) -> String {
        self.get_arm_translation().await.to_string()
    }

    #[zbus(property)]
    async fn performance_profile(&self) -> String {
        self.get_performance_profile().await.to_string()
    }

    #[zbus(property)]
    async fn current_resolution(&self) -> String {
        self.get_current_resolution().await.to_string()
    }

    #[zbus(property)]
    async fn current_fps_limit(&self) -> u32 {
        self.get_current_fps_limit().await
    }

    #[zbus(property)]
    async fn gpu_usage(&self) -> f64 {
        self.get_gpu_usage().await
    }

    #[zbus(property)]
    async fn cpu_usage(&self) -> f64 {
        self.get_cpu_usage().await
    }

    #[zbus(property)]
    async fn ram_usage(&self) -> u64 {
        self.get_ram_usage().await
    }

    #[zbus(property)]
    async fn fps(&self) -> f64 {
        self.get_fps().await
    }

    #[zbus(property)]
    async fn frame_time_ms(&self) -> f64 {
        self.get_frame_time_ms().await
    }

    // Methods
    #[instrument(skip(self))]
    async fn start_android(&self) -> zbus::fdo::Result<()> {
        info!("Starting Android container");
        self.state.set_state(DaemonState::Starting).await;
        let _ = self.signals.emit_state_changed(DaemonState::Starting).await;

        match self.virtualization.start_android().await {
            Ok(()) => {
                self.state.set_state(DaemonState::Running).await;
                let _ = self.signals.emit_state_changed(DaemonState::Running).await;
                info!("Android container started successfully");
                Ok(())
            }
            Err(e) => {
                self.state.set_state(DaemonState::Error).await;
                let _ = self.signals.emit_state_changed(DaemonState::Error).await;
                let _ = self.signals.emit_error("StartFailed", &e.to_string()).await;
                error!("Failed to start Android: {}", e);
                Err(zbus::fdo::Error::Failed(e.to_string()))
            }
        }
    }

    #[instrument(skip(self))]
    async fn stop_android(&self) -> zbus::fdo::Result<()> {
        info!("Stopping Android container");
        self.state.set_state(DaemonState::Stopping).await;
        let _ = self.signals.emit_state_changed(DaemonState::Stopping).await;

        match self.virtualization.stop_android().await {
            Ok(()) => {
                self.state.set_state(DaemonState::Stopped).await;
                let _ = self.signals.emit_state_changed(DaemonState::Stopped).await;
                info!("Android container stopped successfully");
                Ok(())
            }
            Err(e) => {
                self.state.set_state(DaemonState::Error).await;
                let _ = self.signals.emit_error("StopFailed", &e.to_string()).await;
                error!("Failed to stop Android: {}", e);
                Err(zbus::fdo::Error::Failed(e.to_string()))
            }
        }
    }

    #[instrument(skip(self))]
    async fn restart_android(&self) -> zbus::fdo::Result<()> {
        info!("Restarting Android container");
        self.stop_android().await?;
        tokio::time::sleep(Duration::from_secs(2)).await;
        self.start_android().await
    }

    async fn launch_fortnite(&self) -> zbus::fdo::Result<()> {
        info!("Launching Fortnite");
        match self.fortnite.launch().await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn launch_chrome(&self) -> zbus::fdo::Result<()> {
        info!("Launching Chrome");
        match self.chrome.launch().await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn open_play_store(&self) -> zbus::fdo::Result<()> {
        info!("Opening Play Store");
        match self.google_play.open_store().await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    #[instrument(skip(self))]
    async fn set_resolution(&self, width: u32, height: u32) -> zbus::fdo::Result<()> {
        info!("Setting resolution to {}x{}", width, height);
        match self.display.set_resolution(width, height).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    #[instrument(skip(self))]
    async fn set_fps_limit(&self, limit: u32) -> zbus::fdo::Result<()> {
        info!("Setting FPS limit to {}", limit);
        match self.display.set_fps_limit(limit).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    #[instrument(skip(self))]
    async fn set_performance_profile(&self, profile: PerformanceProfile) -> zbus::fdo::Result<()> {
        info!("Setting performance profile to {:?}", profile);
        match self.performance.set_profile(profile).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    #[instrument(skip(self))]
    async fn set_graphics_backend(&self, backend: GraphicsBackend) -> zbus::fdo::Result<()> {
        info!("Setting graphics backend to {:?}", backend);
        match self.graphics.set_backend(backend).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    #[instrument(skip(self))]
    async fn run_first_time_setup(&self) -> zbus::fdo::Result<SetupReport> {
        info!("Running first-time setup");
        match self.setup.run_first_time_setup().await {
            Ok(report) => Ok(report),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn check_fortnite_updates(&self) -> zbus::fdo::Result<String> {
        info!("Checking Fortnite updates");
        match self.fortnite.check_updates().await {
            Ok(result) => Ok(result),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn get_diagnostics(&self) -> zbus::fdo::Result<String> {
        info!("Getting diagnostics");
        Ok(self.state.get_diagnostics().await)
    }

    async fn get_config(&self) -> zbus::fdo::Result<String> {
        let config = self.config.read().await;
        match serde_json::to_string_pretty(&*config) {
            Ok(s) => Ok(s),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn set_config(&self, config_json: &str) -> zbus::fdo::Result<()> {
        let config: TuxNiteConfig = match serde_json::from_str(config_json) {
            Ok(c) => c,
            Err(e) => return Err(zbus::fdo::Error::Failed(e.to_string()))
        };
        
        // Save to file
        match tuxnite_shared::config::save_config(&config, None) {
            Ok(()) => {},
            Err(e) => return Err(zbus::fdo::Error::Failed(e.to_string()))
        };

        // Update in-memory config
        *self.config.write().await = config;

        Ok(())
    }

    async fn apply_display_config(&self, config: DisplayConfig) -> zbus::fdo::Result<()> {
        match self.display.apply_config(config).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn apply_performance_config(&self, config: PerformanceConfig) -> zbus::fdo::Result<()> {
        match self.performance.apply_config(config).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn apply_input_config(&self, config: InputConfig) -> zbus::fdo::Result<()> {
        match self.input.apply_config(config).await {
            Ok(()) => Ok(()),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn get_available_gpu_backends(&self) -> zbus::fdo::Result<Vec<GraphicsBackend>> {
        match self.graphics.get_available_backends().await {
            Ok(backends) => Ok(backends),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn get_available_arm_backends(&self) -> zbus::fdo::Result<Vec<ArmTranslationBackend>> {
        match self.arm_translation.get_available_backends().await {
            Ok(backends) => Ok(backends),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }

    async fn get_system_info(&self) -> zbus::fdo::Result<String> {
        match self.state.get_system_info().await {
            Ok(info) => Ok(info),
            Err(e) => Err(zbus::fdo::Error::Failed(e.to_string()))
        }
    }
}