# Proposal: Native Game Import and Persistent Library

## Why

The current library only accepts manually typed paths and stores entries in JSON. GameBridge needs a dependable desktop import flow and durable structured storage before runtime integration begins.

## What Changes

- Add a native file picker restricted to Windows `.exe` files.
- Validate selected executable paths in the Rust backend before saving.
- Suggest a display name from the executable filename when the user leaves the name blank.
- Store game records in SQLite and migrate existing `games.json` entries once, retaining the JSON file as a backup.
- Present library entries as registered but not yet compatibility-assessed, with a basic game details view.
- Keep name-only entries available.

## Capabilities

### Modified Capabilities
- `game-library`: persistent structured storage, import flow, and details presentation.

### New Capabilities
- `executable-discovery`: native selection and backend validation of Windows executables.

## Non-Goals

- Installing or running Wine.
- Creating Wine prefixes or installing Windows dependencies.
- Detecting whether a game is compatible or playable.
- Integrating Steam, Epic, GOG, or other storefronts.
- Scanning entire disks or automatically importing every executable found.
