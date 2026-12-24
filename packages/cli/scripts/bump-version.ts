import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

type Bump = "major" | "minor" | "patch";

const bump = process.argv[2] as Bump | undefined;
if (!bump || !["major", "minor", "patch"].includes(bump)) {
  console.error("Usage: npm run version:bump -- <major|minor|patch>");
  process.exit(1);
}

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(scriptDir, "..", "..", "..");
const cargoPath = path.join(repoRoot, "Cargo.toml");
const cargo = fs.readFileSync(cargoPath, "utf8");
const match = cargo.match(/^(version\s*=\s*")(\d+)\.(\d+)\.(\d+)(")/m);

if (!match) {
  throw new Error("Unable to find the workspace version in Cargo.toml");
}

const current = [Number(match[2]), Number(match[3]), Number(match[4])];
if (bump === "major") {
  current[0] += 1;
  current[1] = 0;
  current[2] = 0;
}
if (bump === "minor") {
  current[1] += 1;
  current[2] = 0;
}
if (bump === "patch") current[2] += 1;

const next = current.join(".");
const updated = cargo.replace(match[0], `${match[1]}${next}${match[5]}`);
fs.writeFileSync(cargoPath, updated);

const metadata = spawnSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], {
  cwd: repoRoot,
  stdio: ["ignore", "ignore", "inherit"],
});
if (metadata.status !== 0) {
  throw new Error("Cargo metadata refresh failed; Cargo.toml was updated but Cargo.lock may need refreshing.");
}

const sync = spawnSync(process.execPath, [path.join(scriptDir, "sync-version.ts")], {
  cwd: repoRoot,
  stdio: ["ignore", "ignore", "inherit"],
});
if (sync.status !== 0) {
  throw new Error("Version metadata synchronization failed");
}

console.log(`Bumped Prism version ${match[2]}.${match[3]}.${match[4]} → ${next}`);
