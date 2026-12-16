/** The bridge to the Rust side (`src-tauri/src/commands`): every call is one command; errors come back as `CommandError`. */

import { invoke } from "@tauri-apps/api/core";
import type { CommandError } from "./types";

/** Calls a command; argument names are snake_case, as the Rust side declares them. */
export function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}

/** Reads any thrown value as a `CommandError`. */
export function asCommandError(error: unknown): CommandError {
  if (error && typeof error === "object" && "kind" in error && "message" in error) {
    return error as CommandError;
  }
  return { kind: "internal_error", message: String(error) };
}
