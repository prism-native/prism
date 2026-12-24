#!/usr/bin/env node
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

                            
                  
           
                        
                           
    
 

const major         = Number(process.versions.node.split(".")[0]);
if (Number.isNaN(major) || major < 22) {
  console.error(
    `[prism] Node.js v22.0.0 or higher is required (found v${process.versions.node}).`
  );
  process.exit(1);
}

const __dirname         = path.dirname(fileURLToPath(import.meta.url));
const pkgPath         = path.resolve(__dirname, "..", "package.json");
const pkg                   = JSON.parse(fs.readFileSync(pkgPath, "utf8"));

const ARTIFACT_MAP                         = {
  "win32-x64": "prism-win-x64.exe",
  "darwin-arm64": "prism-macos-arm64",
  "darwin-x64": "prism-macos-x64",
  "linux-x64": "prism-linux-x64",
};

function getArtifactName()         {
  const key = `${process.platform}-${process.arch}`;
  const artifact = ARTIFACT_MAP[key];
  if (!artifact) {
    console.error(`Prism does not have a prebuilt binary for ${key} yet.`);
    console.error(`Supported targets: ${Object.keys(ARTIFACT_MAP).join(", ")}`);
    process.exit(1);
  }
  return artifact;
}

function getCachePath(version        , artifact        )         {
  const baseDir =
    process.platform === "win32"
      ? process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local")
      : process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache");
  return path.join(baseDir, "prism", `v${version}`, artifact);
}

function findLocalWorkspaceBinary()                {
  if (process.env.PRISM_BIN && fs.existsSync(process.env.PRISM_BIN)) {
    return process.env.PRISM_BIN;
  }
  const exe = process.platform === "win32" ? "prism.exe" : "prism";
  const roots           = [];
  let current = path.resolve();
  while (true) {
    roots.push(current);
    const parent = path.dirname(current);
    if (parent === current) break;
    current = parent;
  }
  roots.push(path.resolve(__dirname, "..", "..", ".."));

  for (const repoRoot of roots) {
    if (!fs.existsSync(path.join(repoRoot, "Cargo.toml"))) continue;
    for (const profile of ["release", "debug"]) {
      const candidate = path.join(repoRoot, "target", profile, exe);
      if (fs.existsSync(candidate)) {
        return candidate;
      }
    }
  }
  return null;
}

async function ensureBinary()                  {
  const local = findLocalWorkspaceBinary();
  if (local) return local;

  const artifact = getArtifactName();
  const version = pkg.prism?.binaryVersion || pkg.version;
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

  console.log(`[prism] Downloading ${artifact} (v${version})...`);

  fs.mkdirSync(path.dirname(cachePath), { recursive: true });
  await downloadAsset(repo, version, artifact, cachePath);

  if (process.platform === "win32") {
    const loaderPath = path.join(path.dirname(cachePath), "WebView2Loader.dll");
    if (!fs.existsSync(loaderPath)) {
      await downloadAsset(repo, version, "WebView2Loader.dll", loaderPath, true);
    }
  }

  return cachePath;
}

async function downloadAsset(
  repo        ,
  version        ,
  artifact        ,
  destination        ,
  optional = false
)                {
  const versionUrl = `https://github.com/${repo}/releases/download/v${version}/${artifact}`;
  const latestUrl = `https://github.com/${repo}/releases/latest/download/${artifact}`;
  let res = await fetch(versionUrl, { redirect: "follow" });
  if (res.status === 404) {
    res = await fetch(latestUrl, { redirect: "follow" });
  }
  if (!res.ok) {
    if (optional) return;
    console.error(`[prism] Failed to download ${artifact} (HTTP ${res.status})`);
    process.exit(1);
  }

  const bytes = Buffer.from(await res.arrayBuffer());
  const tmpPath = `${destination}.tmp-${process.pid}`;
  fs.writeFileSync(tmpPath, bytes);
  if (process.platform !== "win32") {
    fs.chmodSync(tmpPath, 0o755);
  }
  fs.renameSync(tmpPath, destination);
}

async function main()                {
  const binPath = await ensureBinary();
  const result = spawnSync(binPath, process.argv.slice(2), { stdio: "inherit" });
  if (result.error) {
    console.error(`[prism] Failed to execute ${binPath}: ${result.error.message}`);
    process.exit(1);
  }
  process.exit(result.status ?? 0);
}

main().catch((err         ) => {
  const message = err instanceof Error ? err.message : String(err);
  console.error(`[prism] Fatal error: ${message}`);
  process.exit(1);
});
