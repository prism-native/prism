import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

interface PackageJson {
  version: string;
  prism?: {
    binaryVersion?: string;
  };
}

function syncPackageVersion(packagePath: string, version: string, syncBinaryVersion = false): void {
  const packageJson = JSON.parse(fs.readFileSync(packagePath, "utf8")) as PackageJson;
  packageJson.version = version;
  if (syncBinaryVersion) {
    packageJson.prism = { ...packageJson.prism, binaryVersion: version };
  }
  fs.writeFileSync(packagePath, `${JSON.stringify(packageJson, null, 2)}\n`);
}

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(scriptDir, "..", "..", "..");
const cargoToml = fs.readFileSync(path.join(repoRoot, "Cargo.toml"), "utf8");
const version = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)?.[1];

if (!version) {
  throw new Error("Unable to find the workspace version in Cargo.toml");
}

const cliPackagePath = path.resolve(scriptDir, "..", "package.json");

for (const packagePath of [
  cliPackagePath,
  path.join(repoRoot, "docs", "package.json"),
  path.join(repoRoot, "packages", "plugins", "package.json"),
]) {
  syncPackageVersion(packagePath, version, packagePath === cliPackagePath);
}

const homebrewPath = path.join(repoRoot, "packaging", "homebrew", "prism.rb");
let homebrew = fs.readFileSync(homebrewPath, "utf8");
homebrew = homebrew.replace(/version "[^"]+"/, `version "${version}"`);
homebrew = homebrew.replaceAll(/releases\/download\/v[^/]+\//g, `releases/download/v${version}/`);
fs.writeFileSync(homebrewPath, homebrew);

const scoopPath = path.join(repoRoot, "packaging", "scoop", "prism.json");
let scoop = fs.readFileSync(scoopPath, "utf8");
scoop = scoop.replace(/("version"\s*:\s*")[^"]+(")/, `$1${version}$2`);
scoop = scoop.replaceAll(/releases\/download\/v[^/]+\//g, `releases/download/v${version}/`);
fs.writeFileSync(scoopPath, scoop);

console.log(`[prism-cli] Synchronized package and packaging metadata to Cargo version ${version}`);
