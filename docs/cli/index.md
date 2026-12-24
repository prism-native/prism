# CLI & Packaging Overview

The `prism` binary is both the **developer CLI** (`init`, `dev`, `run`, `build`, `clean`, `test`) and the **standalone runtime** (~11.6 MB native release, or ~5.6 MB packed with UPX `--compress`).

## Installing

- **npm wrapper (Node 22+):** `npx @prism-native/cli <command>` (`packages/cli/src/cli.ts`, compiled to `packages/cli/bin/prism.mjs`) automatically downloads and caches the prebuilt binary for your OS/CPU (`win32-x64`, `darwin-arm64`, `darwin-x64`, `linux-x64`) from GitHub Releases.
- **Homebrew (macOS / Linux):** `packaging/homebrew/prism.rb`
- **Scoop (Windows):** `packaging/scoop/prism.json`
- **From source:** `cargo build --release -p prism-cli` (add `--features webview` only if you need embedded `wry` WebView mode).

<div class="prism-card-grid">
  <a class="prism-card" href="/cli/commands">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">CLI Commands</span><span class="prism-card-badge">Reference</span></div>
      <p class="prism-card-desc">Full syntax and flags for prism init, dev, run, build, clean, and test.</p>
    </div>
    <span class="prism-card-link">View commands →</span>
  </a>
  <a class="prism-card" href="/cli/packaging">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Single-File & Installers</span><span class="prism-card-badge">Distribute</span></div>
      <p class="prism-card-desc">Package slim single-file executables (PRISMAPP), UPX compression, Windows setup installers, macOS .app/.dmg, and Linux AppDir/.deb.</p>
    </div>
    <span class="prism-card-link">View packaging →</span>
  </a>
</div>
