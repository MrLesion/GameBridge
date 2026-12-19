use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostOs { Macos, Windows, Linux, Other(String) }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostArchitecture { Aarch64, X86_64, X86, Other(String) }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostPlatform {
    pub os: HostOs,
    pub architecture: HostArchitecture,
}

impl HostPlatform {
    pub fn current() -> Self {
        let os = match std::env::consts::OS {
            "macos" => HostOs::Macos,
            "windows" => HostOs::Windows,
            "linux" => HostOs::Linux,
            other => HostOs::Other(other.to_string()),
        };
        let architecture = match std::env::consts::ARCH {
            "aarch64" => HostArchitecture::Aarch64,
            "x86_64" => HostArchitecture::X86_64,
            "x86" => HostArchitecture::X86,
            other => HostArchitecture::Other(other.to_string()),
        };
        Self { os, architecture }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeInstallState {
    Available,
    Downloading,
    Verifying,
    Extracting,
    Checking,
    Installed,
    Updating,
    Removing,
    Failed,
    Unhealthy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInstallation {
    pub runtime_id: String,
    pub provider_id: String,
    pub version: String,
    pub install_path: String,
    pub state: RuntimeInstallState,
    pub is_mock: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSelection {
    pub game_id: String,
    pub runtime_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_host_uses_known_platform_values() {
        let host = HostPlatform::current();
        assert!(matches!(host.os, HostOs::Macos | HostOs::Windows | HostOs::Linux | HostOs::Other(_)));
        assert!(!matches!(host.architecture, HostArchitecture::Other(ref value) if value.is_empty()));
    }
}
