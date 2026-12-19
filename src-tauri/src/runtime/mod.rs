//! Runtime abstraction. Implementations must be platform-aware and must never
//! assume that a runtime available on one host is available on another.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDescriptor {
    pub id: String,
    pub display_name: String,
    pub version: Option<String>,
    pub platform: RuntimePlatform,
    pub availability: RuntimeAvailability,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimePlatform {
    MacosAppleSilicon,
    WindowsDevelopment,
    Any,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeAvailability {
    Available,
    NotInstalled,
    UnsupportedOnHost,
    NotImplemented,
}

/// The first real provider will be a macOS Wine implementation. Keeping this
/// contract independent from Tauri lets us test runtime selection on Windows.
pub trait RuntimeProvider {
    fn descriptor(&self) -> RuntimeDescriptor;
    fn is_supported_on_host(&self) -> bool;
}
