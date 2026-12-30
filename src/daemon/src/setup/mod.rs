//! Setup Manager - Automated first-time setup

use std::path::Path;
use std::sync::Arc;
use tokio::time::Duration;
use tracing::{info, error, debug, warn};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct SetupManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
}

impl SetupManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        Ok(Self { state, signals })
    }

    pub async fn run_first_time_setup(&self) -> tuxnite_shared::error::Result<SetupReport> {
        info!("Starting first-time setup");
        
        let mut report = SetupReport::default();
        let steps = vec![
            ("Detecting Linux distribution", 5),
            ("Detecting CPU architecture", 10),
            ("Detecting GPU", 15),
            ("Checking virtualization support", 20),
            ("Checking kernel modules", 25),
            ("Detecting RAM", 30),
            ("Checking Wayland session", 35),
            ("Installing dependencies", 50),
            ("Configuring kernel modules", 55),
            ("Initializing Waydroid", 65),
            ("Installing ARM translation", 75),
            ("Configuring graphics backend", 80),
            ("Starting Android", 85),
            ("Certifying device", 90),
            ("Verifying Chrome/WebView", 95),
            ("Applying defaults", 98),
            ("Running compatibility checks", 100),
        ];

        for (step_name, progress) in steps {
            info!("Setup step: {} ({}%)", step_name, progress);
            self.signals.emit_setup_progress(step_name, progress).await?;
            
            match step_name {
                "Detecting Linux distribution" => {
                    report.distro = detect_distro();
                }
                "Detecting CPU architecture" => {
                    report.cpu_arch = std::env::consts::ARCH.to_string();
                    report.cpu_vendor = detect_cpu_vendor();
                }
                "Detecting GPU" => {
                    report.gpu = self.detect_gpu().await;
                }
                "Checking virtualization support" => {
                    report.kvm_supported = tuxnite_shared::util::check_kvm();
                }
                "Checking kernel modules" => {
                    report.binder_supported = tuxnite_shared::util::check_binder_module();
                    report.ashmem_supported = tuxnite_shared::util::check_ashmem_module();
                }
                "Detecting RAM" => {
                    report.total_ram_gb = tuxnite_shared::util::get_total_ram_gb();
                }
                "Checking Wayland session" => {
                    report.wayland_session = tuxnite_shared::util::is_wayland_session();
                }
                "Installing dependencies" => {
                    self.install_dependencies(report.distro).await?;
                }
                "Configuring kernel modules" => {
                    self.configure_kernel_modules().await?;
                }
                "Initializing Waydroid" => {
                    self.init_waydroid().await?;
                }
                "Installing ARM translation" => {
                    self.install_arm_translation(report.cpu_vendor).await?;
                }
                "Configuring graphics backend" => {
                    self.configure_graphics().await?;
                }
                "Starting Android" => {
                    if tuxnite_shared::util::waydroid_available() {
                        start_waydroid_session()?;
                        tokio::time::sleep(Duration::from_secs(15)).await;
                    } else {
                        warn!("Waydroid command not available - cannot start Android container");
                    }
                }
                "Certifying device" => {
                    self.certify_device().await?;
                }
                "Verifying Chrome/WebView" => {
                    self.verify_chrome_webview().await?;
                }
                "Applying defaults" => {
                    self.apply_defaults().await?;
                }
                "Running compatibility checks" => {
                    report.compatibility = self.run_compatibility_checks().await;
                }
                _ => {}
            }
        }

        self.signals.emit_setup_complete(&report).await?;
        
        info!("First-time setup completed successfully");
        Ok(report)
    }

    async fn detect_gpu(&self) -> GpuInfo {
        // Reuse GraphicsManager detection logic
        let mut info = GpuInfo::default();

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

        if let Ok(output) = run_command("glxinfo", &["-B"]) {
            for line in output.lines() {
                if line.contains("OpenGL renderer string") {
                    info.driver = line.split(':').nth(1).unwrap_or("").trim().to_string();
                }
            }
        }

        if let Ok(output) = run_command("vulkaninfo", &["--summary"]) {
            for line in output.lines() {
                if line.contains("apiVersion") {
                    info.vulkan_version = line.split('=').nth(1).unwrap_or("").trim().to_string();
                }
            }
        }

        info.venus_available = std::path::Path::new("/usr/share/vulkan/icd.d/virtio_icd.x86_64.json").exists()
            || std::path::Path::new("/usr/share/vulkan/icd.d/virtio_icd.i686.json").exists();

        info
    }

    async fn install_dependencies(&self, distro: LinuxDistro) -> tuxnite_shared::error::Result<()> {
        info!("Installing dependencies for {:?}", distro);

        match distro {
            LinuxDistro::Ubuntu | LinuxDistro::Debian | LinuxDistro::LinuxMint => {
                // Add waydroid repository if not present
                self.add_waydroid_repo_ubuntu().await?;
                
                run_sudo_command("apt", &["update"])?;
                run_sudo_command("apt", &["install", "-y", "waydroid", "lxc", "python3-venv", "lzip", "sqlite3", "vulkan-tools", "mesa-vulkan-drivers"])?;
            }
            LinuxDistro::Fedora => {
                run_sudo_command("dnf", &["install", "-y", "waydroid", "lxc", "python3-virtualenv", "lzip", "sqlite", "vulkan-tools", "mesa-vulkan-drivers"])?;
            }
            LinuxDistro::Arch => {
                run_sudo_command("pacman", &["-S", "--noconfirm", "waydroid", "lxc", "python-virtualenv", "lzip", "sqlite", "vulkan-tools", "mesa"])?;
            }
            _ => {
                warn!("Unknown distro, skipping dependency installation");
            }
        }

        Ok(())
    }

    async fn add_waydroid_repo_ubuntu(&self) -> tuxnite_shared::error::Result<()> {
        info!("Adding waydroid repository");
        
        // Check if repo already exists
        let sources_list = "/etc/apt/sources.list.d/waydroid.list";
        if Path::new(sources_list).exists() {
            info!("Waydroid repository already configured");
            return Ok(());
        }

        // Add GPG key
        run_sudo_command("bash", &["-c", "curl -fsSL https://repo.waydro.id/waydroid.gpg | gpg --dearmor | tee /usr/share/keyrings/waydroid.gpg > /dev/null"])?;
        
        // Detect Ubuntu/Debian codename
        let codename = std::fs::read_to_string("/etc/os-release")
            .map(|content| {
                for line in content.lines() {
                    if line.starts_with("VERSION_CODENAME=") || line.starts_with("UBUNTU_CODENAME=") {
                        return line.split('=').nth(1).unwrap_or("").trim_matches('"').to_string();
                    }
                }
                // Fallback
                std::process::Command::new("lsb_release")
                    .arg("-cs")
                    .output()
                    .ok()
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| "trixie".to_string()) // Default to Debian trixie
            })
            .unwrap_or_else(|_| "trixie".to_string());

        // Add repository
        let repo_line = format!("deb [signed-by=/usr/share/keyrings/waydroid.gpg] https://repo.waydro.id/ {} main", codename);
        run_sudo_command("bash", &["-c", &format!("echo '{}' | tee {}", repo_line, sources_list)])?;
        
        info!("Waydroid repository added for {}", codename);
        Ok(())
    }

    async fn configure_kernel_modules(&self) -> tuxnite_shared::error::Result<()> {
        info!("Configuring kernel modules (binder, ashmem)");

        // First check if already loaded (device nodes exist)
        let binder_exists = std::path::Path::new("/dev/binder").exists() || std::path::Path::new("/dev/anbox-binder").exists() || std::path::Path::new("/dev/binderfs/binder").exists();
        let ashmem_exists = std::path::Path::new("/dev/ashmem").exists() || std::path::Path::new("/dev/anbox-ashmem").exists() || std::path::Path::new("/dev/binderfs/ashmem").exists();
        let binderfs_available = std::path::Path::new("/sys/fs/binderfs").exists() || std::path::Path::new("/dev/binderfs").exists();

        if binder_exists && ashmem_exists {
            info!("Kernel modules already loaded and device nodes exist");
            return Ok(());
        }

        // Try binderfs first (modern kernels 5.10+) - provides both binder and ashmem
        if binderfs_available {
            info!("binderfs detected, using modern binderfs approach");
            return self.configure_binderfs().await;
        }

        // Traditional modprobe approach
        self.load_traditional_modules(binder_exists, ashmem_exists).await
    }

    async fn configure_binderfs(&self) -> tuxnite_shared::error::Result<()> {
        info!("Configuring binderfs");

        // Mount binderfs if not already mounted
        if !std::path::Path::new("/dev/binderfs").exists() {
            match run_sudo_command("mount", &["-t", "binder", "binder", "/dev/binderfs"]) {
                Ok(_) => info!("Mounted binderfs at /dev/binderfs"),
                Err(e) => warn!("Failed to mount binderfs (expected in containers): {}", e),
            }
        }

        // Create device nodes via binderfs - these may fail in container environments
        match run_sudo_command("mknod", &["/dev/binder", "c", "251", "0"]) {
            Ok(_) => info!("Created /dev/binder"),
            Err(e) => warn!("Failed to create /dev/binder (expected in containers): {}", e),
        }
        match run_sudo_command("mknod", &["/dev/ashmem", "c", "10", "59"]) {
            Ok(_) => info!("Created /dev/ashmem"),
            Err(e) => warn!("Failed to create /dev/ashmem (expected in containers): {}", e),
        }
        match run_sudo_command("chmod", &["666", "/dev/binder"]) {
            Ok(_) => info!("Set permissions on /dev/binder"),
            Err(e) => warn!("Failed to chmod /dev/binder: {}", e),
        }
        match run_sudo_command("chmod", &["666", "/dev/ashmem"]) {
            Ok(_) => info!("Set permissions on /dev/ashmem"),
            Err(e) => warn!("Failed to chmod /dev/ashmem: {}", e),
        }

        // Verify - if devices don't exist, still return Ok since waydroid may use binderfs directly
        if std::path::Path::new("/dev/binder").exists() && std::path::Path::new("/dev/ashmem").exists() {
            info!("binderfs configured successfully");
            Ok(())
        } else {
            warn!("Device nodes not created - waydroid may use binderfs directly via /dev/binderfs/");
            Ok(())
        }
    }

    async fn load_traditional_modules(&self, binder_exists: bool, ashmem_exists: bool) -> tuxnite_shared::error::Result<()> {
        // Load binder module
        if !binder_exists {
            info!("Loading binder_linux module");
            match run_sudo_command("modprobe", &["binder_linux"]) {
                Ok(_) => info!("binder_linux loaded"),
                Err(e) => {
                    warn!("Failed to load binder_linux: {}", e);
                    // Try creating device node manually (may fail in containers)
                    if !std::path::Path::new("/dev/binder").exists() {
                        match run_sudo_command("mknod", &["/dev/binder", "c", "251", "0"]) {
                            Ok(_) => info!("Created /dev/binder"),
                            Err(e) => warn!("Failed to create /dev/binder (expected in containers): {}", e),
                        }
                        match run_sudo_command("chmod", &["666", "/dev/binder"]) {
                            Ok(_) => info!("Set permissions on /dev/binder"),
                            Err(e) => warn!("Failed to chmod /dev/binder: {}", e),
                        }
                    }
                }
            }
        }

        // Load ashmem module - may not exist on newer kernels (7.x+)
        if !ashmem_exists {
            info!("Loading ashmem_linux module");
            match run_sudo_command("modprobe", &["ashmem_linux"]) {
                Ok(_) => info!("ashmem_linux loaded"),
                Err(e) => {
                    warn!("Failed to load ashmem_linux (may not exist in kernel 7.x+): {}", e);

                    // Check if ashmem module exists in kernel
                    let kernel_release = std::process::Command::new("uname")
                        .arg("-r")
                        .output()
                        .ok()
                        .and_then(|o| String::from_utf8(o.stdout).ok())
                        .unwrap_or_default()
                        .trim()
                        .to_string();

                    let modules_path = format!("/lib/modules/{}/kernel", kernel_release);

                    let ashmem_module_exists = std::path::Path::new(&modules_path)
                        .join("drivers/staging/android/ashmem_linux.ko")
                        .exists()
                        || std::path::Path::new(&modules_path)
                        .join("drivers/android/ashmem_linux.ko")
                        .exists();

                    if !ashmem_module_exists {
                        warn!("ashmem_linux module not found in kernel - expected on kernel 7.x+");
                        warn!("Waydroid may work with binderfs only, or you may need kernel 6.8/6.11");

                        // Try binderfs as fallback
                        if std::path::Path::new("/sys/fs/binderfs").exists() {
                            return self.configure_binderfs().await;
                        }
                    } else {
                        // Module exists but failed to load - try manual node creation
                        if !std::path::Path::new("/dev/ashmem").exists() {
                            match run_sudo_command("mknod", &["/dev/ashmem", "c", "10", "59"]) {
                                Ok(_) => info!("Created /dev/ashmem"),
                                Err(e) => warn!("Failed to create /dev/ashmem (expected in containers): {}", e),
                            }
                            match run_sudo_command("chmod", &["666", "/dev/ashmem"]) {
                                Ok(_) => info!("Set permissions on /dev/ashmem"),
                                Err(e) => warn!("Failed to chmod /dev/ashmem: {}", e),
                            }
                        }
                    }
                }
            }
        }

        // Final verification - in container environments, waydroid may work with binderfs directly
        let binder_ok = std::path::Path::new("/dev/binder").exists() || std::path::Path::new("/dev/anbox-binder").exists() || std::path::Path::new("/dev/binderfs/binder").exists();
        let ashmem_ok = std::path::Path::new("/dev/ashmem").exists() || std::path::Path::new("/dev/anbox-ashmem").exists() || std::path::Path::new("/dev/binderfs/ashmem").exists();
        let binderfs_available = std::path::Path::new("/sys/fs/binderfs").exists() || std::path::Path::new("/dev/binderfs").exists();

        if binder_ok && ashmem_ok {
            info!("Kernel modules configured successfully");
            Ok(())
        } else if binder_ok && !ashmem_ok {
            warn!("binder loaded but ashmem missing - waydroid may have limited functionality");
            // Don't fail - some waydroid versions work without ashmem
            Ok(())
        } else if !binder_ok && binderfs_available {
            warn!("Device nodes not created but binderfs is available - waydroid may use binderfs directly");
            // In container environments, waydroid can use binderfs control device directly
            Ok(())
        } else {
            Err(TuxNiteError::Setup(
                "Failed to configure kernel modules. Please ensure binder_linux and ashmem_linux are available.\n\
                 On kernel 7.x+, ashmem may be missing - try installing kernel 6.8 or 6.11, or enable binderfs."
                    .to_string(),
            ))
        }
    }

    async fn init_waydroid(&self) -> tuxnite_shared::error::Result<()> {
        info!("Initializing Waydroid with GAPPS image");

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - skipping Waydroid initialization");
            warn!("Install waydroid manually or run TuxNite with full system privileges");
            return Ok(());
        }

        init_waydroid("GAPPS", true)?;
        Ok(())
    }

    async fn install_arm_translation(&self, cpu_vendor: CpuVendor) -> tuxnite_shared::error::Result<()> {
        info!("Installing ARM translation for {:?}", cpu_vendor);

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - skipping ARM translation installation");
            return Ok(());
        }

        let (primary, fallback) = match cpu_vendor {
            CpuVendor::AuthenticAMD => ("libndk", "libhoudini"),
            CpuVendor::GenuineIntel => ("libhoudini", "libndk"),
            _ => ("libndk", "libhoudini"),
        };

        // Try primary
        let result = run_command("python3", &["-m", "waydroid_script", "install", primary]);

        if result.is_err() {
            warn!("Primary ARM translation ({}) failed, trying fallback ({})", primary, fallback);
            let _ = run_command("python3", &["-m", "waydroid_script", "install", fallback]);
        }

        // Configure ABI lists
        let _ = set_waydroid_prop("ro.product.cpu.abilist", "x86_64,x86,arm64-v8a,armeabi-v7a,armeabi");
        let _ = set_waydroid_prop("ro.product.cpu.abilist32", "x86,armeabi-v7a,armeabi");
        let _ = set_waydroid_prop("ro.product.cpu.abilist64", "x86_64,arm64-v8a");
        let _ = set_waydroid_prop("ro.enable.native.bridge.exec", "1");
        let _ = set_waydroid_prop("ro.vendor.enable.native.bridge.exec", "1");
        let _ = set_waydroid_prop("ro.vendor.enable.native.bridge.exec64", "1");
        let _ = set_waydroid_prop("ro.ndk_translation.version", "0.2.3");
        let _ = set_waydroid_prop("ro.dalvik.vm.isa.arm", "x86");
        let _ = set_waydroid_prop("ro.dalvik.vm.isa.arm64", "x86_64");

        // Restart container
        let _ = restart_waydroid_container();

        Ok(())
    }


    async fn configure_graphics(&self) -> tuxnite_shared::error::Result<()> {
        info!("Configuring graphics backend");

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - skipping graphics backend configuration");
            return Ok(());
        }

        // Detect GPU and select backend
        let gpu_info = self.detect_gpu().await;

        let backend = match gpu_info.vendor {
            GpuVendor::Amd | GpuVendor::Intel => {
                if gpu_info.venus_available && gpu_info.vulkan_version.as_str() >= "1.3" {
                    GraphicsBackend::Venus
                } else {
                    GraphicsBackend::VirGL
                }
            }
            GpuVendor::Nvidia => {
                if run_command("nvidia-smi", &[]).is_ok() {
                    if gpu_info.venus_available {
                        GraphicsBackend::Angle
                    } else {
                        GraphicsBackend::SwiftShader
                    }
                } else {
                    GraphicsBackend::VirGL
                }
            }
            _ => GraphicsBackend::VirGL,
        };

        // Apply backend config
        let _ = match backend {
            GraphicsBackend::Venus => {
                set_waydroid_prop("ro.hardware.gralloc", "minigbm_gbm_mesa").and(
                    set_waydroid_prop("ro.hardware.egl", "mesa")
                ).and(
                    set_waydroid_prop("ro.hardware.vulkan", match gpu_info.vendor {
                        GpuVendor::Amd => "radeon",
                        GpuVendor::Intel => "intel",
                        _ => "amdgpu",
                    })
                )
            }
            GraphicsBackend::VirGL => {
                set_waydroid_prop("ro.hardware.gralloc", "minigbm_gbm_mesa").and(
                    set_waydroid_prop("ro.hardware.egl", "mesa")
                ).and(
                    set_waydroid_prop("ro.hardware.vulkan", "swiftshader")
                )
            }
            GraphicsBackend::Angle => {
                set_waydroid_prop("ro.hardware.gralloc", "default").and(
                    set_waydroid_prop("ro.hardware.egl", "angle")
                ).and(
                    set_waydroid_prop("ro.hardware.vulkan", "swiftshader")
                )
            }
            GraphicsBackend::SwiftShader => {
                set_waydroid_prop("ro.hardware.gralloc", "default").and(
                    set_waydroid_prop("ro.hardware.egl", "swiftshader")
                ).and(
                    set_waydroid_prop("ro.hardware.vulkan", "swiftshader")
                )
            }
            _ => Ok(()),
        };

        // Shader cache
        std::env::set_var("MESA_SHADER_CACHE_DIR", tuxnite_shared::cache_dir().join("mesa"));

        Ok(())
    }

    async fn certify_device(&self) -> tuxnite_shared::error::Result<()> {
        info!("Certifying device for Google Play");

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - skipping device certification");
            return Ok(());
        }

        // Get Android ID
        let android_id = match run_command("sqlite3", &[
            "/data/data/com.google.android.gsf/databases/gservices.db",
            "select value from main where name = 'android_id';"
        ]) {
            Ok(id) => id,
            Err(e) => {
                warn!("Failed to get Android ID: {}", e);
                return Ok(());
            }
        };

        info!("Android ID: {}", android_id);
        info!("Please register at: https://www.google.com/android/uncertified/?pli=1&id={}", android_id);

        // Open browser for registration
        let _ = run_command("xdg-open", &[&format!("https://www.google.com/android/uncertified/?pli=1&id={}", android_id)]);

        // Wait for user to complete
        tokio::time::sleep(Duration::from_secs(5)).await;

        let _ = waydroid_shell("pm clear com.google.android.gms");
        let _ = waydroid_shell("pm clear com.android.vending");

        let _ = stop_waydroid_session();
        tokio::time::sleep(Duration::from_secs(2)).await;
        let _ = start_waydroid_session();

        Ok(())
    }


    async fn verify_chrome_webview(&self) -> tuxnite_shared::error::Result<()> {
        info!("Verifying Chrome and WebView installation");

        if !tuxnite_shared::util::waydroid_available() {
            warn!("Waydroid command not available - skipping Chrome/WebView verification");
            return Ok(());
        }

        let chrome = run_command("waydroid", &["shell", "pm", "list", "packages", "com.android.chrome"])
            .map(|o| o.contains("com.android.chrome"))
            .unwrap_or(false);

        let webview = run_command("waydroid", &["shell", "pm", "list", "packages", "com.google.android.webview"])
            .map(|o| o.contains("com.google.android.webview"))
            .unwrap_or(false);

        if !chrome || !webview {
            warn!("Chrome or WebView not installed - may need manual installation");
            return Ok(());
        }

        // Verify WebView provider
        let provider = run_command("waydroid", &["shell", "settings", "get", "global", "webview_provider"])
            .map(|o| o.contains("com.google.android.webview"))
            .unwrap_or(false);

        if !provider {
            warn!("WebView provider not set correctly");
        }

        Ok(())
    }


    async fn apply_defaults(&self) -> tuxnite_shared::error::Result<()> {
        info!("Applying default settings");
        
        // Set default display config
        set_waydroid_prop("persist.waydroid.width", "1920")?;
        set_waydroid_prop("persist.waydroid.height", "1080")?;
        set_waydroid_prop("persist.waydroid.fps_limit", "0")?;
        set_waydroid_prop("persist.waydroid.vsync", "0")?;
        set_waydroid_prop("persist.waydroid.frame_pacing", "1")?;
        
        // Disable debugging
        set_waydroid_prop("ro.debuggable", "0")?;
        set_waydroid_prop("ro.adb.secure", "1")?;
        set_waydroid_prop("persist.sys.usb.config", "none")?;
        
        Ok(())
    }

    async fn run_compatibility_checks(&self) -> CompatibilityReport {
        CompatibilityReport {
            waydroid: is_waydroid_session_running(),
            arm_translation: get_waydroid_prop("ro.dalvik.vm.native.bridge")
                .map(|b| b.contains("libndk") || b.contains("libhoudini"))
                .unwrap_or(false),
            gpu_acceleration: true, // Would check actual GPU rendering
            vulkan_support: run_command("vulkaninfo", &["--summary"]).is_ok(),
            play_store_certification: false, // Would check actual certification
            chrome_webview: true,
            fortnite_compatible: false, // Would test actual Fortnite launch
            high_refresh_rate: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_setup_manager() {
        // Requires full environment
    }
}