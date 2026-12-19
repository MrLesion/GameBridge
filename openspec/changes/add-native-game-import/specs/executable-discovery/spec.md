# Spec Delta

## Purpose

Executable discovery lets users explicitly select the Windows executable associated with a game, avoiding manual path entry while keeping import separate from compatibility assessment and execution.

## ADDED Requirements

### Requirement: Select a Windows game executable

The application SHALL provide a native file-selection workflow for choosing a Windows executable to associate with a game-library entry.

#### Scenario: User selects an executable
- **WHEN** the user opens executable selection and chooses an existing `.exe` file
- **THEN** the application returns the selected file path to the add-game workflow

#### Scenario: User cancels selection
- **WHEN** the user cancels the file picker
- **THEN** the application returns to the add-game workflow without creating or changing a library entry

### Requirement: Validate a selected executable

The application SHALL validate a supplied executable path before associating it with a game. Validation SHALL require an existing regular file with a `.exe` extension, compared without case sensitivity.

#### Scenario: Reject a missing file
- **WHEN** the selected path no longer exists at confirmation time
- **THEN** the application rejects the import and explains that the file could not be found

#### Scenario: Reject a directory or unsupported file
- **WHEN** the selected path refers to a directory or a file without a `.exe` extension
- **THEN** the application rejects the import and explains the validation failure

#### Scenario: Accept an uppercase executable extension
- **WHEN** the selected file has an `.EXE` extension
- **THEN** the application accepts it if the file otherwise passes validation

#### Scenario: Reject an unreadable executable
- **WHEN** the selected file cannot be accessed due to filesystem permissions
- **THEN** the application rejects the import and reports that the file cannot be accessed
