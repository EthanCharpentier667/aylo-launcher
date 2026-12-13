# lib

Typed wrappers of the Tauri commands and events, and helpers. The frontend never calls `invoke` directly: it calls
the functions here, which reject with a `CommandError` (`{ kind, message }`) on failure.

- `ipc.ts`: `call`, `AppError`, `CommandError`.
- `commands.ts`: one function per Rust command.
