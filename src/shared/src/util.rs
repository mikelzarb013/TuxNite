//! Utility functions for TuxNite

use std::process::{Command, Stdio};
use std::path::Path;
use anyhow::{Result, Context};
use crate::types::*;
use crate::error::*;

/// Execute a command and return stdout
pub fn run_command(cmd: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(cmd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .with_context(|| format!("Failed to execute command: {}", cmd))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(TuxNiteError::Process(format!(
            "Command '{} {}' failed with exit code {:?}: {}",
            cmd,
            args.join(" "),
            output.status.code(),
            stderr
        )).into());
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Execute a command with sudo
pub fn run_sudo_command(cmd: &str, args: &[&str]) -> Result<String> {
    let mut sudo_args = vec!["-n"]; // non-interactive
    sudo_args.push(cmd);
    sudo_args.extend(args);

    run_command("sudo", &sudo_args)
}

/// Check if a command exists
pub fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Check if waydroid command is available and functional
pub fn waydroid_available() -> bool {
    if !command_exists("waydroid") {
        return false;
    }
    // Actually test that waydroid runs (Python dependencies may be missing)
    match run_command("waydroid", &["--version"]) {
        Ok(_) => true,
        Err(_) => false,
    }
}

/// Get Waydroid property
pub fn get_waydroid_prop(key: &str) -> Result<String> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process(format!(
            "waydroid command not available - required for '{}'", key
        )).into());
    }
    run_command("waydroid", &["prop", "get", key])
}

/// Set Waydroid property
pub fn set_waydroid_prop(key: &str, value: &str) -> Result<()> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process(format!(
            "waydroid command not available - required for setting '{}'", key
        )).into());
    }
    run_command("waydroid", &["prop", "set", key, value])?;
    Ok(())
}

/// Run command in Waydroid shell
pub fn waydroid_shell(cmd: &str) -> Result<String> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process("waydroid command not available".to_string()).into());
    }
    run_command("waydroid", &["shell", "--", "sh", "-c", cmd])
}

/// Check if Waydroid session is running
pub fn is_waydroid_session_running() -> bool {
    if !waydroid_available() {
        return false;
    }
    run_command("waydroid", &["session", "status"])
        .map(|output| output.contains("RUNNING"))
        .unwrap_or(false)
}

/// Check if Waydroid container is running
pub fn is_waydroid_container_running() -> bool {
    // Use waydroid container status directly instead of systemctl
    // (works in environments where systemd isn't PID 1)
    if !waydroid_available() {
        return false;
    }
    run_command("waydroid", &["container", "status"])
        .map(|output| output.trim() == "RUNNING")
        .unwrap_or(false)
}

/// Start Waydroid session
pub fn start_waydroid_session() -> Result<()> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process("waydroid command not available".to_string()).into());
    }
    run_command("waydroid", &["session", "start"])?;
    Ok(())
}

/// Stop Waydroid session
pub fn stop_waydroid_session() -> Result<()> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process("waydroid command not available".to_string()).into());
    }
    run_command("waydroid", &["session", "stop"])?;
    Ok(())
}

/// Restart Waydroid container service
pub fn restart_waydroid_container() -> Result<()> {
    // Use waydroid container command directly instead of systemctl
    // (works in environments where systemd isn't PID 1)
    if !waydroid_available() {
        return Err(TuxNiteError::Process("waydroid command not available".to_string()).into());
    }
    run_sudo_command("waydroid", &["container", "restart"])?;
    Ok(())
}

/// Upgrade Waydroid images
pub fn upgrade_waydroid() -> Result<()> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process("waydroid command not available".to_string()).into());
    }
    run_sudo_command("waydroid", &["upgrade", "-o"])?;
    Ok(())
}

/// Initialize Waydroid
pub fn init_waydroid(image_type: &str, force: bool) -> Result<()> {
    if !waydroid_available() {
        return Err(TuxNiteError::Process("waydroid command not available".to_string()).into());
    }
    let mut args = vec!["init", "-s", image_type];
    if force {
        args.push("-f");
    }
    run_sudo_command("waydroid", &args)?;
    Ok(())
}

/// Detect Linux distribution
pub fn detect_distro() -> LinuxDistro {
    // Try /etc/os-release first
    if let Ok(content) = std::fs::read_to_string("/etc/os-release") {
        let content = content.to_lowercase();
        if content.contains("ubuntu") || content.contains("linuxmint") || content.contains("mint") {
            if content.contains("mint") {
                return LinuxDistro::LinuxMint;
            }
            return LinuxDistro::Ubuntu;
        }
        if content.contains("debian") {
            return LinuxDistro::Debian;
        }
        if content.contains("fedora") {
            return LinuxDistro::Fedora;
        }
        if content.contains("arch") || content.contains("manjaro") || content.contains("endeavouros") {
            return LinuxDistro::Arch;
        }
    }

    // Fallback: check for package managers
    if Path::new("/usr/bin/apt").exists() {
        if Path::new("/etc/linuxmint").exists() {
            LinuxDistro::LinuxMint
        } else {
            LinuxDistro::Ubuntu
        }
    } else if Path::new("/usr/bin/dnf").exists() {
        LinuxDistro::Fedora
    } else if Path::new("/usr/bin/pacman").exists() {
        LinuxDistro::Arch
    } else {
        LinuxDistro::Unknown
    }
}

/// Detect CPU vendor
pub fn detect_cpu_vendor() -> CpuVendor {
    if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
        for line in content.lines() {
            if line.starts_with("vendor_id") {
                if line.contains("AuthenticAMD") {
                    return CpuVendor::AuthenticAMD;
                }
                if line.contains("GenuineIntel") {
                    return CpuVendor::GenuineIntel;
                }
            }
        }
    }
    CpuVendor::Unknown
}

/// Detect if KVM is supported
pub fn check_kvm() -> bool {
    Path::new("/dev/kvm").exists()
}

/// Check if binder kernel module is loaded
pub fn check_binder_module() -> bool {
    Path::new("/dev/binder").exists() 
        || Path::new("/dev/anbox-binder").exists()
        || Path::new("/dev/binderfs/binder").exists()
}

/// Check if ashmem kernel module is loaded
pub fn check_ashmem_module() -> bool {
    Path::new("/dev/ashmem").exists() 
        || Path::new("/dev/anbox-ashmem").exists()
        || Path::new("/dev/binderfs/ashmem").exists()
}

/// Detect if running in Wayland session
pub fn is_wayland_session() -> bool {
    std::env::var("WAYLAND_DISPLAY").is_ok()
        || std::env::var("XDG_SESSION_TYPE").map(|v| v == "wayland").unwrap_or(false)
}

/// Get total system RAM in GB
pub fn get_total_ram_gb() -> u64 {
    if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            if line.starts_with("MemTotal:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Ok(kb) = parts[1].parse::<u64>() {
                        return (kb / 1024 / 1024).max(1); // Convert KB to GB
                    }
                }
            }
        }
    }
    8 // Default fallback
}

/// Parse resolution string (e.g., "1920x1080")
pub fn parse_resolution(s: &str) -> Option<Resolution> {
    let parts: Vec<&str> = s.split('x').collect();
    if parts.len() == 2 {
        if let (Ok(w), Ok(h)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
            return Some(Resolution { width: w, height: h });
        }
    }
    None
}

/// Format bytes as human readable string
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{} {}", size as u64, UNITS[unit_idx])
    } else {
        format!("{:.1} {}", size, UNITS[unit_idx])
    }
}

/// Get current timestamp in milliseconds
pub fn current_timestamp_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Check if running as root
pub fn is_root() -> bool {
    unsafe { libc::getuid() == 0 }
}

/// Ensure directory exists
pub fn ensure_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        std::fs::create_dir_all(path)
            .with_context(|| format!("Failed to create directory: {}", path.display()))?;
    }
    Ok(())
}

/// Read file to string with error context
pub fn read_file(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))
}

/// Write string to file with error context
pub fn write_file(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        ensure_dir(parent)?;
    }
    std::fs::write(path, content)
        .with_context(|| format!("Failed to write file: {}", path.display()))
}

/// Run a command and stream output to a callback
pub fn run_command_stream<F>(cmd: &str, args: &[&str], mut callback: F) -> Result<()>
where
    F: FnMut(&str),
{
    let mut child = Command::new(cmd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to spawn command: {}", cmd))?;

    use std::io::{BufRead, BufReader};

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            if let Ok(line) = line {
                callback(&line);
            }
        }
    }

    let status = child.wait()?;
    if !status.success() {
        return Err(TuxNiteError::Process(format!(
            "Command '{} {}' failed with exit code {:?}",
            cmd,
            args.join(" "),
            status.code()
        )).into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_resolution() {
        assert_eq!(parse_resolution("1920x1080"), Some(Resolution { width: 1920, height: 1080 }));
        assert_eq!(parse_resolution("2560x1440"), Some(Resolution { width: 2560, height: 1440 }));
        assert_eq!(parse_resolution("invalid"), None);
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.0 GB");
    }

    #[test]
    fn test_resolution_aspect_ratio() {
        let r = Resolution { width: 1920, height: 1080 };
        assert!((r.aspect_ratio() - 16.0/9.0).abs() < 0.01);
    }
}