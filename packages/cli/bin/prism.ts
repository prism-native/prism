#!/usr/bin/env -S node --experimental-strip-types
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const major: number = Number(process.versions.node.split(".")[0]);
if (Number.isNaN(major) || major < 22) {
  console.error(
    `[prism] Node.js v22.0.0 or higher is required (found v${process.versions.node}).`
  );
  process.exit(1);
}

const __dirname: string = path.dirname(fileURLToPath(import.meta.url));
const pkgPath: string = path.resolve(__dirname, "..", "package.json");
const pkg: { version: string; prism?: { repository?: string } } = JSON.parse(
  fs.readFileSync(pkgPath, "utf8")
);

const ARTIFACT_MAP: Record<string, string> = {
  "win32-x64": "prism-win-x64.exe",
  "darwin-arm64": "prism-macos-arm64",
  "darwin-x64": "prism-macos-x64",
  "linux-x64": "prism-linux-x64",
};

function getArtifactName(): string {
  const key = `${process.platform}-${process.arch}`;
  const artifact = ARTIFACT_MAP[key];
  if (!artifact) {
    console.error(`Prism does not have a prebuilt binary for ${key} yet.`);
    console.error(`Supported targets: ${Object.keys(ARTIFACT_MAP).join(", ")}`);
    process.exit(1);
  }
  return artifact;
}

function getCachePath(version: string, artifact: string): string {
  const baseDir =
    process.platform === "win32"
      ? process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local")
      : process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache");
  return path.join(baseDir, "prism", `v${version}`, artifact);
}

function findLocalWorkspaceBinary(): string | null {
  if (process.env.PRISM_BIN && fs.existsSync(process.env.PRISM_BIN)) {
    return process.env.PRISM_BIN;
  }
  const exe = process.platform === "win32" ? "prism.exe" : "prism";
  const repoRoot = path.resolve(__dirname, "..", "..", "..");
  for (const profile of ["release", "debug"]) {
    const candidate = path.join(repoRoot, "target", profile, exe);
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  return null;
}

async function ensureBinary(): Promise<string> {
  const local = findLocalWorkspaceBinary();
  if (local) return local;

  const artifact = getArtifactName();
  const version = pkg.version;
  const cachePath = getCachePath(version, artifact);

  if (fs.existsSync(cachePath)) {
    return cachePath;
  }

  const repo = process.env.PRISM_REPO || pkg.prism?.repository;
  if (!repo || repo === "OWNER/prism") {
    console.error(
      "Prism GitHub repository is not configured. Update packages/cli/package.json -> prism.repository (or set PRISM_REPO)."
    );
    process.exit(1);
  }

  const url = `https://github.com/${repo}/releases/download/v${version}/${artifact}`;
  console.log(`[prism] Downloading ${artifact} (v${version})...`);

  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) {
    console.error(`[prism] Failed to download ${url} (HTTP ${res.status})`);
    process.exit(1);
  }

  const bytes = Buffer.from(await res.arrayBuffer());
  fs.mkdirSync(path.dirname(cachePath), { recursive: true });
  const tmpPath = `${cachePath}.tmp-${process.pid}`;
  fs.writeFileSync(tmpPath, bytes);
  if (process.platform !== "win32") {
    fs.chmodSync(tmpPath, 0o755);
  }
  fs.renameSync(tmpPath, cachePath);

  return cachePath;
}

async function main(): Promise<void> {
  const binPath = await ensureBinary();
  const result = spawnSync(binPath, process.argv.slice(2), { stdio: "inherit" });
  if (result.error) {
    console.error(`[prism] Failed to execute ${binPath}: ${result.error.message}`);
    process.exit(1);
  }
  process.exit(result.status ?? 0);
}

main().catch((err: unknown) => {
  const message = err instanceof Error ? err.message : String(err);
  console.error(`[prism] Fatal error: ${message}`);
  process.exit(1);
});
