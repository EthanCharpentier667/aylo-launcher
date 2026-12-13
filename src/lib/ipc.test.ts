import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it } from "vitest";
import { ping } from "./commands";
import { CommandError } from "./ipc";

describe("call", () => {
  it("returns what the command returns", async () => {
    mockIPC((command) => (command === "ping" ? { version: "0.1.0" } : undefined));

    await expect(ping()).resolves.toEqual({ version: "0.1.0" });
  });

  it("rejects with a CommandError that keeps the kind and the message", async () => {
    mockIPC(() => {
      // Tauri rejects with the serialised AppError, a plain object.
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw { kind: "io", message: "The disk is full." };
    });

    const error: unknown = await ping().catch((e: unknown) => e);
    expect(error).toBeInstanceOf(CommandError);
    expect(error).toMatchObject({ kind: "io", message: "The disk is full." });
  });

  it("turns an unknown failure into an internal CommandError", async () => {
    mockIPC(() => {
      throw new Error("boom");
    });

    await expect(ping()).rejects.toMatchObject({ kind: "internal", message: "boom" });
  });
});
