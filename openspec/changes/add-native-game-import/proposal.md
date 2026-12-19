# Proposal: Add Native Game Import

## Why

GameBridge currently accepts a game name and an optional executable path through a basic form. A useful game manager needs a reliable way to locate a Windows game's executable, validate the selected file, and create a library entry without requiring users to type paths manually.

## What Changes

- Add a native file-selection workflow for choosing a Windows executable.
- Validate the selected path and file type before saving the entry.
- Suggest a display name from the selected executable when the user has not supplied one.
- Preserve the existing ability to create a library entry without an executable path.
- Clearly distinguish importing or registering a game from confirming that the game can run.
- Keep the workflow usable on Windows as a development/test host while retaining the macOS target behavior.

## Capabilities

### Modified Capabilities
- `game-library`: extend game creation with executable selection and validation.

### New Capabilities
- `executable-discovery`: select and validate a Windows game executable for a library entry.

## Non-Goals

- Installing or running Wine.
- Creating Wine prefixes or installing Windows dependencies.
- Detecting whether a game is compatible or playable.
- Integrating Steam, Epic, GOG, or other storefronts.
- Scanning entire disks or automatically importing every executable found.
