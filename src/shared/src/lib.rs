//! TuxNite Shared Library
//! Common types, D-Bus interfaces, and shared functionality

pub mod dbus;
pub mod config;
pub mod error;
pub mod types;
pub mod util;

pub use dbus::*;
pub use config::*;
pub use error::*;
pub use types::*;
pub use util::*;

/// TuxNite version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// D-Bus service name
pub const DBUS_SERVICE: &str = "id.tuxnite.Manager1";

/// D-Bus object path
pub const DBUS_PATH: &str = "/id/tuxnite/Manager1";

/// D-Bus interface name
pub const DBUS_INTERFACE: &str = "id.tuxnite.Manager1";

/// Default configuration directory
pub fn config_dir() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("/etc"))
        .join("tuxnite")
}

/// Default data directory
pub fn data_dir() -> std::path::PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("/var/lib"))
        .join("tuxnite")
}

/// Default cache directory
pub fn cache_dir() -> std::path::PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("/var/cache"))
        .join("tuxnite")
}

/// Default log file path
pub fn log_file() -> std::path::PathBuf {
    data_dir().join("tuxnite.log")
}