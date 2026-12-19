//! Checksum verification for runtime packages.
//!
//! Verifies SHA-256 checksums of downloaded payloads before extraction.
//! Rejects mismatched, malformed, or truncated payloads.

use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    ChecksumMismatch { expected: String, actual: String },
    InvalidChecksumFormat(String),
    IoError(String),
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChecksumMismatch { expected, actual } => {
                write!(f, "Checksum mismatch: expected {expected}, got {actual}")
            }
            Self::InvalidChecksumFormat(msg) => write!(f, "Invalid checksum format: {msg}"),
            Self::IoError(msg) => write!(f, "I/O error during verification: {msg}"),
        }
    }
}

impl std::error::Error for VerifyError {}

/// Verify a byte slice against an expected SHA-256 hex string.
pub fn verify_sha256(data: &[u8], expected_hex: &str) -> Result<(), VerifyError> {
    let expected = expected_hex.to_ascii_lowercase();
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(VerifyError::InvalidChecksumFormat(format!(
            "Expected 64-character hexadecimal SHA-256, got '{}'",
            expected_hex
        )));
    }

    let mut hasher = Sha256::new();
    hasher.update(data);
    let actual = hex::encode(hasher.finalize());

    if actual != expected {
        return Err(VerifyError::ChecksumMismatch { expected, actual });
    }
    Ok(())
}

/// Verify a file on disk against an expected SHA-256 hex string.
pub fn verify_file_sha256(path: &std::path::Path, expected_hex: &str) -> Result<(), VerifyError> {
    let data = std::fs::read(path).map_err(|e| VerifyError::IoError(e.to_string()))?;
    verify_sha256(&data, expected_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    // SHA-256 of "hello world"
    const HELLO_SHA256: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";

    #[test]
    fn accepts_valid_checksum() {
        let result = verify_sha256(b"hello world", HELLO_SHA256);
        assert!(result.is_ok());
    }

    #[test]
    fn rejects_mismatched_checksum() {
        let wrong = "0000000000000000000000000000000000000000000000000000000000000000";
        let result = verify_sha256(b"hello world", wrong);
        assert!(matches!(result, Err(VerifyError::ChecksumMismatch { .. })));
    }

    #[test]
    fn rejects_invalid_checksum_format() {
        let result = verify_sha256(b"hello world", "not-a-checksum");
        assert!(matches!(result, Err(VerifyError::InvalidChecksumFormat(_))));
    }

    #[test]
    fn rejects_short_checksum() {
        let result = verify_sha256(b"hello world", "abc123");
        assert!(matches!(result, Err(VerifyError::InvalidChecksumFormat(_))));
    }

    #[test]
    fn rejects_truncated_payload() {
        // Truncated "hello world" -> "hello wor"
        let result = verify_sha256(b"hello wor", HELLO_SHA256);
        assert!(matches!(result, Err(VerifyError::ChecksumMismatch { .. })));
    }

    #[test]
    fn accepts_uppercase_hex() {
        let upper = HELLO_SHA256.to_ascii_uppercase();
        let result = verify_sha256(b"hello world", &upper);
        assert!(result.is_ok());
    }

    #[test]
    fn verify_file_accepts_valid() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("payload.bin");
        std::fs::write(&path, b"hello world").unwrap();
        let result = verify_file_sha256(&path, HELLO_SHA256);
        assert!(result.is_ok());
    }

    #[test]
    fn verify_file_rejects_mismatch() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("payload.bin");
        std::fs::write(&path, b"hello world").unwrap();
        let wrong = "0000000000000000000000000000000000000000000000000000000000000000";
        let result = verify_file_sha256(&path, wrong);
        assert!(matches!(result, Err(VerifyError::ChecksumMismatch { .. })));
    }

    #[test]
    fn verify_file_handles_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nonexistent.bin");
        let result = verify_file_sha256(&path, HELLO_SHA256);
        assert!(matches!(result, Err(VerifyError::IoError(_))));
    }
}
