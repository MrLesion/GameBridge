# OpenSpec working rules for GameBridge

- Treat `openspec/config.yaml` as the authoritative project context.
- Read the relevant current specs before proposing or implementing a change.
- Specs describe externally observable behavior, not internal implementation.
- Every behavior change must be represented by an OpenSpec change with a proposal,
  delta specs, design when needed, and an implementation task list.
- Keep changes narrow. Do not silently expand scope into launcher integrations,
  cloud gaming, virtual machines, or Intel Mac support.
- Never add CrossOver, paid Wine distributions, subscriptions, or mandatory
  commercial compatibility services.
- Do not add TypeScript. Keep the frontend in vanilla JavaScript.
- Do not add a new runtime or graphics dependency without checking its current
  platform support, license, redistribution terms, and compatibility with the
  selected Wine provider.
- Keep macOS-only functionality behind platform-specific boundaries. Windows
  mocks are for development and tests only; they must not be presented as real
  game execution.
- Mark tasks requiring Apple Silicon macOS hardware explicitly.
- Update specs when implementation changes observable behavior. Do not mark a
  task complete merely because a UI placeholder exists.
