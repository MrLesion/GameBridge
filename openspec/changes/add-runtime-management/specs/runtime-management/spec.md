# Runtime Management Specification

## Purpose

Define how users discover, install, inspect, select, update, and remove compatibility runtimes without conflating runtime binaries with per-game environments.

## ADDED Requirements

### Requirement: Show available runtime releases

The application SHALL present runtime releases from a maintained, validated catalog and SHALL show provider, version, supported host, installation state, and compatibility status.

#### Scenario: Compatible release is available
- **WHEN** the current host satisfies a release's operating system and architecture requirements
- **THEN** the release is shown as available for installation
- **AND** its provider, version, and license information are discoverable

#### Scenario: Release is incompatible with the host
- **WHEN** the current host does not satisfy a release's requirements
- **THEN** the release is marked unsupported or is not offered for installation
- **AND** the application does not attempt installation

### Requirement: Install runtimes safely

The application SHALL verify runtime packages before registering them as installed.

#### Scenario: Runtime installation succeeds
- **WHEN** a user installs a compatible catalog release and download, checksum verification, extraction, and provider health checks succeed
- **THEN** the runtime is registered as installed
- **AND** the installed version is shown in the runtime inventory

#### Scenario: Runtime package verification fails
- **WHEN** a download is incomplete, its checksum does not match, or its archive is unsafe or invalid
- **THEN** the package is rejected
- **AND** no partial runtime is registered as installed

#### Scenario: Installation fails
- **WHEN** download, extraction, disk-space, permission, or health-check failure prevents installation
- **THEN** the application reports an actionable error
- **AND** existing verified runtime installations remain unchanged

### Requirement: Keep runtime installations versioned

The application SHALL install runtime releases side-by-side and SHALL NOT overwrite a verified version during an update.

#### Scenario: Update is available
- **WHEN** a newer compatible release exists
- **THEN** the user can install it alongside the currently installed version
- **AND** existing game runtime selections remain unchanged until explicitly changed

#### Scenario: Update fails
- **WHEN** a new version fails to install or verify
- **THEN** the previous verified version remains available

### Requirement: Separate runtime binaries from game environments

The application SHALL manage runtime binaries separately from per-game mutable environments.

#### Scenario: Multiple games use one runtime
- **WHEN** multiple games select the same installed runtime
- **THEN** they may share the runtime installation
- **AND** their mutable game environments remain isolated by default

### Requirement: Select an installed runtime for a game

The application SHALL allow a user to select only a runtime that is installed and compatible with the current host.

#### Scenario: User selects a runtime
- **WHEN** a user selects an installed compatible runtime for a game
- **THEN** the selection is persisted for that game
- **AND** other games' selections are not changed

#### Scenario: No compatible runtime is installed
- **WHEN** a game has no compatible installed runtime available
- **THEN** the game is shown as unconfigured for runtime selection
- **AND** the application does not imply that the game can be launched

### Requirement: Remove runtimes without deleting game data

The application SHALL protect active runtime usage and user game data during removal.

#### Scenario: Runtime is referenced by games
- **WHEN** a user requests removal of a runtime selected by one or more games
- **THEN** the application identifies the affected games and requests confirmation
- **AND** removal does not delete game records, game files, or per-game environments

#### Scenario: Runtime is in use
- **WHEN** a runtime is used by an active process
- **THEN** removal is blocked until it is no longer in use

### Requirement: Represent simulated providers honestly

The application SHALL distinguish development mocks from real runtime providers.

#### Scenario: GameBridge runs on Windows
- **WHEN** the Windows development provider is displayed
- **THEN** simulated runtime operations are clearly labelled as mock/test behavior
- **AND** GameBridge does not claim that Windows game execution is supported

### Requirement: Recover from missing or unhealthy installations

The application SHALL detect registered runtimes that are missing or fail provider health checks.

#### Scenario: Installed runtime is missing or unhealthy
- **WHEN** a runtime's required files are missing or its health check fails
- **THEN** the runtime is marked unhealthy
- **AND** the user can inspect the problem and choose to reinstall or remove the stale registration
