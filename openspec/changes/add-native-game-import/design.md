# Design: Native Game Import

## Overview

Extend the existing add-game flow with an explicit executable-selection action. Keep the game-library model and persistence contract independent of the platform file-picker implementation.

## User Flow

1. The user chooses to add a game.
2. The user may enter a display name or select a Windows executable.
3. The native file picker is restricted to executable files where supported; the selected path is validated again by the backend.
4. If the display name is blank, GameBridge suggests a name derived from the executable filename.
5. The user confirms the entry and GameBridge saves it to the existing library.
6. The library indicates that the game is registered, not necessarily compatible or runnable.

## Platform Boundaries

- Use a native file-selection facility through Tauri's supported plugin/API surface.
- Keep path validation and game-entry creation in the Rust backend so it is not dependent on frontend validation.
- Windows can exercise the dialog, validation, and persistence workflow, but this does not make Windows a supported game-execution target.
- macOS must be tested on Apple Silicon for native dialog behavior and filesystem path handling.

## Validation

- Require an existing regular file with a `.exe` extension, case-insensitively, when an executable path is supplied through this import workflow.
- Reject directories, missing paths, unsupported extensions, and unreadable selections with actionable errors.
- Preserve name-only library entries through the existing manual-add workflow.
- Avoid changing the persisted game-entry format unless a necessary field is identified; if it changes, preserve existing `games.json` data.

## Dependencies and Licensing

Before adding a Tauri dialog dependency, verify its current version, compatibility with Tauri 2, license, and platform support. Do not introduce a commercial dependency.

## Testing

### Windows-testable
- Empty-name and whitespace handling.
- Executable extension and path validation.
- Name suggestion from a filename.
- Existing library persistence and restoration.
- File-picker workflow in the Windows development build.

### Apple Silicon macOS required
- Native file-picker integration.
- macOS path handling and permission behavior.
- Confirmation that the selected Windows executable is stored as a path only; no claim of execution is made at this stage.
