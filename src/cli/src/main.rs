//! TuxNite CLI - Command line interface for TuxNite daemon

use clap::{Parser, Subcommand};
use tracing::info;
use zbus::{Connection, proxy};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;

#[proxy(
    interface = "id.tuxnite.Manager1",
    default_service = "id.tuxnite.Manager1",
    default_path = "/id/tuxnite/Manager1"
)]
trait Manager {
    // Control methods
    async fn start_android(&self) -> zbus::Result<()>;
    async fn stop_android(&self) -> zbus::Result<()>;
    async fn restart_android(&self) -> zbus::Result<()>;
    
    // Properties
    #[zbus(property)]
    fn state(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn health_json(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn graphics_backend(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn arm_translation(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn performance_profile(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn current_resolution(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn current_fps_limit(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn gpu_usage(&self) -> zbus::Result<f64>;
    #[zbus(property)]
    fn cpu_usage(&self) -> zbus::Result<f64>;
    #[zbus(property)]
    fn ram_usage(&self) -> zbus::Result<u64>;
    #[zbus(property)]
    fn fps(&self) -> zbus::Result<f64>;
    #[zbus(property)]
    fn frame_time_ms(&self) -> zbus::Result<f64>;
    
    // Additional methods
    async fn launch_fortnite(&self) -> zbus::Result<()>;
    async fn launch_chrome(&self) -> zbus::Result<()>;
    async fn open_play_store(&self) -> zbus::Result<()>;
    async fn set_resolution(&self, width: u32, height: u32) -> zbus::Result<()>;
    async fn set_fps_limit(&self, limit: u32) -> zbus::Result<()>;
    async fn set_performance_profile(&self, profile: PerformanceProfile) -> zbus::Result<()>;
    async fn set_graphics_backend(&self, backend: GraphicsBackend) -> zbus::Result<()>;
    async fn run_first_time_setup(&self) -> zbus::Result<String>;
    async fn check_fortnite_updates(&self) -> zbus::Result<String>;
    async fn get_diagnostics(&self) -> zbus::Result<String>;
    async fn get_config(&self) -> zbus::Result<String>;
    async fn get_system_info(&self) -> zbus::Result<String>;
    async fn get_available_gpu_backends(&self) -> zbus::Result<Vec<String>>;
    async fn get_available_arm_backends(&self) -> zbus::Result<Vec<String>>;
}

#[derive(Parser)]
#[command(name = "tuxnite-cli", version, about = "TuxNite Android Gaming Emulator CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start Android container
    Start,
    /// Stop Android container
    Stop,
    /// Restart Android container
    Restart,
    /// Get current status
    Status,
    /// Launch Fortnite
    Fortnite,
    /// Launch Chrome
    Chrome,
    /// Open Play Store
    PlayStore,
    /// Set resolution
    Resolution {
        width: u32,
        height: u32,
    },
    /// Set FPS limit (0 = uncapped)
    FpsLimit {
        limit: u32,
    },
    /// Set performance profile
    Profile {
        #[arg(value_enum)]
        profile: PerformanceProfile,
    },
    /// Set graphics backend
    GraphicsBackend {
        #[arg(value_enum)]
        backend: GraphicsBackend,
    },
    /// Run first-time setup
    Setup,
    /// Check Fortnite updates
    CheckUpdates,
    /// Get diagnostics
    Diagnostics,
    /// Get configuration
    Config,
    /// Get system info
    SystemInfo,
    /// Get available GPU backends
    GpuBackends,
    /// Get available ARM backends
    ArmBackends,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    // Connect to session bus
    let connection = Connection::session().await?;
    let proxy = ManagerProxy::builder(&connection)
        .destination("id.tuxnite.Manager1")?
        .path("/id/tuxnite/Manager1")?
        .build()
        .await?;

    match cli.command {
        Commands::Start => {
            info!("Starting Android...");
            proxy.start_android().await?;
            println!("Android started");
        }
        Commands::Stop => {
            info!("Stopping Android...");
            proxy.stop_android().await?;
            println!("Android stopped");
        }
        Commands::Restart => {
            info!("Restarting Android...");
            proxy.restart_android().await?;
            println!("Android restarted");
        }
        Commands::Status => {
            let state = proxy.state().await?;
            let health = proxy.health_json().await?;
            println!("State: {:?}", state);
            println!("Health: {}", health);
        }
        Commands::Fortnite => {
            info!("Launching Fortnite...");
            proxy.launch_fortnite().await?;
            println!("Fortnite launched");
        }
        Commands::Chrome => {
            info!("Launching Chrome...");
            proxy.launch_chrome().await?;
            println!("Chrome launched");
        }
        Commands::PlayStore => {
            info!("Opening Play Store...");
            proxy.open_play_store().await?;
            println!("Play Store opened");
        }
        Commands::Resolution { width, height } => {
            info!("Setting resolution to {}x{}", width, height);
            proxy.set_resolution(width, height).await?;
            println!("Resolution set to {}x{}", width, height);
        }
        Commands::FpsLimit { limit } => {
            info!("Setting FPS limit to {}", limit);
            proxy.set_fps_limit(limit).await?;
            println!("FPS limit set to {}", if limit == 0 { "uncapped".to_string() } else { limit.to_string() });
        }
        Commands::Profile { profile } => {
            info!("Setting performance profile to {:?}", profile);
            proxy.set_performance_profile(profile).await?;
            println!("Performance profile set to {:?}", profile);
        }
        Commands::GraphicsBackend { backend } => {
            info!("Setting graphics backend to {:?}", backend);
            proxy.set_graphics_backend(backend).await?;
            println!("Graphics backend set to {:?}", backend);
        }
        Commands::Setup => {
            info!("Running first-time setup...");
            let report = proxy.run_first_time_setup().await?;
            println!("Setup completed!");
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Commands::CheckUpdates => {
            info!("Checking Fortnite updates...");
            let result = proxy.check_fortnite_updates().await?;
            println!("{}", result);
        }
        Commands::Diagnostics => {
            info!("Getting diagnostics...");
            let diag = proxy.get_diagnostics().await?;
            println!("{}", diag);
        }
        Commands::Config => {
            let config = proxy.get_config().await?;
            println!("{}", config);
        }
        Commands::SystemInfo => {
            let info = proxy.get_system_info().await?;
            println!("{}", info);
        }
        Commands::GpuBackends => {
            let backends = proxy.get_available_gpu_backends().await?;
            println!("Available GPU backends: {:?}", backends);
        }
        Commands::ArmBackends => {
            let backends = proxy.get_available_arm_backends().await?;
            println!("Available ARM backends: {:?}", backends);
        }
    }

    Ok(())
}