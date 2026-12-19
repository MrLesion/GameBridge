use super::models::{HostArchitecture, HostOs, HostPlatform};
use serde::{Deserialize, Serialize};

pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeManifest {
    pub schema_version: u32,
    pub runtimes: Vec<RuntimeRelease>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeRelease {
    pub provider_id: String,
    pub release_id: String,
    pub version: String,
    pub display_name: String,
    pub supported_hosts: Vec<SupportedHost>,
    pub download: DownloadInfo,
    pub expected_layout: Vec<String>,
    pub license: LicenseInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SupportedHost {
    pub os: HostOs,
    pub architecture: HostArchitecture,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DownloadInfo {
    pub url: String,
    pub archive_format: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LicenseInfo {
    pub spdx_id: String,
    pub url: String,
    pub attribution: String,
}

impl RuntimeManifest {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let manifest: Self = serde_json::from_str(json)
            .map_err(|error| format!("Runtime manifest is invalid: {error}"))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != MANIFEST_SCHEMA_VERSION {
            return Err(format!("Unsupported runtime manifest schema version: {}", self.schema_version));
        }
        if self.runtimes.is_empty() {
            return Err("Runtime manifest must contain at least one release.".into());
        }
        let mut ids = std::collections::HashSet::new();
        for release in &self.runtimes {
            for (field, value) in [
                ("providerId", release.provider_id.as_str()),
                ("releaseId", release.release_id.as_str()),
                ("version", release.version.as_str()),
                ("displayName", release.display_name.as_str()),
                ("download.url", release.download.url.as_str()),
                ("download.archiveFormat", release.download.archive_format.as_str()),
                ("license.spdxId", release.license.spdx_id.as_str()),
                ("license.url", release.license.url.as_str()),
                ("license.attribution", release.license.attribution.as_str()),
            ] {
                if value.trim().is_empty() {
                    return Err(format!("Runtime release '{}' has an empty {field}.", release.release_id));
                }
            }
            if !release.download.url.starts_with("https://") {
                return Err(format!("Runtime release '{}' must use an HTTPS download URL.", release.release_id));
            }
            if release.download.sha256.len() != 64 || !release.download.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(format!("Runtime release '{}' has an invalid SHA-256 checksum.", release.release_id));
            }
            if release.supported_hosts.is_empty() {
                return Err(format!("Runtime release '{}' must declare at least one supported host.", release.release_id));
            }
            if release.expected_layout.is_empty() || release.expected_layout.iter().any(|entry| entry.trim().is_empty()) {
                return Err(format!("Runtime release '{}' must declare its expected package layout.", release.release_id));
            }
            let stable_id = format!("{}:{}", release.provider_id, release.release_id);
            if !ids.insert(stable_id.clone()) {
                return Err(format!("Duplicate runtime release identifier: {stable_id}"));
            }
        }
        Ok(())
    }
}

impl RuntimeRelease {
    pub fn supports(&self, host: &HostPlatform) -> bool {
        self.supported_hosts.iter().any(|supported| {
            supported.os == host.os && supported.architecture == host.architecture
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"{
      "schemaVersion":1,"runtimes":[{
        "providerId":"wine","releaseId":"wine-test-1","version":"1.0.0","displayName":"Wine test build",
        "supportedHosts":[{"os":"macos","architecture":"aarch64"}],
        "download":{"url":"https://example.invalid/wine.tar.xz","archiveFormat":"tar.xz","sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
        "expectedLayout":["bin/wine"],
        "license":{"spdxId":"LGPL-2.1-or-later","url":"https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html","attribution":"Wine contributors"}
      }]
    }"#;

    #[test]
    fn accepts_valid_versioned_manifest() { assert_eq!(RuntimeManifest::from_json(VALID).unwrap().runtimes.len(), 1); }

    #[test]
    fn rejects_unknown_fields() {
        let json = VALID.replace("\"schemaVersion\":1", "\"schemaVersion\":1,\"unexpected\":true");
        assert!(RuntimeManifest::from_json(&json).unwrap_err().contains("unknown field"));
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let json = VALID.replace("\"schemaVersion\":1", "\"schemaVersion\":99");
        assert!(RuntimeManifest::from_json(&json).unwrap_err().contains("Unsupported runtime manifest schema"));
    }

    #[test]
    fn rejects_invalid_checksum_and_non_https_url() {
        let checksum = VALID.replace(&"a".repeat(64), "not-a-checksum");
        assert!(RuntimeManifest::from_json(&checksum).unwrap_err().contains("invalid SHA-256"));
        let url = VALID.replace("https://example.invalid", "http://example.invalid");
        assert!(RuntimeManifest::from_json(&url).unwrap_err().contains("HTTPS"));
    }

    #[test]
    fn evaluates_host_compatibility_exactly() {
        let manifest = RuntimeManifest::from_json(VALID).unwrap();
        let release = &manifest.runtimes[0];
        let host = HostPlatform { os: HostOs::Macos, architecture: HostArchitecture::Aarch64 };
        assert!(release.supports(&host));
        let wrong_host = HostPlatform { os: HostOs::Windows, architecture: HostArchitecture::Aarch64 };
        assert!(!release.supports(&wrong_host));
    }
}
