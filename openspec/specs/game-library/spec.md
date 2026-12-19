# Game Library Specification

## Purpose

The game library stores and presents the Windows games a user has added to GameBridge. A library entry represents a registered game record; it does not imply that the game is compatible or runnable on the current Mac.

## Requirements

### Requirement: Add a game to the library

The application SHALL allow a user to add a game by providing a non-empty display name and an optional Windows executable path, or by selecting an executable through a native file picker. If the name is omitted during executable selection, the application SHALL suggest a name derived from the executable filename. Each accepted entry SHALL receive a unique identifier and timestamp.

#### Scenario: Add a game with a name only
- **WHEN** the user submits a non-empty game name without an executable path
- **THEN** the application creates a persistent library entry

#### Scenario: Add a game by executable selection
- **WHEN** the user selects a valid Windows `.exe` file and confirms the entry
- **THEN** the application stores the path and a display name
- **AND** derives the name from the filename if the user left it blank

#### Scenario: Registering a game does not imply compatibility
- **WHEN** a game is added to the library
- **THEN** it is shown as registered or not yet assessed
- **AND** it is not labelled compatible or playable solely because it was added

### Requirement: Preserve existing library data

The application SHALL migrate existing JSON library entries into SQLite once and SHALL leave the original JSON file untouched as a backup.
