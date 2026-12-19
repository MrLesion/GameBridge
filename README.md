# GameBridge

A free-first, open-source desktop application for managing Windows games intended to run locally on Apple Silicon Macs.

**Current status:** 0.2.0 development milestone. Native Windows executable import, SQLite-backed game library, and legacy JSON migration are implemented. Wine/runtime installation and game execution are not implemented yet.

## Technology

- Tauri 2
- Vanilla JavaScript, HTML and CSS
- Rust backend
- SQLite game-library persistence via bundled SQLite (`rusqlite`)
- One-time migration from the previous `games.json` format; the original JSON file is retained as a backup
- Platform-specific Rust modules for macOS and Windows development hosts

## Development on Windows

### Prerequisites

1. Node.js LTS and npm
2. Rust stable toolchain (Rust 1.94 or newer for the current Tauri dialog plugin) (`rustup`)
3. Microsoft C++ Build Tools with the **Desktop development with C++** workload
4. WebView2 Runtime (normally included with current Windows 10/11 installations)

Tauri's Windows prerequisites: https://v2.tauri.app/start/prerequisites/#windows

### Run in browser preview

```powershell
npm install
npm run dev
```

The browser preview uses `localStorage` and can test the frontend without Rust or Tauri.

### Run as a Windows desktop app

```powershell
npm install
npm run tauri dev
```

The Windows build is a development host for the UI, data model and command layer. It does **not** run Windows games through GameBridge.

## Development on Apple Silicon macOS

Install Xcode Command Line Tools, Node.js LTS and Rust stable. Then:

```bash
npm install
npm run tauri dev
```

Native macOS builds must be compiled on macOS. This is where Wine, graphics translation and real game execution will be integrated and tested.

## Current features

- Dark desktop application shell
- Library, Runtimes, Compatibility and Settings views
- Add a game by name or by selecting a Windows `.exe` through the native file picker
- Backend validation of selected executable paths
- Game details view with explicit “Registered · Not assessed” status
- SQLite persistence in the Tauri application data directory
- One-time migration of existing `games.json` entries without deleting the source file
- Browser-preview fallback for frontend development
- Host OS and architecture reporting

## Planned next steps

1. Complete Windows and Apple Silicon verification of native game import.
2. Define runtime-provider interfaces and Wine prefix lifecycle.
3. Implement macOS runtime discovery and Wine installation.
4. Launch a harmless Windows test executable in an isolated prefix.
5. Add graphics backend selection and compatibility profiles.

## Licensing

The project scaffold is intended to be MIT-licensed. Third-party runtimes retain their own licenses and must be reviewed independently before distribution. No commercial compatibility runtime is included.

## OpenSpec

Project context, current capability specifications, and proposed changes live in
[`openspec/`](openspec/). OpenSpec is the source of truth for product behavior
and change planning. See `openspec/config.yaml` for project-wide constraints and
`openspec/AGENTS.md` for contribution rules.

The active OpenSpec change is `add-native-game-import`. Its implementation is in progress; Windows build/test and Apple Silicon native-picker verification remain outstanding.


## OpenSpec: add-runtime-management

The proposed runtime-management change is in `openspec/changes/add-runtime-management/`. It defines a maintained runtime catalog, safe versioned installation, Wine as the first macOS provider, Windows mock behavior, and explicit Apple Silicon validation tasks. This is a specification change; runtime-management functionality is not implemented by this package.


## Runtime foundation (0.3.1 development)

The portable Rust runtime foundation currently includes strict version-1 JSON manifest validation, host OS/architecture matching, runtime lifecycle transition rules, and a deterministic mock provider for development tests. Runtime identities are stable `providerId:releaseId` pairs; release versions remain separate metadata.

The mock provider is simulated only: it never downloads or executes Wine. No production Wine release is currently catalogued. A real release must have a verified SHA-256, documented package layout, and completed license/redistribution review before it can be enabled.
