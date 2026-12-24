#!/usr/bin/env node
import crypto from "node:crypto";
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

const ARTIFACT_MAP                                                      = {
  "win32-x64": {
    native: "prism-win-x64.exe",
    webview: "prism-webview-win-x64.exe",
  },
  "darwin-arm64": {
    native: "prism-macos-arm64",
    webview: "prism-webview-macos-arm64",
  },
  "darwin-x64": {
    native: "prism-macos-x64",
    webview: "prism-webview-macos-x64",
  },
  "linux-x64": {
    native: "prism-linux-x64",
    webview: "prism-webview-linux-x64",
  },
};

const FLAGS_WITH_VALUE = new Set(["--target", "--runtime", "--out"]);
const COMMANDS_WITH_DIR = new Set(["run", "dev", "build"]);
const NON_APP_COMMANDS = new Set(["-h", "--help", "help", "init", "setup", "upgrade", "clean", "test"]);

function getArtifacts()                                      {
  const key = `${process.platform}-${process.arch}`;
  const artifacts = ARTIFACT_MAP[key];
  if (!artifacts) {
    console.error(`Prism does not have a prebuilt binary for ${key} yet.`);
    console.error(`Supported targets: ${Object.keys(ARTIFACT_MAP).join(", ")}`);
    process.exit(1);
  }
  return artifacts;
}

function getCacheDir(version        )         {
  const baseDir =
    process.platform === "win32"
      ? process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local")
      : process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache");
  return path.join(baseDir, "prism", `v${version}`);
}

function cachedBinaryName(isWebview         )         {
  const ext = process.platform === "win32" ? ".exe" : "";
  return isWebview ? `prism-webview${ext}` : `prism-native${ext}`;
}

function resolveTargetAppDir(argv          )                {
  const first = argv[0];
  if (!first) return process.cwd();
  if (NON_APP_COMMANDS.has(first)) return null;

  const rest = COMMANDS_WITH_DIR.has(first) ? argv.slice(1) : argv;
  for (let i = 0; i < rest.length; i++) {
    const arg = rest[i];
    if (FLAGS_WITH_VALUE.has(arg)) {
      i += 1;
      continue;
    }
    if (arg.startsWith("-")) continue;
    return path.resolve(arg);
  }
  return process.cwd();
}

function detectWebviewMode(argv          )          {
  const appDir = resolveTargetAppDir(argv);
  if (!appDir) return false;
  const configPath = path.join(appDir, "prism.config.json");
  if (!fs.existsSync(configPath)) return false;
  try {
    const config = JSON.parse(fs.readFileSync(configPath, "utf8"))                  ;
    return config.frontend?.mode?.toLowerCase() === "webview";
  } catch {
    return false;
  }
}

function findLocalWorkspaceBinary(isWebview         )                {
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
    const candidates = isWebview
      ? [
        path.join(repoRoot, "target", "webview", "release", exe),
        path.join(repoRoot, "target", "webview", "debug", exe),
        path.join(repoRoot, "target", "release", exe),
        path.join(repoRoot, "target", "debug", exe),
      ]
      : [
        path.join(repoRoot, "target", "release", exe),
        path.join(repoRoot, "target", "debug", exe),
      ];
    for (const candidate of candidates) {
      if (fs.existsSync(candidate)) return candidate;
    }
  }
  return null;
}

function parseChecksums(text        )                      {
  const map = new Map                ();
  for (const rawLine of text.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) continue;
    const match = line.match(/^([a-fA-F0-9]{64})\s+\*?(.+)$/);
    if (!match) continue;
    const hash = match[1].toLowerCase();
    const name = path.basename(match[2].trim());
    map.set(name, hash);
  }
  return map;
}

  function sha256Hex(bytes            )         {
    return crypto.createHash("sha256").update(bytes).digest("hex");
  }

  async function resolveReleaseAndChecksums(
    repo        ,
    version        
  )                                                                   {
    const versionBase = `https://github.com/${repo}/releases/download/v${version}`;
    const res = await fetch(`${versionBase}/SHA256SUMS`, { redirect: "follow" });
    if (res.ok) {
      return { releaseBase: versionBase, checksums: parseChecksums(await res.text()) };
    }
    if (res.status !== 404) {
      return { releaseBase: versionBase, checksums: new Map() };
    }
    const latestBase = `https://github.com/${repo}/releases/latest/download`;
    const latestRes = await fetch(`${latestBase}/SHA256SUMS`, { redirect: "follow" });
    return {
      releaseBase: latestBase,
      checksums: latestRes.ok ? parseChecksums(await latestRes.text()) : new Map(),
    };
  }

  async function downloadAsset(
    releaseBase        ,
    artifact        ,
    destination        ,
    checksums                     ,
    optional = false
  )                {
    const url = `${releaseBase}/${artifact}`;
    const res = await fetch(url, { redirect: "follow" });
    if (!res.ok) {
      if (optional) return;
      console.error(`[prism] Failed to download ${artifact} (HTTP ${res.status})`);
      process.exit(1);
    }

    const bytes = Buffer.from(await res.arrayBuffer());
    const expected = checksums.get(artifact);
    if (expected) {
      const actual = sha256Hex(bytes);
      if (actual !== expected) {
        console.error(
          `[prism] SHA-256 verification failed for ${artifact} (expected ${expected}, got ${actual})`
        );
        process.exit(1);
      }
    } else if (checksums.size > 0 && !optional) {
      console.error(`[prism] Missing SHA-256 entry for ${artifact} in SHA256SUMS`);
      process.exit(1);
    }

    const tmpPath = `${destination}.tmp-${process.pid}`;
    fs.writeFileSync(tmpPath, bytes);
    if (process.platform !== "win32") {
      fs.chmodSync(tmpPath, 0o755);
    }
    fs.renameSync(tmpPath, destination);
  }

  function getRepo()         {
    const repo = process.env.PRISM_REPO || pkg.prism?.repository;
    if (!repo || repo === "OWNER/prism") {
      console.error(
        "Prism GitHub repository is not configured. Update packages/cli/package.json -> prism.repository (or set PRISM_REPO)."
      );
      process.exit(1);
    }
    return repo;
  }

  async function fetchLatestReleaseTag(repo        )                  {
    const res = await fetch(`https://api.github.com/repos/${repo}/releases/latest`, {
      redirect: "follow",
      headers: { "User-Agent": "@prism-native/cli" },
    });
    if (!res.ok) {
      throw new Error(`Failed to check latest Prism release (HTTP ${res.status})`);
    }
    const data = (await res.json())                         ;
    if (!data.tag_name) {
      throw new Error("GitHub release response is missing tag_name");
    }
    return data.tag_name;
  }

  async function runUpgrade(args          )                {
    let versionOverride                = null;
    let includeWebview = false;
    let force = false;

    for (let i = 0; i < args.length; i++) {
      const arg = args[i];
      if (arg === "--webview") includeWebview = true;
      else if (arg === "--force") force = true;
      else if (arg === "--version") {
        versionOverride = args[++i] ?? null;
        if (!versionOverride) {
          console.error("[prism] Missing value for --version");
          process.exit(1);
        }
      } else {
        console.error(`[prism] Unknown upgrade argument: ${arg}`);
        process.exit(1);
      }
    }

    const local = findLocalWorkspaceBinary(false);
    if (local && !force) {
      console.log(`[prism] Using local workspace binary: ${local}`);
      console.log("[prism] Upgrade from source with: git pull && cargo build --release -p prism-cli");
      console.log("[prism] Or pass --force to download the latest published GitHub Release.");
      return;
    }

    const repo = getRepo();
    const tag = versionOverride
      ? versionOverride.startsWith("v")
        ? versionOverride
        : `v${versionOverride}`
      : await fetchLatestReleaseTag(repo);
    const version = tag.replace(/^v/, "");
    const artifacts = getArtifacts();
    const cacheDir = getCacheDir(version);
    const nativeDest = path.join(cacheDir, cachedBinaryName(false));
    const webviewDest = path.join(cacheDir, cachedBinaryName(true));
    const loaderDest = path.join(cacheDir, "WebView2Loader.dll");
    const releaseBase = `https://github.com/${repo}/releases/download/${tag}`;

    fs.mkdirSync(cacheDir, { recursive: true });
    const sumRes = await fetch(`${releaseBase}/SHA256SUMS`, { redirect: "follow" });
    const checksums = sumRes.ok ? parseChecksums(await sumRes.text()) : new Map                ();

    console.log(`[prism] Downloading ${artifacts.native} (${tag})...`);
    await downloadAsset(releaseBase, artifacts.native, nativeDest, checksums);

    if (includeWebview) {
      console.log(`[prism] Downloading ${artifacts.webview} (${tag})...`);
      await downloadAsset(releaseBase, artifacts.webview, webviewDest, checksums);
      if (process.platform === "win32") {
        await downloadAsset(releaseBase, "WebView2Loader.dll", loaderDest, checksums);
      }
    }

    console.log(`[prism] Installed Prism ${tag} to ${cacheDir}`);
    const currentPin = pkg.prism?.binaryVersion || pkg.version;
    if (version !== currentPin) {
      console.log(
        `[prism] Tip: update @prism-native/cli or set PRISM_BIN to ${nativeDest} to use ${tag}.`
      );
    }
  }

  async function ensureBinary(argv          )                  {
    const isWebview = detectWebviewMode(argv);
    const local = findLocalWorkspaceBinary(isWebview);
    if (local) return local;

    const artifacts = getArtifacts();
    const artifact = isWebview ? artifacts.webview : artifacts.native;
    const version = pkg.prism?.binaryVersion || pkg.version;
    const cacheDir = getCacheDir(version);
    const cachePath = path.join(cacheDir, cachedBinaryName(isWebview));
    const loaderPath = path.join(cacheDir, "WebView2Loader.dll");
    const needLoader = isWebview && process.platform === "win32" && !fs.existsSync(loaderPath);

    if (fs.existsSync(cachePath) && !needLoader) {
      return cachePath;
    }

    const repo = getRepo();

    fs.mkdirSync(cacheDir, { recursive: true });
    const { releaseBase, checksums } = await resolveReleaseAndChecksums(repo, version);

    if (!fs.existsSync(cachePath)) {
      const modeLabel = isWebview ? "webview" : "native";
      console.log(`[prism] Downloading ${artifact} (${modeLabel}, v${version})...`);
      await downloadAsset(releaseBase, artifact, cachePath, checksums);
    }

    if (needLoader) {
      await downloadAsset(releaseBase, "WebView2Loader.dll", loaderPath, checksums);
    }

    return cachePath;
  }

  async function main()                {
    const argv = process.argv.slice(2);
    if (argv[0] === "upgrade") {
      await runUpgrade(argv.slice(1));
      return;
    }
    const binPath = await ensureBinary(argv);
    const result = spawnSync(binPath, argv, { stdio: "inherit" });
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
