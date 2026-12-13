import { describe, expect, it } from "vitest";
import { formatBytes, secondsLeft } from "./format";

describe("format", () => {
  it("writes sizes in decimal units", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(999)).toBe("999 B");
    expect(formatBytes(1500)).toBe("1.5 KB");
    expect(formatBytes(83_025_783)).toBe("83 MB");
    expect(formatBytes(1_200_000_000)).toBe("1.2 GB");
  });

  it("estimates the time left only with a known speed", () => {
    expect(secondsLeft(1000, 0)).toBeNull();
    expect(secondsLeft(1000, 300)).toBe(4);
    expect(secondsLeft(-5, 300)).toBe(0);
  });
});
