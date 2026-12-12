//! Monitoring Manager - Live metrics collection

use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{debug, warn, info};
use tuxnite_shared::types::*;
use tuxnite_shared::error::*;
use tuxnite_shared::util::*;
use crate::manager::state::DaemonStateManager;
use crate::manager::signals::SignalEmitter;

pub struct MonitoringManager {
    state: Arc<DaemonStateManager>,
    signals: Arc<SignalEmitter>,
    metrics: Arc<RwLock<SystemMetrics>>,
    fps_metrics: Arc<RwLock<FpsMetrics>>,
    collection_interval: Duration,
}

impl MonitoringManager {
    pub async fn new(state: Arc<DaemonStateManager>, signals: Arc<SignalEmitter>) -> tuxnite_shared::error::Result<Self> {
        Ok(Self {
            state,
            signals,
            metrics: Arc::new(RwLock::new(SystemMetrics::default())),
            fps_metrics: Arc::new(RwLock::new(FpsMetrics::default())),
            collection_interval: Duration::from_millis(500),
        })
    }

    pub async fn start_collection(&self) -> tuxnite_shared::error::Result<()> {
        info!("Starting metrics collection");
        
        let metrics_ref = self.metrics.clone();
        let fps_ref = self.fps_metrics.clone();
        let collection_interval = self.collection_interval;
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(collection_interval);
            loop {
                interval.tick().await;
                
                // Collect system metrics
                if let Ok(m) = collect_system_metrics().await {
                    *metrics_ref.write().await = m;
                }
                
                // Collect FPS metrics
                if let Ok(f) = collect_fps_metrics().await {
                    *fps_ref.write().await = f;
                }
            }
        });

        Ok(())
    }

    pub async fn get_cpu_usage(&self) -> f64 {
        self.metrics.read().await.cpu_usage_percent
    }

    pub async fn get_gpu_usage(&self) -> f64 {
        self.metrics.read().await.gpu_usage_percent
    }

    pub async fn get_ram_usage(&self) -> u64 {
        self.metrics.read().await.ram_used_mb
    }

    pub async fn get_fps(&self) -> f64 {
        self.fps_metrics.read().await.fps_rendered
    }

    pub async fn get_frame_time_ms(&self) -> f64 {
        self.fps_metrics.read().await.frame_time_p50_ms
    }

    pub async fn get_metrics(&self) -> SystemMetrics {
        self.metrics.read().await.clone()
    }

    pub async fn get_fps_metrics(&self) -> FpsMetrics {
        self.fps_metrics.read().await.clone()
    }

    pub async fn set_collection_interval(&mut self, ms: u32) {
        self.collection_interval = Duration::from_millis(ms as u64);
    }
}

async fn collect_system_metrics() -> tuxnite_shared::error::Result<SystemMetrics> {
    let mut metrics = SystemMetrics::default();

    // CPU usage
    metrics.cpu_usage_percent = read_cpu_usage().await.unwrap_or(0.0);
    
    // CPU temperature
    metrics.cpu_temp_celsius = read_cpu_temp().await;

    // GPU usage
    metrics.gpu_usage_percent = read_gpu_usage().await.unwrap_or(0.0);
    
    // GPU temperature
    metrics.gpu_temp_celsius = read_gpu_temp().await;
    
    // GPU VRAM
    metrics.gpu_vram_used_mb = read_gpu_vram().await.unwrap_or(0);

    // RAM
    if let Ok((used, total)) = read_ram_usage().await {
        metrics.ram_used_mb = used;
        metrics.ram_total_mb = total;
    }
    
    // Swap
    metrics.swap_used_mb = read_swap_usage().await.unwrap_or(0);

    // Network
    metrics.net_rx_mbps = 0.0; // Would calculate from /proc/net/dev
    metrics.net_tx_mbps = 0.0;

    Ok(metrics)
}

async fn read_cpu_usage() -> tuxnite_shared::error::Result<f64> {
    // Read from /proc/stat
    let content = std::fs::read_to_string("/proc/stat")?;
    let first_line = content.lines().next().unwrap_or("");
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    
    if parts.len() >= 8 {
        let user: u64 = parts[1].parse()?;
        let nice: u64 = parts[2].parse()?;
        let system: u64 = parts[3].parse()?;
        let idle: u64 = parts[4].parse()?;
        let iowait: u64 = parts[5].parse()?;
        let irq: u64 = parts[6].parse()?;
        let softirq: u64 = parts[7].parse()?;
        let steal: u64 = parts.get(8).unwrap_or(&"0").parse()?;
        let _guest: u64 = parts.get(9).unwrap_or(&"0").parse()?;
        let _guest_nice: u64 = parts.get(10).unwrap_or(&"0").parse()?;

        let total = user + nice + system + idle + iowait + irq + softirq + steal;
        let idle_total = idle + iowait;
        
        // This is a simplified single-sample calculation
        // Real implementation would track delta between samples
        let usage = 100.0 * (total - idle_total) as f64 / total as f64;
        return Ok(usage);
    }

    Ok(0.0)
}

async fn read_cpu_temp() -> Option<f64> {
    // Try various thermal zones
    for i in 0..10 {
        let path = format!("/sys/class/thermal/thermal_zone{}/temp", i);
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(temp) = content.trim().parse::<i32>() {
                // Check if this is CPU temp (usually zone 0 or 1)
                let type_path = format!("/sys/class/thermal/thermal_zone{}/type", i);
                if let Ok(t) = std::fs::read_to_string(&type_path) {
                    if t.contains("cpu") || t.contains("CPU") || t.contains("x86") {
                        return Some(temp as f64 / 1000.0);
                    }
                }
            }
        }
    }
    None
}

async fn read_gpu_usage() -> tuxnite_shared::error::Result<f64> {
    // Try AMD
    if let Ok(output) = run_command("radeontop", &["-d", "-", "-l", "1"]) {
        for line in output.lines() {
            if line.contains("gpu") && line.contains("%") {
                if let Some(idx) = line.find("gpu") {
                    let rest = &line[idx..];
                    if let Some(pct_idx) = rest.find("%") {
                        let num_str = &rest[3..pct_idx].trim();
                        if let Ok(val) = num_str.parse::<f64>() {
                            return Ok(val);
                        }
                    }
                }
            }
        }
    }

    // Try NVIDIA
    if let Ok(output) = run_command("nvidia-smi", &["--query-gpu=utilization.gpu", "--format=csv,noheader,nounits"]) {
        if let Ok(val) = output.trim().parse::<f64>() {
            return Ok(val);
        }
    }

    // Try Intel
    if let Ok(_output) = run_command("intel_gpu_top", &["-J", "-s", "1000", "-o", "-"]) {
        // Parse JSON output
    }

    Ok(0.0)
}

async fn read_gpu_temp() -> Option<f64> {
    // AMD
    if let Ok(output) = run_command("radeontop", &["-d", "-", "-l", "1"]) {
        for line in output.lines() {
            if line.contains("temp") {
                if let Some(idx) = line.find("temp") {
                    let rest = &line[idx..];
                    if let Some(end) = rest.find(" ") {
                        let num_str = &rest[4..end].trim();
                        if let Ok(val) = num_str.parse::<f64>() {
                            return Some(val);
                        }
                    }
                }
            }
        }
    }

    // NVIDIA
    if let Ok(output) = run_command("nvidia-smi", &["--query-gpu=temperature.gpu", "--format=csv,noheader,nounits"]) {
        if let Ok(val) = output.trim().parse::<f64>() {
            return Some(val);
        }
    }

    None
}

async fn read_gpu_vram() -> tuxnite_shared::error::Result<u64> {
    // NVIDIA
    if let Ok(output) = run_command("nvidia-smi", &["--query-gpu=memory.used", "--format=csv,noheader,nounits"]) {
        if let Ok(val) = output.trim().parse::<u64>() {
            return Ok(val);
        }
    }

    // AMD - would need rocm-smi or similar
    Ok(0)
}

async fn read_ram_usage() -> tuxnite_shared::error::Result<(u64, u64)> {
    let content = std::fs::read_to_string("/proc/meminfo")?;
    let mut total = 0;
    let mut available = 0;
    
    for line in content.lines() {
        if line.starts_with("MemTotal:") {
            total = line.split_whitespace().nth(1).unwrap_or("0").parse::<u64>()? / 1024; // MB
        }
        if line.starts_with("MemAvailable:") {
            available = line.split_whitespace().nth(1).unwrap_or("0").parse::<u64>()? / 1024;
        }
    }
    
    let used = total.saturating_sub(available);
    Ok((used, total))
}

async fn read_swap_usage() -> tuxnite_shared::error::Result<u64> {
    let content = std::fs::read_to_string("/proc/meminfo")?;
    let mut total = 0;
    let mut free = 0;
    
    for line in content.lines() {
        if line.starts_with("SwapTotal:") {
            total = line.split_whitespace().nth(1).unwrap_or("0").parse::<u64>()? / 1024;
        }
        if line.starts_with("SwapFree:") {
            free = line.split_whitespace().nth(1).unwrap_or("0").parse::<u64>()? / 1024;
        }
    }
    
    Ok(total.saturating_sub(free))
}

async fn collect_fps_metrics() -> tuxnite_shared::error::Result<FpsMetrics> {
    // Get frame timing from Android SurfaceFlinger
    let output = waydroid_shell("dumpsys SurfaceFlinger --latency com.epicgames.fortnite")?;
    
    // Parse frame timing data
    // This is a simplified version - real implementation would parse all frames
    let mut frame_times = Vec::new();
    
    for line in output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if let (Ok(intended), Ok(actual), Ok(_ready)) = (
                parts[0].parse::<i64>(),
                parts[1].parse::<i64>(),
                parts[2].parse::<i64>(),
            ) {
                let frame_time = (actual - intended) as f64 / 1_000_000.0; // ns to ms
                if frame_time > 0.0 && frame_time < 100.0 {
                    frame_times.push(frame_time);
                }
            }
        }
    }
    
    if frame_times.is_empty() {
        return Ok(FpsMetrics::default());
    }
    
    frame_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    
    let count = frame_times.len();
    let p50 = frame_times[count / 2];
    let p99 = frame_times[(count as f64 * 0.99) as usize];
    let worst = *frame_times.last().unwrap();
    let avg = frame_times.iter().sum::<f64>() / count as f64;
    let fps = 1000.0 / avg;
    
    // Jank = frames > 1.5x target frame time (e.g., > 25ms for 60fps)
    let target_frame_time = 16.67; // 60fps
    let jank_count = frame_times.iter().filter(|&&t| t > target_frame_time * 1.5).count();
    let jank_pct = 100.0 * jank_count as f64 / count as f64;

    Ok(FpsMetrics {
        fps_rendered: fps,
        fps_presented: fps, // Would measure separately
        frame_time_p50_ms: p50,
        frame_time_p99_ms: p99,
        frame_time_worst_ms: worst,
        jank_percentage: jank_pct,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_monitoring() {
        // Requires running system
    }
}