//! Google Play Manager - GApps installation, certification, account management

use std::sync::Arc;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct GooglePlayManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    certified: bool,
}

impl GooglePlayManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        let certified = Self::check_certification().await;
        
        Ok(Self {
            state,
            signals,
            certified,
        })
    }

    async fn check_certification() -> bool {
        // Check if device is already certified
        run_command("sqlite3", &[
            "/data/data/com.google.android.gsf/databases/gservices.db",
            "select value from main where name = 'android_id';"
        ]).is_ok()
    }

    pub async fn install_gapps(&self) -> tuxnite_shared::error::Result<()> {
        info!("Installing Google Apps (GAPPS)");
        
        // Initialize Waydroid with GAPPS image
        init_waydroid("GAPPS", true)?;
        
        // Install additional components via waydroid_script
        run_command("python3", &["-m", "waydroid_script", "install", "gapps"])?;
        
        Ok(())
    }

    pub async fn certify_device(&self) -> tuxnite_shared::error::Result<String> {
        info!("Starting device certification process");
        
        // Get Android ID
        let android_id = Self::get_android_id().await?;
        
        // Open registration URL
        let url = format!("https://www.google.com/android/uncertified/?pli=1&id={}", android_id);
        run_command("xdg-open", &[&url])?;
        
        info!("Please register device at: {}", url);
        info!("Android ID: {}", android_id);
        
        // Wait for user to complete registration
        // In real implementation, this would poll for certification status
        
        Ok(android_id)
    }

    async fn get_android_id() -> tuxnite_shared::error::Result<String> {
        let output = run_command("sqlite3", &[
            "/data/data/com.google.android.gsf/databases/gservices.db",
            "select value from main where name = 'android_id';"
        ])?;
        
        Ok(output.trim().to_string())
    }

    pub async fn clear_play_services_cache(&self) -> tuxnite_shared::error::Result<()> {
        info!("Clearing Google Play Services cache");
        
        waydroid_shell("pm clear com.google.android.gms")?;
        waydroid_shell("pm clear com.android.vending")?;
        
        Ok(())
    }

    pub async fn open_store(&self) -> tuxnite_shared::error::Result<()> {
        info!("Opening Google Play Store");
        
        waydroid_shell("am start -n com.android.vending/com.google.android.finsky.activities.MainActivity")?;
        
        Ok(())
    }

    pub async fn is_certified(&self) -> bool {
        self.certified
    }

    pub async fn install_microg(&self) -> tuxnite_shared::error::Result<()> {
        info!("Installing MicroG as GApps alternative");
        
        run_command("python3", &["-m", "waydroid_script", "install", "microg"])?;
        
        Ok(())
    }

    pub async fn get_status(&self) -> tuxnite_shared::error::Result<String> {
        let status = serde_json::json!({
            "certified": self.certified,
            "gapps_installed": Self::check_gapps_installed().await,
            "play_services_version": Self::get_play_services_version().await,
        });
        
        Ok(serde_json::to_string_pretty(&status)?)
    }

    async fn check_gapps_installed() -> bool {
        run_command("waydroid", &["shell", "pm", "list", "packages", "com.android.vending"])
            .map(|o| o.contains("com.android.vending"))
            .unwrap_or(false)
    }

    async fn get_play_services_version() -> String {
        run_command("waydroid", &["shell", "dumpsys", "package", "com.google.android.gms"])
            .map(|o| {
                for line in o.lines() {
                    if line.contains("versionName") {
                        return line.split('=').nth(1).unwrap_or("").trim().to_string();
                    }
                }
                "unknown".to_string()
            })
            .unwrap_or("unknown".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_google_play_manager() {
        // Requires Waydroid with GAPPS
    }
}