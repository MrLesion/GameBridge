# Design: Runtime Management

## Overview

Runtime management is a portable orchestration layer with platform-specific runtime providers. The UI talks to Rust commands; commands delegate to a runtime catalog/manager; provider implementations own host-specific installation and inspection. The first real provider is Wine for Apple Silicon macOS. Windows uses a deterministic mock provider for development and tests only.

## Core concepts

- **Runtime product**: a provider/distribution such as an approved Wine build.
- **Runtime release**: an immutable version with architecture/OS constraints, download metadata, checksum, license metadata, and source attribution.
- **Runtime installation**: a verified copy installed in GameBridge's application data runtime directory.
- **Runtime selection**: an explicit association between a game and an installed runtime. This change defines and persists selection but does not launch games.
- **Game prefix**: a per-game mutable Wine environment. Prefix creation and management are deliberately outside this change; runtime binaries must not contain or own prefixes.

## Lifecycle

1. **Catalog** — list only releases from the maintained manifest. Do not scrape arbitrary release pages at runtime.
2. **Compatibility check** — compare host OS/architecture and provider requirements. Unsupported releases are visible as unsupported or omitted according to UI design, but never offered for installation.
3. **Download** — download to a temporary staging directory. Enforce HTTPS and reasonable size limits.
4. **Verify** — validate the manifest's cryptographic checksum before extraction. Reject checksum mismatch, truncated downloads, path traversal entries, and unexpected archive layouts.
5. **Install** — extract into a versioned, isolated directory. Write installation metadata only after verification and a successful provider health check. Use atomic rename where supported.
6. **Update** — install the new version side-by-side, verify it, then let the user choose whether to make it the default for newly imported games. Never silently rewrite existing game selections.
7. **Remove** — refuse removal when an installation is in use by an active process; warn when games reference it. Require confirmation and preserve game records/prefixes. Removing a runtime must not delete user game files or prefixes.
8. **Repair/status** — inspect expected files and provider version. Mark missing/corrupt installations as unhealthy; do not silently repair or redownload without user action.

## Storage

- Store the runtime catalog as version-controlled JSON manifest data. The manifest contains stable provider/release IDs, version, platform/architecture constraints, download URL, archive format, checksum algorithm/value, expected executable/layout, license identifier, upstream project URL, and attribution/notice references.
- Store installed-runtime records and per-game runtime selections in the application data SQLite database, using migrations. Do not store absolute paths in the source-controlled manifest.
- Store runtime files under the application data directory in provider/version-specific folders. Keep temporary downloads in a dedicated staging directory and clean abandoned staging data safely.
- Do not persist secrets; this feature has no account requirement.

## Security and integrity

- Accept package URLs only from the trusted manifest. Require HTTPS.
- Verify checksums before extraction and reject archive entries that escape the destination directory.
- Do not execute downloaded binaries until verification and installation complete.
- Avoid overwriting an existing verified installation. Install into a new versioned directory.
- Treat provider output and runtime metadata as untrusted input. Avoid shell interpolation; invoke executables using argument arrays in later execution work.
- Record enough error detail for diagnostics without exposing sensitive local paths unnecessarily.

## Platform boundary

### Windows development host
- Provide a mock catalog/provider with deterministic fixture releases and simulated lifecycle outcomes.
- Tests may exercise validation, manifest parsing, selection persistence, state transitions, and error handling.
- The mock must be clearly labelled as simulated and must not download or execute Wine or claim that Windows game execution is supported.

### Apple Silicon macOS
- Implement actual host detection and Wine package installation/verification/removal.
- Confirm arm64 host and supported macOS version before offering a release.
- Test real upstream package layout and license/redistribution terms before enabling a release in the production manifest.
- Native macOS packaging, filesystem permissions, quarantine behavior, and runtime health checks require Apple Silicon hardware.

## Failure behavior

- Network failure, checksum mismatch, unsupported archive, insufficient disk space, extraction failure, or provider health-check failure leaves no partially registered installation.
- A failed update preserves the previously installed version and game selections.
- A failed uninstall leaves the record intact and reports the failure.
- If an installed runtime disappears from disk, mark it unhealthy and allow the user to remove its stale registration or reinstall it.
- If a selected runtime is removed, affected games become unconfigured and cannot be launched until the user selects another installed runtime (launch behavior is specified in a later change).

## Testing

- Windows: manifest schema and parsing, compatibility rules, state transitions, checksum verification, archive traversal defenses, mock lifecycle, SQLite persistence, selection stability, failure rollback.
- Apple Silicon macOS: actual Wine release download, checksum, extraction, provider health check, update side-by-side behavior, removal, filesystem permissions, and recovery after interrupted operations.


## Implemented portable contracts (foundation)

The Rust runtime module now defines the version-1 manifest contract and rejects unknown fields. A stable runtime identity is the pair `providerId:releaseId`; `version` is the human/upstream version and is not used as a unique key. Provider IDs identify an implementation family (for example `wine` or `mock`), while release IDs identify an immutable catalog entry.

A manifest release must include supported host OS/architecture pairs, an HTTPS archive URL, a 64-character hexadecimal SHA-256, expected package-layout entries, and SPDX/license attribution metadata. No production Wine release is included until the exact distribution and its bundled components have passed licensing and package-layout review.

The lifecycle state machine and mock provider are platform-independent and can be unit-tested on Windows. The mock provider returns `isMock: true` and a synthetic path; it does not download, extract, or execute anything.
