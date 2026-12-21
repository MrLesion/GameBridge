use crate::runtime::{
    extract::extract_tar_safe,
    manager::{transition, RuntimeError},
    manifest::RuntimeRelease,
    models::{RuntimeInstallation, RuntimeInstallState},
    verify::verify_file_sha256,
};
use std::path::{Path, PathBuf};

/// Real Wine runtime provider for Apple Silicon macOS.
///
/// Downloads runtime packages from the trusted manifest, verifies checksums,
/// extracts safely, and registers atomically. Health checks verify the expected
/// package layout exists on disk.
pub struct WineProvider {
    /// Application data directory (e.g. `<app_data>`).
    app_data_dir: PathBuf,
}

impl WineProvider {
    pub const PROVIDER_ID: &'static str = "wine";

    pub fn new(app_data_dir: PathBuf) -> Self {
        Self { app_data_dir }
    }

    /// Directory where runtime binaries are stored: `<app_data>/runtimes/`
    fn runtimes_dir(&self) -> PathBuf {
        self.app_data_dir.join("runtimes")
    }

    /// Directory for temporary downloads: `<app_data>/staging/`
    fn staging_dir(&self) -> PathBuf {
        self.app_data_dir.join("staging")
    }

    /// Final install path for a release: `<app_data>/runtimes/<provider_id>/<release_id>/<version>/`
    fn install_path(&self, release: &RuntimeRelease) -> PathBuf {
        self.runtimes_dir()
            .join(&release.provider_id)
            .join(&release.release_id)
            .join(&release.version)
    }

    /// Download a release package to the staging directory and return the local path.
    fn download(&self, release: &RuntimeRelease) -> Result<PathBuf, RuntimeError> {
        let staging = self.staging_dir();
        std::fs::create_dir_all(&staging)
            .map_err(|e| RuntimeError::Provider(format!("Could not create staging directory: {e}")))?;

        let file_name = release
            .download
            .url
            .rsplit('/')
            .next()
            .unwrap_or("runtime.package");
        let dest_path = staging.join(format!("{}-{file_name}", release.release_id));

        let response = ureq::get(&release.download.url)
            .call()
            .map_err(|e| RuntimeError::Provider(format!("Download failed: {e}")))?;

        let mut reader = response.into_reader();
        let mut file = std::fs::File::create(&dest_path)
            .map_err(|e| RuntimeError::Provider(format!("Could not create staging file: {e}")))?;
        std::io::copy(&mut reader, &mut file)
            .map_err(|e| RuntimeError::Provider(format!("Download write failed: {e}")))?;

        Ok(dest_path)
    }

    /// Health check: verify all expected layout entries exist on disk.
    pub fn health_check(&self, install_path: &Path, expected_layout: &[String]) -> Result<(), RuntimeError> {
        for entry in expected_layout {
            let path = install_path.join(entry);
            if !path.exists() {
                return Err(RuntimeError::Provider(format!(
                    "Health check failed: expected entry '{entry}' not found at '{}'",
                    path.display()
                )));
            }
        }
        Ok(())
    }

    /// Detect the installed Wine version by running `wine --version`.
    /// Returns the version string (e.g. "12.0-rc3") or an error.
    ///
    /// This requires the host to be able to execute the Wine binary
    /// (Apple Silicon macOS). On other platforms it returns an error.
    pub fn detect_version(&self, install_path: &Path, expected_layout: &[String]) -> Result<String, RuntimeError> {
        // Find the wine binary from the expected layout.
        let wine_bin = expected_layout
            .iter()
            .find(|entry| {
                let normalized = entry.replace('\\', "/");
                normalized.ends_with("/bin/wine") || normalized == "bin/wine"
            })
            .ok_or_else(|| RuntimeError::Provider("Could not find wine binary in expected layout".into()))?;

        let wine_path = install_path.join(wine_bin);
        if !wine_path.exists() {
            return Err(RuntimeError::Provider(format!(
                "Wine binary not found at '{}'",
                wine_path.display()
            )));
        }

        // Run `wine --version` and capture stdout.
        let output = std::process::Command::new(&wine_path)
            .arg("--version")
            .output()
            .map_err(|e| RuntimeError::Provider(format!("Failed to execute wine --version: {e}")))?;

        if !output.status.success() {
            return Err(RuntimeError::Provider(format!(
                "wine --version exited with status {:?}: {}",
                output.status.code(),
                String::from_utf8_lossy(&output.stderr)
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        // Expected format: "wine-12.0-rc3" or similar.
        let version = stdout
            .trim()
            .strip_prefix("wine-")
            .unwrap_or(stdout.trim())
            .to_string();

        if version.is_empty() {
            return Err(RuntimeError::Provider(
                "Could not parse version from wine --version output".into(),
            ));
        }

        Ok(version)
    }

    /// Check whether any file in the installation is currently locked/in use.
    /// On Windows this attempts to open each file exclusively; on macOS/Linux
    /// this is a best-effort check.
    pub fn is_in_use(&self, install_path: &Path) -> bool {
        if !install_path.exists() {
            return false;
        }
        // Walk the directory and try to open each file for writing.
        // If any file is locked, consider the runtime in use.
        fn check_dir(dir: &Path) -> bool {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        if check_dir(&path) {
                            return true;
                        }
                    } else if path.is_file() {
                        // Try to open for writing — fails if locked.
                        if std::fs::OpenOptions::new().write(true).open(&path).is_err() {
                            return true;
                        }
                    }
                }
            }
            false
        }
        check_dir(install_path)
    }

    /// Install a runtime release: download → verify → extract → health check → atomic register.
    pub fn install(&self, release: &RuntimeRelease) -> Result<RuntimeInstallation, RuntimeError> {
        let host = crate::runtime::models::HostPlatform::current();
        if !release.supports(&host) {
            return Err(RuntimeError::UnsupportedHost(format!(
                "Release '{}' does not support host {:?}",
                release.release_id, host
            )));
        }

        // Download to staging.
        let archive_path = self.download(release)?;

        let result = self.install_from_archive(release, &archive_path);

        // Clean up the downloaded archive regardless of outcome.
        let _ = std::fs::remove_file(&archive_path);

        result
    }

    /// Core install logic: verify → extract → health check → atomic register.
    /// Takes a local archive path (allows testing without network).
    fn install_from_archive(
        &self,
        release: &RuntimeRelease,
        archive_path: &Path,
    ) -> Result<RuntimeInstallation, RuntimeError> {
        // State: Available → Downloading → Verifying
        let mut state = transition(RuntimeInstallState::Available, RuntimeInstallState::Downloading)?;
        state = transition(state, RuntimeInstallState::Verifying)?;

        // Verify checksum
        verify_file_sha256(archive_path, &release.download.sha256)
            .map_err(|e| RuntimeError::Provider(format!("Checksum verification failed: {e}")))?;

        // State: Verifying → Extracting
        state = transition(state, RuntimeInstallState::Extracting)?;

        // Extract to a temporary directory first (atomic registration).
        let final_path = self.install_path(release);
        let temp_path = self
            .runtimes_dir()
            .join(format!(".staging-{}-{}", release.release_id, std::process::id()));

        // Clean up any stale temp directory from a previous failed install.
        if temp_path.exists() {
            let _ = std::fs::remove_dir_all(&temp_path);
        }

        let extract_result = extract_tar_safe(
            archive_path,
            &temp_path,
            &release.download.archive_format,
            &release.expected_layout,
        );

        if let Err(e) = extract_result {
            let _ = std::fs::remove_dir_all(&temp_path);
            state = transition(state, RuntimeInstallState::Failed)?;
            return Err(RuntimeError::Provider(format!("Extraction failed: {e}")));
        }

        // State: Extracting → Checking
        state = transition(state, RuntimeInstallState::Checking)?;

        // Health check on the extracted files.
        if let Err(e) = self.health_check(&temp_path, &release.expected_layout) {
            let _ = std::fs::remove_dir_all(&temp_path);
            state = transition(state, RuntimeInstallState::Failed)?;
            return Err(e);
        }

        // Atomic registration: rename temp directory to final location.
        if final_path.exists() {
            let _ = std::fs::remove_dir_all(&final_path);
        }
        if let Some(parent) = final_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| RuntimeError::Provider(format!("Could not create install parent: {e}")))?;
        }
        std::fs::rename(&temp_path, &final_path)
            .map_err(|e| RuntimeError::Provider(format!("Atomic registration failed: {e}")))?;

        // State: Checking → Installed
        state = transition(state, RuntimeInstallState::Installed)?;

        Ok(RuntimeInstallation {
            runtime_id: format!("{}:{}", release.provider_id, release.release_id),
            provider_id: release.provider_id.clone(),
            version: release.version.clone(),
            install_path: final_path.to_string_lossy().to_string(),
            state,
            is_mock: false,
        })
    }

    /// Remove an installed runtime. Returns error if in use.
    pub fn remove(&self, install_path: &Path) -> Result<(), RuntimeError> {
        if self.is_in_use(install_path) {
            return Err(RuntimeError::Provider(
                "Cannot remove runtime: files are currently in use by another process.".into(),
            ));
        }
        if install_path.exists() {
            std::fs::remove_dir_all(install_path)
                .map_err(|e| RuntimeError::Provider(format!("Could not remove runtime files: {e}")))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::manifest::{DownloadInfo, LicenseInfo, RuntimeManifest, SupportedHost};
    use crate::runtime::models::{HostArchitecture, HostOs};
    use sha2::{Digest, Sha256};
    use tempfile::tempdir;

    fn make_test_release() -> RuntimeRelease {
        RuntimeRelease {
            provider_id: "wine".into(),
            release_id: "wine-test".into(),
            version: "1.0.0".into(),
            display_name: "Wine Test".into(),
            supported_hosts: vec![SupportedHost {
                os: HostOs::Macos,
                architecture: HostArchitecture::Aarch64,
            }],
            download: DownloadInfo {
                url: "https://example.invalid/wine.tar.xz".into(),
                archive_format: "tar.xz".into(),
                sha256: "0".repeat(64),
            },
            expected_layout: vec!["bin/wine".into()],
            license: LicenseInfo {
                spdx_id: "LGPL-2.1-or-later".into(),
                url: "https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html".into(),
                attribution: "Wine contributors".into(),
            },
        }
    }

    /// Create a raw (uncompressed) tar archive in memory.
    fn create_raw_tar(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buffer = Vec::new();
        for (path, data) in entries {
            let mut header = [0u8; 512];
            let path_bytes = path.as_bytes();
            let name_len = path_bytes.len().min(100);
            header[..name_len].copy_from_slice(&path_bytes[..name_len]);
            header[100..108].copy_from_slice(b"0000644\0");
            header[108..116].copy_from_slice(b"0000000\0");
            header[116..124].copy_from_slice(b"0000000\0");
            let size_str = format!("{:011o}\0", data.len());
            header[124..136].copy_from_slice(size_str.as_bytes());
            header[136..148].copy_from_slice(b"00000000000\0");
            header[148..156].copy_from_slice(b"        ");
            header[156] = b'0';
            header[257..263].copy_from_slice(b"ustar\0");
            header[263..265].copy_from_slice(b"00");
            let checksum: u32 = header.iter().map(|&b| b as u32).sum();
            let checksum_str = format!("{:06o}\0 ", checksum);
            header[148..156].copy_from_slice(checksum_str.as_bytes());
            buffer.extend_from_slice(&header);
            buffer.extend_from_slice(data);
            let pad = (512 - (data.len() % 512)) % 512;
            buffer.extend(std::iter::repeat(0u8).take(pad));
        }
        buffer.extend(std::iter::repeat(0u8).take(1024));
        buffer
    }

    /// Write a tar archive to a temp file and return its path and SHA-256.
    fn write_test_archive(dir: &Path, name: &str, entries: &[(&str, &[u8])]) -> (PathBuf, String) {
        let tar_data = create_raw_tar(entries);
        let path = dir.join(name);
        std::fs::write(&path, &tar_data).unwrap();
        let hash = hex::encode(Sha256::digest(&tar_data));
        (path, hash)
    }

    /// Build a release that points to a local test archive.
    fn make_local_release(release_id: &str, version: &str, archive_path: &Path, sha256: &str) -> RuntimeRelease {
        RuntimeRelease {
            provider_id: "wine".into(),
            release_id: release_id.into(),
            version: version.into(),
            display_name: format!("Wine {version}"),
            supported_hosts: vec![SupportedHost {
                os: HostOs::Macos,
                architecture: HostArchitecture::Aarch64,
            }],
            download: DownloadInfo {
                url: "https://example.invalid/local.tar".into(),
                archive_format: "tar".into(),
                sha256: sha256.to_string(),
            },
            expected_layout: vec!["bin/wine".into()],
            license: LicenseInfo {
                spdx_id: "LGPL-2.1-or-later".into(),
                url: "https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html".into(),
                attribution: "Wine contributors".into(),
            },
        }
    }

    #[test]
    fn health_check_passes_when_files_exist() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());
        let install_path = dir.path().join("test-install");
        std::fs::create_dir_all(install_path.join("bin")).unwrap();
        std::fs::write(install_path.join("bin/wine"), b"fake").unwrap();

        let result = provider.health_check(&install_path, &["bin/wine".to_string()]);
        assert!(result.is_ok());
    }

    #[test]
    fn health_check_fails_when_file_missing() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());
        let install_path = dir.path().join("test-install");
        std::fs::create_dir_all(&install_path).unwrap();

        let result = provider.health_check(&install_path, &["bin/wine".to_string()]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Health check failed"));
    }

    #[test]
    fn install_path_uses_versioned_structure() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());
        let release = make_test_release();
        let path = provider.install_path(&release);
        let expected = dir
            .path()
            .join("runtimes")
            .join("wine")
            .join("wine-test")
            .join("1.0.0");
        assert_eq!(path, expected);
    }

    #[test]
    fn rejects_unsupported_host() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());
        let mut release = make_test_release();
        // Only supports macOS/aarch64 — on Windows this should be rejected.
        release.supported_hosts = vec![SupportedHost {
            os: HostOs::Macos,
            architecture: HostArchitecture::Aarch64,
        }];
        let result = provider.install(&release);
        // On Windows host, this should fail with UnsupportedHost.
        // On macOS/aarch64 it would proceed to download (which will fail on network).
        if cfg!(target_os = "windows") {
            assert!(matches!(result, Err(RuntimeError::UnsupportedHost(_))));
        }
    }

    #[test]
    fn detect_version_fails_when_binary_missing() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());
        let install_path = dir.path().join("test-install");
        std::fs::create_dir_all(&install_path).unwrap();

        let result = provider.detect_version(&install_path, &["bin/wine".to_string()]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }

    #[test]
    fn detect_version_fails_when_layout_has_no_wine_binary() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());
        let install_path = dir.path().join("test-install");
        std::fs::create_dir_all(&install_path).unwrap();

        let result = provider.detect_version(&install_path, &["lib/something.so".to_string()]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Could not find wine binary"));
    }

    #[test]
    fn install_from_local_archive_succeeds() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());

        let (archive_path, sha256) = write_test_archive(
            dir.path(),
            "wine-v1.tar",
            &[("bin/wine", b"fake wine v1"), ("bin/wineserver", b"fake server")],
        );
        let release = make_local_release("wine-v1", "1.0.0", &archive_path, &sha256);

        let result = provider.install_from_archive(&release, &archive_path);
        assert!(result.is_ok(), "Install failed: {:?}", result);
        let installation = result.unwrap();
        assert_eq!(installation.state, RuntimeInstallState::Installed);
        assert!(!installation.is_mock);
        assert!(Path::new(&installation.install_path).exists());
    }

    #[test]
    fn side_by_side_install_keeps_both_versions() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());

        // Install version 1.
        let (archive_v1, sha_v1) = write_test_archive(
            dir.path(),
            "wine-v1.tar",
            &[("bin/wine", b"v1")],
        );
        let release_v1 = make_local_release("wine-test", "1.0.0", &archive_v1, &sha_v1);
        provider.install_from_archive(&release_v1, &archive_v1).unwrap();

        // Install version 2.
        let (archive_v2, sha_v2) = write_test_archive(
            dir.path(),
            "wine-v2.tar",
            &[("bin/wine", b"v2")],
        );
        let release_v2 = make_local_release("wine-test", "2.0.0", &archive_v2, &sha_v2);
        provider.install_from_archive(&release_v2, &archive_v2).unwrap();

        // Both version directories should exist.
        let path_v1 = provider.install_path(&release_v1);
        let path_v2 = provider.install_path(&release_v2);
        assert!(path_v1.exists(), "v1 should still exist after v2 install");
        assert!(path_v2.exists(), "v2 should exist");
        assert_ne!(path_v1, path_v2, "versions should have different paths");
    }

    #[test]
    fn failed_checksum_does_not_register_or_leave_files() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());

        let (archive_path, _) = write_test_archive(
            dir.path(),
            "wine-bad.tar",
            &[("bin/wine", b"fake")],
        );
        // Use a wrong checksum.
        let release = make_local_release("wine-bad", "1.0.0", &archive_path, &"0".repeat(64));

        let result = provider.install_from_archive(&release, &archive_path);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Checksum"));

        // The final install path should NOT exist.
        let final_path = provider.install_path(&release);
        assert!(!final_path.exists(), "failed install should not leave files");
    }

    #[test]
    fn failed_extraction_does_not_leave_partial_files() {
        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());

        // Create an archive that does NOT contain the expected layout entry.
        let (archive_path, sha256) = write_test_archive(
            dir.path(),
            "wine-bad-layout.tar",
            &[("bin/other", b"not wine")],
        );
        let mut release = make_local_release("wine-bad-layout", "1.0.0", &archive_path, &sha256);
        release.expected_layout = vec!["bin/wine".into()];

        let result = provider.install_from_archive(&release, &archive_path);
        assert!(result.is_err());

        // The final install path should NOT exist.
        let final_path = provider.install_path(&release);
        assert!(!final_path.exists(), "failed install should not leave files");

        // No staging temp directories should remain.
        let runtimes_dir = dir.path().join("runtimes");
        if runtimes_dir.exists() {
            for entry in std::fs::read_dir(&runtimes_dir).unwrap() {
                let name = entry.unwrap().file_name().to_string_lossy().to_string();
                assert!(
                    !name.starts_with(".staging-"),
                    "staging directory should be cleaned up: {name}"
                );
            }
        }
    }

    /// End-to-end test: download the real Wine package from the manifest,
    /// verify its SHA-256 checksum, extract it, and confirm the expected
    /// layout exists. Downloads ~78 MB — run manually with:
    ///   cargo test -- --ignored e2e_download_and_extract
    #[test]
    #[ignore]
    fn e2e_download_and_extract() {
        let manifest_json = include_str!("../../../runtime-manifest.json");
        let manifest = crate::runtime::manifest::RuntimeManifest::from_json(manifest_json)
            .expect("manifest should be valid");
        let release = manifest
            .runtimes
            .iter()
            .find(|r| r.provider_id == "wine")
            .expect("manifest should contain a wine release");

        let dir = tempdir().unwrap();
        let provider = WineProvider::new(dir.path().to_path_buf());

        // Download to staging.
        let archive_path = provider.download(release).expect("download should succeed");
        assert!(archive_path.exists(), "downloaded archive should exist");

        // Verify checksum.
        crate::runtime::verify::verify_file_sha256(&archive_path, &release.download.sha256)
            .expect("checksum should match");

        // Extract.
        let extract_dest = dir.path().join("extracted");
        crate::runtime::extract::extract_tar_safe(
            &archive_path,
            &extract_dest,
            &release.download.archive_format,
            &release.expected_layout,
        )
        .expect("extraction should succeed");

        // Verify expected layout.
        provider
            .health_check(&extract_dest, &release.expected_layout)
            .expect("health check should pass after extraction");

        // Clean up.
        let _ = std::fs::remove_file(&archive_path);
    }
}
