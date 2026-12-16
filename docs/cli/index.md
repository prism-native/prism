# CLI & Packaging Overview

The `prism` binary is both the **developer CLI** (`init`, `dev`, `run`, `build`, `test`) and the **standalone runtime** (~8 MB in release mode).

## Installing

- **npm wrapper (Node 22+):** `npx @prism-native/cli <command>` (`packages/cli/src/cli.ts`, compiled to `packages/cli/bin/prism.mjs`) automatically downloads and caches the prebuilt binary for your OS/CPU (`win32-x64`, `darwin-arm64`, `darwin-x64`, `linux-x64`) from GitHub Releases.
- **Homebrew (macOS / Linux):** `packaging/homebrew/prism.rb`
- **Scoop (Windows):** `packaging/scoop/prism.json`
- **From source:** `cargo build --release -p prism-cli`

<div class="prism-card-grid">
  <a class="prism-card" href="/cli/commands">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">CLI Commands</span><span class="prism-card-badge">Reference</span></div>
      <p class="prism-card-desc">Full syntax and flags for prism init, dev, run, build, and test.</p>
    </div>
    <span class="prism-card-link">View commands →</span>
  </a>
  <a class="prism-card" href="/cli/packaging">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Single-File & Installers</span><span class="prism-card-badge">Distribute</span></div>
      <p class="prism-card-desc">Package single-file executables (PRISMAPP), macOS .app/.dmg, Windows NSIS, and Linux AppDir/.deb.</p>
    </div>
    <span class="prism-card-link">View packaging →</span>
  </a>
</div>
