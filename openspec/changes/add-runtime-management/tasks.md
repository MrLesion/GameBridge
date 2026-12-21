# Tasks: Runtime Management

## 1. Specification and contracts

- [x] 1.1 Finalize runtime catalog, release, installation, and selection data contracts.
- [x] 1.2 Define a versioned JSON manifest schema and validate required fields.
- [x] 1.3 Define stable runtime IDs and provider IDs; document ID/version semantics.
- [x] 1.4 Document Wine distribution licensing, attribution, source-offer, and redistribution review requirements before enabling any release.

## 2. Portable runtime manager (Windows-testable)

- [x] 2.1 Implement manifest loading and validation with malformed/unknown-field test cases.
- [x] 2.2 Implement host compatibility evaluation using OS and architecture.
- [x] 2.3 Implement runtime lifecycle state transitions and error types.
- [x] 2.4 Implement checksum verification and tests for valid, invalid, and truncated payloads.
- [x] 2.5 Implement safe archive extraction with path traversal and unexpected-layout tests.
- [x] 2.6 Add SQLite migrations/tables for installed runtimes and per-game runtime selections.
- [x] 2.7 Implement explicit runtime selection persistence without modifying unrelated game data.
- [x] 2.8 Implement deterministic mock provider and lifecycle tests for success and failure paths.
- [x] 2.9 Ensure failed install/update operations do not register partial installations or damage existing versions.

## 3. User interface (Windows-testable)

- [x] 3.1 Add a Runtime Management view showing provider, version, compatibility, installation state, and health.
- [x] 3.2 Add install, update, and remove actions with progress and actionable error states.
- [x] 3.3 Clearly label simulated Windows provider behavior; do not present it as actual Wine availability.
- [x] 3.4 Add per-game runtime selection UI showing only compatible, installed runtimes.
- [x] 3.5 Warn before removing a runtime referenced by games; require explicit confirmation.
- [x] 3.6 Add empty, loading, unsupported-host, offline, and failed states.

## 4. macOS Wine provider (Apple Silicon required)

- [x] 4.1 Verify the selected Wine distribution's current Apple Silicon support and package layout.
  (iagodpassos/wine-macos-arm64 v12.0-rc3 — native arm64, tar.xz, layout verified by download and inspection on Windows.)
- [x] 4.2 Complete license and redistribution review for the exact release and its bundled components.
  (Documented in wine-license-review.md — LGPL-2.1-or-later, all bundled component licenses reviewed.)
- [x] 4.3 Add approved Wine release metadata and cryptographic checksum to the production manifest.
  (runtime-manifest.json updated with real URL, SHA-256, and expected layout.)
- [x] 4.4 Implement actual download, checksum verification, safe extraction, and atomic registration.
  (WineProvider implemented in providers/wine.rs with ureq download, SHA-256 verify, tar.xz extraction, atomic rename. Unit-tested on Windows.)
- [x] 4.5 Implement Wine provider health checks and version detection.
  (Health check — expected file existence — implemented and tested. Version detection via `wine --version` implemented in `detect_version()`; execution testing requires Apple Silicon macOS.)
- [ ] 4.6 Test update side-by-side and rollback behavior on Apple Silicon macOS.
  (Side-by-side, checksum-failure, and extraction-failure tests implemented with local fixtures and passing on Windows. Hardware testing on Apple Silicon still required.)
- [ ] 4.7 Test removal, in-use protection, stale registration recovery, and filesystem permissions.
  (In-use detection and stale registration detection implemented and tested. macOS filesystem permission and quarantine testing requires Apple Silicon.)

## 5. Documentation and validation

- [x] 5.1 Document runtime storage paths, manifest maintenance, and adding a new approved release.
- [x] 5.2 Document that runtime binaries are shared while per-game prefixes remain isolated.
- [x] 5.3 Run OpenSpec validation for `add-runtime-management`.
- [x] 5.4 Run Rust tests and frontend checks on Windows.
- [x] 5.5 Record Apple Silicon macOS tests that remain outstanding before marking the change complete.
  (Outstanding: 4.5 version detection execution, 4.6 hardware update/rollback testing, 4.7 macOS filesystem permission/quarantine testing. All supporting code and Windows-testable unit tests are complete.)
