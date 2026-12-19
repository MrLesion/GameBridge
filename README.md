# GameBridge

A free-first, open-source desktop application for managing Windows games intended to run locally on Apple Silicon Macs.

**Current status:** 0.1.0 development scaffold. The library and basic system-information commands are implemented. Wine/runtime installation and Windows game execution are not implemented yet.

## Technology

- Tauri 2
- Vanilla JavaScript, HTML and CSS
- Rust backend
- JSON game-library persistence (SQLite can be introduced when the data model requires it)
- Platform-specific Rust modules for macOS and Windows development hosts

## Development on Windows

### Prerequisites

1. Node.js LTS and npm
2. Rust stable toolchain (`rustup`)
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
- Add a game entry with a name and optional Windows executable path
- JSON persistence in the Tauri application data directory
- Browser-preview fallback for frontend development
- Host OS and architecture reporting

## Planned next steps

1. Add native file/folder selection and executable validation.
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

The first active OpenSpec change is `add-native-game-import`, which specifies
the next game-library milestone. It is a proposal only; its tasks have not yet
been implemented.
