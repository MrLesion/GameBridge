# Design: Native Game Import and Persistent Library

## Context

The current Tauri scaffold stores game records in `games.json`, while the frontend accepts a manually typed executable path. The milestone introduces a native picker and SQLite without losing existing user data.

## Goals / Non-Goals

**Goals:** native `.exe` selection, backend validation, SQLite persistence, one-time JSON migration, name-only entries, and a basic details view.

**Non-Goals:** game execution, Wine management, compatibility assessment, storefront integration, and automatic disk scanning.

## Decisions

- Use the official Tauri 2 dialog plugin for native file selection. The frontend filter is a convenience only; the Rust backend remains authoritative for path validation.
- Use `rusqlite` with its bundled SQLite build so Windows development does not require a separately installed SQLite library. SQLite is public domain; `rusqlite` is MIT. The Tauri dialog plugin follows its upstream license; verify dependency metadata when updating versions.
- Store game records in `games.sqlite3` under the application data directory. Keep the existing JSON shape (`id`, `name`, `executablePath`, `artwork`, `addedAt`) when serializing across the command boundary.
- On first startup, if `games.json` exists and the migration marker is absent, parse and import its entries transactionally. Keep the source JSON untouched as a recovery backup. Invalid JSON stops initialization with a clear error rather than silently discarding data.
- Windows exercises the native dialog, filesystem validation, SQLite and UI. It remains a development host only; the launch action is not implemented.
- Browser preview retains name-only localStorage support; native file selection and SQLite are desktop-app features.

## Data Flow

1. Frontend opens the native dialog and receives a path or cancellation.
2. Frontend submits the optional name and path to `add_game`.
3. Rust validates existence, regular-file status, `.exe` extension (case-insensitive), and read access.
4. Rust derives a name from the executable stem if needed, assigns an ID and timestamp, and inserts the record into SQLite.
5. The frontend displays the record as `Registered · Not assessed`.

## Risks / Trade-offs

- macOS privacy and filesystem access behavior still requires Apple Silicon testing. The selected path is stored, not executed.
- The dialog plugin requires a current Rust toolchain; follow the plugin's documented minimum Rust version when setting up the development environment.
- SQLite migration must remain idempotent and preserve the original JSON file.
