# Game Library Specification

## Purpose

The game library stores and presents the Windows games a user has added to GameBridge. A library entry represents a managed game record; it does not imply that the game is compatible or runnable on the current Mac.

## Requirements

### Requirement: Add a game to the library

The application SHALL allow a user to add a game by providing a non-empty display name and an optional Windows executable path. Each accepted entry SHALL receive a unique identifier and an added timestamp.

#### Scenario: Add a game with a name only
- **WHEN** the user submits a non-empty game name without an executable path
- **THEN** the application creates a library entry with a unique identifier and timestamp
- **AND** the entry is available in the library

#### Scenario: Add a game with an executable path
- **WHEN** the user submits a non-empty game name and an executable path
- **THEN** the application stores the supplied path with the library entry

#### Scenario: Reject an empty game name
- **WHEN** the user submits a name containing only whitespace
- **THEN** the application rejects the request
- **AND** no library entry is created

### Requirement: Persist the game library

The application SHALL persist accepted game entries in its application data area and restore them when the application starts again.

#### Scenario: Restore a saved library
- **WHEN** the application starts and a valid saved library exists
- **THEN** previously saved game entries are loaded into the library

#### Scenario: Start with no saved library
- **WHEN** the application starts and no library file exists
- **THEN** the application presents an empty library without treating the absence as an error
