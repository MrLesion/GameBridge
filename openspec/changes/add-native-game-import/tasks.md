# Tasks: Native Game Import and Persistent Library

## 1. Native executable selection
- [ ] 1.1 Add the Tauri 2 dialog plugin and grant only the open-dialog capability; verify the plugin is initialized and the app capability includes `dialog:allow-open`.
- [ ] 1.2 Add an `.exe`-filtered native picker and verify the selected path is populated in the add-game form.
- [ ] 1.3 Handle picker cancellation without changing the form or creating a game entry.

## 2. Validation and library integration
- [ ] 2.1 Validate path existence, regular-file status, `.exe` extension and read access in Rust; cover valid, missing, directory and unsupported-extension cases with unit tests.
- [ ] 2.2 Suggest a display name from the executable filename when the name is blank; cover filename derivation with a unit test.
- [ ] 2.3 Preserve name-only game creation and reject an empty name when no executable is supplied.
- [ ] 2.4 Display imported entries as registered and not assessed; verify the details view never claims compatibility or playability.
- [ ] 2.5 Migrate existing `games.json` records once into SQLite, preserve the original file, and test migration plus normal add/list persistence.

## 3. Tests and platform verification
- [ ] 3.1 Add Windows-testable Rust unit tests for executable-path validation.
- [ ] 3.2 Add tests for name derivation and SQLite library persistence/migration.
- [ ] 3.3 Run `cargo test` and `npm run build` on the Windows development host; record any platform-specific failures.
- [ ] 3.4 Verify native file-picker behavior and selected-path access on Apple Silicon macOS.

## 4. Documentation
- [x] 4.1 Update the README with executable import, SQLite storage and migration behavior.
- [ ] 4.2 Update the current capability specs after implementation and archive this change after Windows and Apple Silicon verification.
