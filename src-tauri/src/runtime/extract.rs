//! Safe archive extraction with path traversal protection.
//!
//! Extracts tar archives (optionally gzip-compressed) into a destination
//! directory while rejecting entries that would escape the destination:
//! absolute paths, `..` components, or paths that resolve outside the target.

use std::path::{Component, Path, PathBuf};

#[derive(Debug)]
pub enum ExtractError {
    PathTraversal(String),
    AbsolutePath(String),
    IoError(String),
    UnsupportedFormat(String),
    LayoutMismatch(String),
}

impl std::fmt::Display for ExtractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PathTraversal(entry) => {
                write!(f, "Archive entry contains path traversal: '{entry}'")
            }
            Self::AbsolutePath(entry) => {
                write!(f, "Archive entry is an absolute path: '{entry}'")
            }
            Self::IoError(msg) => write!(f, "I/O error during extraction: {msg}"),
            Self::UnsupportedFormat(msg) => write!(f, "Unsupported archive format: {msg}"),
            Self::LayoutMismatch(msg) => write!(f, "Archive layout mismatch: {msg}"),
        }
    }
}

impl std::error::Error for ExtractError {}

/// Check if a path is safe for extraction (no traversal, no absolute paths).
fn is_safe_relative_path(path: &Path) -> Result<(), ExtractError> {
    let path_str = path.to_string_lossy();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                return Err(ExtractError::PathTraversal(path_str.to_string()));
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(ExtractError::AbsolutePath(path_str.to_string()));
            }
            Component::Normal(_) | Component::CurDir => {}
        }
    }
    Ok(())
}

/// Resolve an archive entry path against a destination, ensuring it stays inside.
/// The component-level check in `is_safe_relative_path` already rejects
/// `..` and absolute paths, so joining with the destination is safe.
fn resolve_entry_path(dest: &Path, entry_path: &Path) -> Result<PathBuf, ExtractError> {
    is_safe_relative_path(entry_path)?;
    Ok(dest.join(entry_path))
}

/// Extract a tar archive (optionally gzip- or xz-compressed) safely into `dest`.
///
/// `archive_format` should be one of: "tar", "tar.gz", "tgz", "tar.xz", "txz".
/// `expected_layout` optionally lists required relative paths that must exist
/// after extraction.
pub fn extract_tar_safe(
    archive_path: &Path,
    dest: &Path,
    archive_format: &str,
    expected_layout: &[String],
) -> Result<(), ExtractError> {
    std::fs::create_dir_all(dest)
        .map_err(|e| ExtractError::IoError(e.to_string()))?;

    let file = std::fs::File::open(archive_path)
        .map_err(|e| ExtractError::IoError(e.to_string()))?;

    let format = archive_format.to_ascii_lowercase();
    match format.as_str() {
        "tar" => extract_tar_reader(file, dest, expected_layout),
        "tar.gz" | "tgz" | "tar.gzip" => {
            let decoder = flate2::read::GzDecoder::new(file);
            extract_tar_reader(decoder, dest, expected_layout)
        }
        "tar.xz" | "txz" | "tar.lzma" => {
            let decoder = xz2::read::XzDecoder::new(file);
            extract_tar_reader(decoder, dest, expected_layout)
        }
        other => Err(ExtractError::UnsupportedFormat(format!(
            "Format '{other}' is not supported. Supported: tar, tar.gz, tgz, tar.xz, txz"
        ))),
    }
}

fn extract_tar_reader<R: std::io::Read>(
    reader: R,
    dest: &Path,
    expected_layout: &[String],
) -> Result<(), ExtractError> {
    let mut archive = tar::Archive::new(reader);
    let entries = archive
        .entries()
        .map_err(|e| ExtractError::IoError(e.to_string()))?;

    for entry_result in entries {
        let mut entry = entry_result.map_err(|e| ExtractError::IoError(e.to_string()))?;
        let entry_path = entry
            .path()
            .map_err(|e| ExtractError::IoError(e.to_string()))?
            .to_path_buf();

        let target = resolve_entry_path(dest, &entry_path)?;

        if entry.header().entry_type().is_dir() {
            std::fs::create_dir_all(&target)
                .map_err(|e| ExtractError::IoError(e.to_string()))?;
        } else if entry.header().entry_type().is_file() {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| ExtractError::IoError(e.to_string()))?;
            }
            entry
                .unpack(&target)
                .map_err(|e| ExtractError::IoError(e.to_string()))?;
        }
        // Skip symlinks, hardlinks, and other special entries for safety.
    }

    // Verify expected layout entries exist.
    for expected in expected_layout {
        let expected_path = dest.join(expected);
        if !expected_path.exists() {
            return Err(ExtractError::LayoutMismatch(format!(
                "Expected entry '{expected}' not found after extraction"
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Manually craft a tar archive, bypassing the tar crate's path validation
    /// so we can test malicious entries.
    fn create_raw_tar(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buffer = Vec::new();
        for (path, data) in entries {
            let mut header = [0u8; 512];
            // Name field (100 bytes)
            let path_bytes = path.as_bytes();
            let name_len = path_bytes.len().min(100);
            header[..name_len].copy_from_slice(&path_bytes[..name_len]);
            // Mode (8 bytes) - set to 0644
            header[100..108].copy_from_slice(b"0000644\0");
            // UID/GID (8 bytes each)
            header[108..116].copy_from_slice(b"0000000\0");
            header[116..124].copy_from_slice(b"0000000\0");
            // Size (12 bytes, octal)
            let size_str = format!("{:011o}\0", data.len());
            header[124..136].copy_from_slice(size_str.as_bytes());
            // Mtime (12 bytes)
            header[136..148].copy_from_slice(b"00000000000\0");
            // Checksum (8 bytes) - compute later
            header[148..156].copy_from_slice(b"        ");
            // Type flag (1 byte) - '0' for regular file
            header[156] = b'0';
            // Magic (6 bytes + 2 null)
            header[257..263].copy_from_slice(b"ustar\0");
            header[263..265].copy_from_slice(b"00");
            // Compute checksum
            let checksum: u32 = header.iter().map(|&b| b as u32).sum();
            let checksum_str = format!("{:06o}\0 ", checksum);
            header[148..156].copy_from_slice(checksum_str.as_bytes());

            buffer.extend_from_slice(&header);
            buffer.extend_from_slice(data);
            // Pad to 512-byte boundary
            let pad = (512 - (data.len() % 512)) % 512;
            buffer.extend(std::iter::repeat(0u8).take(pad));
        }
        // End-of-archive marker: two 512-byte zero blocks
        buffer.extend(std::iter::repeat(0u8).take(1024));
        buffer
    }

    #[test]
    fn extracts_valid_tar() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let archive_path = dir.path().join("test.tar");

        let tar_data = create_raw_tar(&[
            ("bin/wine", b"fake wine binary"),
            ("lib/libwine.so", b"fake lib"),
        ]);
        std::fs::write(&archive_path, &tar_data).unwrap();

        let result = extract_tar_safe(&archive_path, &dest, "tar", &["bin/wine".to_string()]);
        assert!(result.is_ok(), "Extraction failed: {:?}", result);
        assert!(dest.join("bin/wine").exists());
        assert!(dest.join("lib/libwine.so").exists());
    }

    #[test]
    fn rejects_path_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let archive_path = dir.path().join("evil.tar");

        let tar_data = create_raw_tar(&[("../../../etc/passwd", b"evil")]);
        std::fs::write(&archive_path, &tar_data).unwrap();

        let result = extract_tar_safe(&archive_path, &dest, "tar", &[]);
        assert!(matches!(result, Err(ExtractError::PathTraversal(_))), "Got: {:?}", result);
    }

    #[test]
    fn rejects_absolute_path() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let archive_path = dir.path().join("evil.tar");

        let tar_data = create_raw_tar(&[("/etc/passwd", b"evil")]);
        std::fs::write(&archive_path, &tar_data).unwrap();

        let result = extract_tar_safe(&archive_path, &dest, "tar", &[]);
        assert!(matches!(result, Err(ExtractError::AbsolutePath(_))), "Got: {:?}", result);
    }

    #[test]
    fn rejects_layout_mismatch() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let archive_path = dir.path().join("test.tar");

        let tar_data = create_raw_tar(&[("bin/wine", b"fake")]);
        std::fs::write(&archive_path, &tar_data).unwrap();

        let result = extract_tar_safe(
            &archive_path,
            &dest,
            "tar",
            &["bin/wine".to_string(), "lib/missing.so".to_string()],
        );
        assert!(matches!(result, Err(ExtractError::LayoutMismatch(_))), "Got: {:?}", result);
    }

    #[test]
    fn rejects_unsupported_format() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let archive_path = dir.path().join("test.zip");
        std::fs::write(&archive_path, b"not a tar").unwrap();

        let result = extract_tar_safe(&archive_path, &dest, "zip", &[]);
        assert!(matches!(result, Err(ExtractError::UnsupportedFormat(_))));
    }

    #[test]
    fn is_safe_relative_path_accepts_normal_paths() {
        assert!(is_safe_relative_path(Path::new("bin/wine")).is_ok());
        assert!(is_safe_relative_path(Path::new("lib/libwine.so")).is_ok());
        assert!(is_safe_relative_path(Path::new("./config/file")).is_ok());
    }

    #[test]
    fn is_safe_relative_path_rejects_traversal() {
        assert!(is_safe_relative_path(Path::new("../evil")).is_err());
        assert!(is_safe_relative_path(Path::new("bin/../../evil")).is_err());
        assert!(is_safe_relative_path(Path::new("..")).is_err());
    }

    #[test]
    fn is_safe_relative_path_rejects_absolute() {
        assert!(is_safe_relative_path(Path::new("/etc/passwd")).is_err());
    }

    #[test]
    fn extracts_tar_xz() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let tar_path = dir.path().join("test.tar");
        let xz_path = dir.path().join("test.tar.xz");

        // Create a plain tar archive first.
        let tar_data = create_raw_tar(&[("bin/wine", b"fake wine binary")]);
        std::fs::write(&tar_path, &tar_data).unwrap();

        // Compress it with xz.
        let tar_file = std::fs::File::open(&tar_path).unwrap();
        let xz_file = std::fs::File::create(&xz_path).unwrap();
        let mut encoder = xz2::write::XzEncoder::new(xz_file, 6);
        std::io::copy(&mut { tar_file }, &mut encoder).unwrap();
        encoder.finish().unwrap();

        let result = extract_tar_safe(&xz_path, &dest, "tar.xz", &["bin/wine".to_string()]);
        assert!(result.is_ok(), "Extraction failed: {:?}", result);
        assert!(dest.join("bin/wine").exists());
    }

    #[test]
    fn extracts_txz_alias() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("extracted");
        let tar_path = dir.path().join("test.tar");
        let xz_path = dir.path().join("test.txz");

        let tar_data = create_raw_tar(&[("bin/wine", b"fake")]);
        std::fs::write(&tar_path, &tar_data).unwrap();

        let tar_file = std::fs::File::open(&tar_path).unwrap();
        let xz_file = std::fs::File::create(&xz_path).unwrap();
        let mut encoder = xz2::write::XzEncoder::new(xz_file, 6);
        std::io::copy(&mut { tar_file }, &mut encoder).unwrap();
        encoder.finish().unwrap();

        let result = extract_tar_safe(&xz_path, &dest, "txz", &["bin/wine".to_string()]);
        assert!(result.is_ok(), "Extraction failed: {:?}", result);
    }
}
