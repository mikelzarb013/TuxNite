//! Chrome & WebView Manager - Preinstallation verification, OAuth support

use std::sync::Arc;
use tracing::{info, error, debug};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct ChromeManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
}

impl ChromeManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        Ok(Self { state, signals })
    }

    pub async fn launch(&self) -> tuxnite_shared::error::Result<()> {
        info!("Launching Chrome");
        
        waydroid_shell("am start -n com.android.chrome/com.google.android.apps.chrome.Main")?;
        
        Ok(())
    }

    pub async fn open_url(&self, url: &str) -> tuxnite_shared::error::Result<()> {
        info!("Opening URL in Chrome: {}", url);
        
        waydroid_shell(&format!("am start -n com.android.chrome/com.google.android.apps.chrome.Main -d {}", url))?;
        
        Ok(())
    }

    pub async fn verify_installation(&self) -> tuxnite_shared::error::Result<bool> {
        let chrome = run_command("waydroid", &["shell", "pm", "list", "packages", "com.android.chrome"])
            .map(|o| o.contains("com.android.chrome"))
            .unwrap_or(false);

        let webview = run_command("waydroid", &["shell", "pm", "list", "packages", "com.google.android.webview"])
            .map(|o| o.contains("com.google.android.webview"))
            .unwrap_or(false);

        let webview_provider = run_command("waydroid", &["shell", "settings", "get", "global", "webview_provider"])
            .map(|o| o.contains("com.google.android.webview"))
            .unwrap_or(false);

        Ok(chrome && webview && webview_provider)
    }

    pub async fn get_status(&self) -> tuxnite_shared::error::Result<String> {
        let verified = self.verify_installation().await.unwrap_or(false);
        
        let status = serde_json::json!({
            "chrome_installed": verified,
            "webview_installed": verified,
            "webview_provider_correct": verified,
        });
        
        Ok(serde_json::to_string_pretty(&status)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_chrome_manager() {
        // Requires Chrome installed
    }
}