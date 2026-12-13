// Fails unless a release tag names the version the app is built with: `v<version>` of package.json, which
// tauri.conf.json uses, and of src-tauri/Cargo.toml. Run by the release workflow: node scripts/check-version.mjs v1.2.3
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** The problems with `tag` for these versions; none when it matches them all. */
export function tagProblems(tag, { packageJson, cargoToml }) {
  const problems = [];
  const match = /^v(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$/.exec(tag);
  if (!match) return [`The tag ${tag} is not v<SemVer>, like v1.2.3.`];
  const version = match[1];
  if (packageJson !== version) {
    problems.push(`package.json is at ${packageJson}, not ${version}.`);
  }
  if (cargoToml !== version) {
    problems.push(`src-tauri/Cargo.toml is at ${cargoToml}, not ${version}.`);
  }
  return problems;
}

/** The `version` of the `[package]` section of a Cargo.toml. */
export function cargoVersion(text) {
  const section = /^\[package\]\s*$([\s\S]*?)(?=^\[|(?![\s\S]))/m.exec(text)?.[1] ?? "";
  return /^version\s*=\s*"([^"]+)"/m.exec(section)?.[1] ?? null;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const tag = process.argv[2] ?? "";
  const problems = tagProblems(tag, {
    packageJson: JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version,
    cargoToml: cargoVersion(readFileSync(join(root, "src-tauri", "Cargo.toml"), "utf8")),
  });
  if (problems.length > 0) {
    for (const problem of problems) console.error(problem);
    console.error("Bump the versions, commit, then tag that commit.");
    process.exit(1);
  }
  console.log(`${tag} matches package.json and Cargo.toml.`);
}
