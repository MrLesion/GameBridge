//! Portable runtime contracts and lifecycle logic. No platform-specific runtime
//! binaries are downloaded, extracted, or executed by this module yet.

pub mod extract;
pub mod manager;
pub mod manifest;
pub mod models;
pub mod providers;
pub mod verify;

use models::HostPlatform;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDescriptor {
    pub id: String,
    pub display_name: String,
    pub version: Option<String>,
    pub platform: RuntimePlatform,
    pub availability: RuntimeAvailability,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimePlatform { MacosAppleSilicon, WindowsDevelopment, Any }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeAvailability { Available, NotInstalled, UnsupportedOnHost, NotImplemented }

pub fn current_host() -> HostPlatform { HostPlatform::current() }
