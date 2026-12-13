import { describe, expect, it } from "vitest";
import { cargoVersion, tagProblems } from "./check-version.mjs";

describe("check-version", () => {
  it("accepts a tag that names the version everywhere", () => {
    expect(tagProblems("v1.2.3", { packageJson: "1.2.3", cargoToml: "1.2.3" })).toEqual([]);
    expect(
      tagProblems("v1.0.0-rc.1", { packageJson: "1.0.0-rc.1", cargoToml: "1.0.0-rc.1" }),
    ).toEqual([]);
  });

  it("names each file that is behind", () => {
    expect(tagProblems("v1.3.0", { packageJson: "1.2.3", cargoToml: "1.3.0" })).toEqual([
      "package.json is at 1.2.3, not 1.3.0.",
    ]);
    expect(tagProblems("v1.3.0", { packageJson: "1.3.0", cargoToml: null })).toHaveLength(1);
  });

  it("refuses a tag that is not v<SemVer>", () => {
    for (const tag of ["1.2.3", "v1.2", "release-1", "v1.2.3 "]) {
      expect(tagProblems(tag, { packageJson: "1.2.3", cargoToml: "1.2.3" })).toHaveLength(1);
    }
  });

  it("reads the package version of a Cargo.toml, not a dependency's", () => {
    const toml = `[package]\nname = "x"\nversion = "0.4.0"\n\n[dependencies]\nserde = { version = "1" }\n`;
    expect(cargoVersion(toml)).toBe("0.4.0");
    expect(cargoVersion(`[dependencies]\nversion = "9"\n`)).toBeNull();
  });
});
