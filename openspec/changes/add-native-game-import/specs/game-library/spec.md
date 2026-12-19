# Spec Delta

## MODIFIED Requirements

### Requirement: Add a game to the library

The application SHALL allow a user to add a game by providing a non-empty display name and an optional Windows executable path. The application SHALL also allow the user to select an executable through a native file picker. When the display name is omitted during executable selection, the application SHALL suggest a name derived from the executable filename. Each accepted entry SHALL receive a unique identifier and an added timestamp. Adding a game SHALL NOT imply that the game is compatible or runnable.

#### Scenario: Add a game with a name only
- **WHEN** the user submits a non-empty game name without an executable path
- **THEN** the application creates a library entry with a unique identifier and timestamp
- **AND** the entry is available in the library

#### Scenario: Add a game by selecting an executable
- **WHEN** the user selects a valid Windows executable through the native file picker
- **AND** confirms the new library entry
- **THEN** the application stores the selected executable path with the entry
- **AND** suggests a display name from the executable filename if no name was entered

#### Scenario: Reject an empty game name without an executable
- **WHEN** the user submits a name containing only whitespace and has not selected an executable
- **THEN** the application rejects the request
- **AND** no library entry is created

#### Scenario: Import does not imply compatibility
- **WHEN** a Windows executable is successfully added to the library
- **THEN** the entry is shown as registered or not yet assessed
- **AND** the application does not label it compatible or playable solely because it was imported
