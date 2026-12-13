// Lists the third-party packages the app ships, with their licenses, in public/licenses.json for Settings > About.
// It runs before every build: the npm packages the frontend depends on at run time, and the crates the backend links
// for this platform (dev and build dependencies excluded).
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

function licenseOf(manifest) {
  const { license, licenses } = manifest;
  if (typeof license === "string") return license;
  if (license && typeof license.type === "string") return license.type;
  if (Array.isArray(licenses)) return licenses.map((l) => l.type ?? l).join(" OR ");
  return "Unknown";
}

/** The folder of `name` as Node would find it from `from`. */
function findPackage(name, from) {
  for (let dir = from; ; dir = dirname(dir)) {
    const candidate = join(dir, "node_modules", name);
    if (existsSync(join(candidate, "package.json"))) return realpathSync(candidate);
    if (dirname(dir) === dir) return null;
  }
}

function npmPackages() {
  const seen = new Map();
  const visit = (name, from) => {
    const dir = findPackage(name, from);
    if (!dir) return;
    const manifest = readJson(join(dir, "package.json"));
    const key = `${manifest.name}@${manifest.version}`;
    if (seen.has(key)) return;
    seen.set(key, {
      name: manifest.name,
      version: manifest.version,
      license: licenseOf(manifest),
      source: "npm",
    });
    for (const dep of Object.keys({
      ...manifest.dependencies,
      ...manifest.optionalDependencies,
    })) {
      visit(dep, dir);
    }
  };
  for (const dep of Object.keys(readJson(join(root, "package.json")).dependencies ?? {})) {
    visit(dep, root);
  }
  return [...seen.values()];
}

function crates() {
  const host = /host: (\S+)/.exec(execFileSync("rustc", ["-vV"], { encoding: "utf8" }))?.[1];
  const args = ["metadata", "--format-version", "1", "--locked"];
  if (host) args.push("--filter-platform", host);
  args.push("--manifest-path", join(root, "src-tauri", "Cargo.toml"));
  const metadata = JSON.parse(
    execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 1 << 28 }),
  );
  const packages = new Map(metadata.packages.map((p) => [p.id, p]));
  const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
  const shipped = new Set();
  const visit = (id) => {
    if (shipped.has(id)) return;
    shipped.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      if (dep.dep_kinds.some((k) => k.kind === null)) visit(dep.pkg);
    }
  };
  visit(metadata.resolve.root);
  shipped.delete(metadata.resolve.root);
  return [...shipped].map((id) => {
    const p = packages.get(id);
    return { name: p.name, version: p.version, license: p.license ?? "Unknown", source: "crate" };
  });
}

const list = [...npmPackages(), ...crates()].sort(
  (a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version),
);
mkdirSync(join(root, "public"), { recursive: true });
writeFileSync(join(root, "public", "licenses.json"), `${JSON.stringify(list, null, 1)}\n`);
console.log(`licenses: ${list.length} packages listed in public/licenses.json`);
