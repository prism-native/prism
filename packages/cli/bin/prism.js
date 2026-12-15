#!/usr/bin/env node
"use strict";

const major = Number(process.versions.node.split(".")[0]);
if (Number.isNaN(major) || major < 22) {
  console.error(
    `[prism] Node.js v22.0.0 or higher is required (found v${process.versions.node}).`
  );
  process.exit(1);
}

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");

const pkg = require("../package.json");

const ARTIFACT_MAP = {
  "win32-x64": "prism-win-x64.exe",
  "darwin-arm64": "prism-macos-arm64",
  "darwin-x64": "prism-macos-x64",
  "linux-x64": "prism-linux-x64",
};

function getArtifactName() {
  const key = `${process.platform}-${process.arch}`;
  const artifact = ARTIFACT_MAP[key];
  if (!artifact) {
    console.error(`Prism does not have a prebuilt binary for ${key} yet.`);
    console.error(`Supported targets: ${Object.keys(ARTIFACT_MAP).join(", ")}`);
    process.exit(1);
  }
  return artifact;
}

function getCachePath(version, artifact) {
  const baseDir =
    process.platform === "win32"
      ? process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local")
      : process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache");
  return path.join(baseDir, "prism", `v${version}`, artifact);
}

function findLocalWorkspaceBinary() {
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

async function ensureBinary() {
  const local = findLocalWorkspaceBinary();
  if (local) return local;

  const artifact = getArtifactName();
  const version = pkg.version;
  const cachePath = getCachePath(version, artifact);

  if (fs.existsSync(cachePath)) {
    return cachePath;
  }

  const repo = process.env.PRISM_REPO || (pkg.prism && pkg.prism.repository);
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

async function main() {
  const binPath = await ensureBinary();
  const result = spawnSync(binPath, process.argv.slice(2), { stdio: "inherit" });
  if (result.error) {
    console.error(`[prism] Failed to execute ${binPath}: ${result.error.message}`);
    process.exit(1);
  }
  process.exit(result.status ?? 0);
}

main().catch((err) => {
  console.error(`[prism] Fatal error: ${err.message}`);
  process.exit(1);
});
