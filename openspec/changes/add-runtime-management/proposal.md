# Add Runtime Management

## Why

GameBridge currently has a portable runtime-provider abstraction, but users cannot discover, install, update, select, or remove compatibility runtimes. Runtime management is the next foundation required before GameBridge can launch Windows games on Apple Silicon macOS.

## What Changes

- Add a user-facing runtime inventory with provider, version, host support, installation state, and health/status information.
- Define a controlled lifecycle for supported runtime packages: discover, install, verify, update, select, and uninstall.
- Introduce a Wine runtime provider on Apple Silicon macOS as the first executable compatibility runtime.
- Keep runtime package metadata, source URLs, supported host constraints, versions, and cryptographic checksums in a maintained manifest.
- Keep runtime binaries separate from per-game Wine prefixes. A runtime may be shared by multiple games; prefixes remain isolated per game by default.
- Provide Windows development/test doubles that exercise inventory and lifecycle UI without downloading or executing macOS runtimes.

## Non-goals

- Launching Windows games or creating/managing per-game prefixes in this change.
- Installing or configuring DXMT, DXVK, VKD3D-Proton, MoltenVK, D3DMetal, or other graphics components.
- Bundling Wine or other third-party runtime binaries in the application installer.
- Supporting Intel Macs, Windows game execution, virtual machines, cloud gaming, or paid runtime products.
- Automatically changing a game's selected runtime without user consent.

## Compatibility and Licensing

Wine distributions and their included libraries retain their own licenses. GameBridge must record the selected distribution's license and attribution information, provide required notices/source offers where applicable, and verify redistribution terms before downloading or redistributing packages. GameBridge will download approved runtime packages from configured upstream release sources; it will not mirror or bundle them as part of this change.

## Impact

- Adds a runtime-management capability and user-visible runtime inventory.
- Extends the runtime-provider and platform boundaries.
- Adds runtime manifest and installation metadata storage.
- Requires Windows tests for portable lifecycle logic and Apple Silicon macOS tests for actual Wine installation, verification, and removal.
