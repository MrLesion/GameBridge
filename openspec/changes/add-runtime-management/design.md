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


## Licensing and redistribution review (Wine)

Before any Wine release is enabled in the production manifest, the following
requirements must be documented and reviewed:

- **License identification**: Record the exact SPDX identifier of the selected
  Wine distribution and all bundled components (for example `LGPL-2.1-or-later`).
- **Attribution**: Document required attribution notices and where they appear
  in the application (about page, third-party notices file, or runtime metadata).
- **Source offer**: If the license requires a written offer to provide source
  code, document how GameBridge fulfills that obligation (for example, a source
  URL in the runtime manifest or a written offer in the application).
- **Redistribution review**: Confirm that downloading and installing the runtime
  from the upstream release source does not constitute redistribution by
  GameBridge, or document the terms under which redistribution is permitted.
- **Trademark**: Review trademark usage guidelines for the Wine project name
  and logo in GameBridge branding and documentation.
- **Bundled components**: If the Wine distribution bundles additional libraries
  (for example, Mono, Gecko, or graphics libraries), review each component's
  license and attribution requirements separately.

No production Wine release metadata is added to the manifest until all of the
above reviews are complete and recorded.

## Runtime storage and manifest maintenance

### Storage paths

- **Runtime binaries**: Stored under the application data directory in
  provider/version-specific folders, for example
  `<app_data>/runtimes/<provider_id>/<release_id>/<version>/`.
- **Temporary downloads**: Stored in a dedicated staging directory
  `<app_data>/staging/` and cleaned up after successful installation or
  safely removed on failure.
- **Database**: Installed-runtime records and per-game runtime selections
  are stored in `<app_data>/games.sqlite3`.

### Manifest maintenance

The runtime manifest is a version-controlled JSON file stored alongside the
application source. It contains:

- Stable provider/release IDs (`providerId:releaseId`)
- Human-readable version strings
- Supported host OS/architecture pairs
- HTTPS download URLs with archive format and SHA-256 checksum
- Expected package layout entries
- SPDX license identifier, license URL, and attribution text

### Adding a new approved release

To add a new runtime release to the manifest:

1. Verify the distribution's Apple Silicon support and package layout.
2. Complete the licensing and redistribution review (see the licensing
   section above).
3. Download the release archive and compute its SHA-256 checksum.
4. Inspect the archive layout and record expected entries.
5. Add the release entry to the manifest JSON with all required fields.
6. Run manifest validation tests to ensure the entry is well-formed.

### Runtime binaries vs. per-game prefixes

Runtime binaries are **shared** across games: multiple games can select the
same installed runtime, and they will use the same runtime installation on
disk. However, per-game mutable environments (Wine prefixes) remain
**isolated** by default — each game gets its own prefix directory. Runtime
binaries must never contain or own prefix data.

## Testing status

### Completed on Windows (development host)

- Manifest schema validation and parsing (including malformed/unknown fields)
- Host compatibility evaluation (OS and architecture matching)
- Runtime lifecycle state machine and error types
- SHA-256 checksum verification (valid, invalid, truncated payloads)
- Safe archive extraction with path traversal and layout mismatch defenses
- SQLite persistence for installed runtimes and per-game selections
- Runtime selection persistence without modifying unrelated game data
- Failed install/update safety (no partial registrations)
- Mock provider lifecycle (success and failure paths)
- Runtime management UI (inventory, install/remove actions, per-game selection)
- Simulated provider labeling in the UI

### Outstanding — requires Apple Silicon macOS

The following tasks (section 4) cannot be completed on a Windows development
host and must be tested on Apple Silicon macOS hardware:

- **4.1**: Verify the selected Wine distribution's Apple Silicon support and
  package layout.
- **4.2**: Complete license and redistribution review for the exact release.
- **4.3**: Add approved Wine release metadata and checksum to the production
  manifest.
- **4.4**: Implement actual download, checksum verification, safe extraction,
  and atomic registration.
- **4.5**: Implement Wine provider health checks and version detection.
- **4.6**: Test update side-by-side and rollback behavior on Apple Silicon.
- **4.7**: Test removal, in-use protection, stale registration recovery, and
  filesystem permissions.

These tasks remain pending and must be completed before the change can be
marked fully complete.

## Implemented portable contracts (foundation)

The Rust runtime module now defines the version-1 manifest contract and rejects unknown fields. A stable runtime identity is the pair `providerId:releaseId`; `version` is the human/upstream version and is not used as a unique key. Provider IDs identify an implementation family (for example `wine` or `mock`), while release IDs identify an immutable catalog entry.

A manifest release must include supported host OS/architecture pairs, an HTTPS archive URL, a 64-character hexadecimal SHA-256, expected package-layout entries, and SPDX/license attribution metadata. No production Wine release is included until the exact distribution and its bundled components have passed licensing and package-layout review.

The lifecycle state machine and mock provider are platform-independent and can be unit-tested on Windows. The mock provider returns `isMock: true` and a synthetic path; it does not download, extract, or execute anything.
