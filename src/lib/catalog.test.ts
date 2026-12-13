import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it, vi } from "vitest";
import { getCatalog } from "./catalog";

describe("getCatalog", () => {
  it("passes force and returns the catalog", async () => {
    const seen = vi.fn();
    mockIPC((command, args) => {
      seen(command, args);
      return {
        releases: [],
        fetchedAt: 1,
        stale: false,
        problem: null,
        platform: null,
        hasStable: false,
      };
    });

    await expect(getCatalog(true)).resolves.toMatchObject({ stale: false });
    expect(seen).toHaveBeenCalledWith("get_catalog", { force: true });
    await getCatalog();
    expect(seen).toHaveBeenLastCalledWith("get_catalog", { force: false });
  });

  it("rejects with a kind the interface can explain", async () => {
    mockIPC(() => {
      // Tauri rejects with the serialised AppError, a plain object.
      // eslint-disable-next-line @typescript-eslint/only-throw-error
      throw { kind: "rate_limited", message: "Try again in about 11 minutes." };
    });
    await expect(getCatalog()).rejects.toMatchObject({ kind: "rate_limited" });
  });
});
