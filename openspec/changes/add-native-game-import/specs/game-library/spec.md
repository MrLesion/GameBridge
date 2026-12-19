# Spec Delta

## MODIFIED Requirements

### Requirement: Add a game to the library

The application SHALL allow a user to add a game by providing a non-empty display name and an optional Windows executable path, or by selecting an executable through a native file picker. When a display name is omitted during executable selection, the application SHALL suggest a name derived from the executable filename. Each accepted entry SHALL receive a unique identifier and an added timestamp. Adding a game SHALL NOT imply that the game is compatible or runnable.

#### Scenario: Add a game with a name only
- **WHEN** the user submits a non-empty game name without an executable path
- **THEN** the application creates a library entry with a unique identifier and timestamp
- **AND** the entry is available after restarting the application

#### Scenario: Add a game by selecting an executable
- **WHEN** the user selects a valid Windows executable through the native file picker
- **AND** confirms the new library entry
- **THEN** the application stores the selected executable path with the entry
- **AND** suggests a display name from the executable filename if no name was entered

#### Scenario: Reject an empty game name without an executable
- **WHEN** the user submits a name containing only whitespace and has not selected an executable
- **THEN** the application rejects the request
- **AND** no library entry is created

#### Scenario: Show registration separately from compatibility
- **WHEN** a Windows executable is successfully added to the library
- **THEN** the entry is shown as registered or not yet assessed
- **AND** the application does not label it compatible or playable solely because it was imported

### Requirement: Preserve existing library data

The application SHALL migrate existing `games.json` entries into SQLite once, without changing or deleting the original JSON file.

#### Scenario: Migrate an existing JSON library
- **WHEN** the application starts with an existing valid `games.json` and no completed migration marker
- **THEN** all existing entries are inserted into the SQLite library
- **AND** their identifiers, names, executable paths, artwork and timestamps are preserved
- **AND** the original JSON file remains available as a backup

#### Scenario: Handle invalid legacy data
- **WHEN** the existing `games.json` cannot be parsed
- **THEN** startup reports a clear migration error
- **AND** the original JSON file is left untouched
