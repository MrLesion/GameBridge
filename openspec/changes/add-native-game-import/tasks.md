# Tasks: Native Game Import

## 1. File selection
- [ ] 1.1 Verify the supported Tauri 2 native dialog API/plugin, platform support, and license.
- [ ] 1.2 Add the native executable picker to the add-game interface.
- [ ] 1.3 Handle picker cancellation without creating or modifying a game entry.

## 2. Validation and library integration
- [ ] 2.1 Implement backend validation for existence, regular-file status, `.exe` extension, and access errors.
- [ ] 2.2 Suggest a display name from the executable filename when the name is blank.
- [ ] 2.3 Preserve name-only game creation.
- [ ] 2.4 Ensure import status does not imply compatibility or playability.
- [ ] 2.5 Preserve compatibility with existing `games.json` entries.

## 3. Tests
- [ ] 3.1 Add Windows-testable unit tests for executable-path validation.
- [ ] 3.2 Add tests for name suggestion and empty-name handling.
- [ ] 3.3 Add tests for cancellation and persistence behavior where the platform test harness permits.
- [ ] 3.4 Verify native file-picker behavior on Apple Silicon macOS.
- [ ] 3.5 Verify that Windows development builds do not report game execution as supported.

## 4. Documentation
- [ ] 4.1 Update the README with the executable-import workflow and its limitations.
- [ ] 4.2 Update the current capability specs after implementation and archive this change when complete.
