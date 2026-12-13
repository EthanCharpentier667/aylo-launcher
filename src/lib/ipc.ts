import { invoke, type InvokeArgs } from "@tauri-apps/api/core";

/** The stable kinds of `AppError`; keep in step with `src-tauri/src/error.rs`. */
export type AppErrorKind =
  | "io"
  | "invalid_input"
  | "offline"
  | "rate_limited"
  | "http"
  | "cancelled"
  | "checksum"
  | "invalid_package"
  | "no_space"
  | "conflict"
  | "not_found"
  | "internal";

/** An error as every command returns it: `{ kind, message }`. */
export interface AppError {
  kind: AppErrorKind;
  message: string;
}

/** Thrown by `call` when a command fails. `kind` is stable; `message` is for people. */
export class CommandError extends Error implements AppError {
  readonly kind: AppErrorKind;

  constructor({ kind, message }: AppError) {
    super(message);
    this.name = "CommandError";
    this.kind = kind;
  }
}

function isAppError(value: unknown): value is AppError {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as Record<string, unknown>).kind === "string" &&
    typeof (value as Record<string, unknown>).message === "string"
  );
}

/** Calls a Tauri command; a failure always rejects with a `CommandError`. */
export async function call<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error: unknown) {
    if (isAppError(error)) throw new CommandError(error);
    throw new CommandError({
      kind: "internal",
      message: error instanceof Error ? error.message : String(error),
    });
  }
}
