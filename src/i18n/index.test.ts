import { describe, expect, it } from "vitest";
import { t } from ".";

describe("t", () => {
  it("returns the English string", () => {
    expect(t("app.name")).toBe("AYLO Launcher");
  });

  it("fills the parameters and leaves unknown ones as they are", () => {
    expect(t("nav.version", { version: "1.2.3" })).toBe("Version 1.2.3");
    expect(t("nav.version")).toBe("Version {version}");
  });
});
