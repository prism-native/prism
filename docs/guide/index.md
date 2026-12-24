# Prism Guide

Prism is a **zero-WebView, GPU-rendered TypeScript desktop runtime** written in Rust. Instead of bundling Chromium or relying on inconsistent OS WebViews, Prism renders a retained Flexbox UI tree directly on the GPU (`wgpu` over DX12, Metal, and Vulkan) while your application logic runs in an embedded QuickJS engine with built-in pure-Rust TypeScript/JSX transpilation (`oxc`).

<div class="prism-card-grid cols-3">
  <a class="prism-card" href="/guide/getting-started">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Getting Started</span><span class="prism-card-badge">Start</span></div>
      <p class="prism-card-desc">Scaffold, hot-reload, test, and package your first TypeScript desktop app in under 2 minutes.</p>
    </div>
    <span class="prism-card-link">Read guide →</span>
  </a>
  <a class="prism-card" href="/guide/architecture">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Architecture</span><span class="prism-card-badge">Internals</span></div>
      <p class="prism-card-desc">Explore the 4-crate Rust workspace, retained UI tree, GPU SDF shader pipeline, optional wry WebView module, and OXC + QuickJS bridge.</p>
    </div>
    <span class="prism-card-link">Explore architecture →</span>
  </a>
  <a class="prism-card" href="/guide/reactivity-and-jsx">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Reactivity & JSX</span><span class="prism-card-badge">DX</span></div>
      <p class="prism-card-desc">Use fine-grained Signals, computed values, reactive lists, and JSX via prism.h() with zero build config.</p>
    </div>
    <span class="prism-card-link">Learn reactivity →</span>
  </a>
  <a class="prism-card" href="/guide/frontend-frameworks">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Frontend Frameworks</span><span class="prism-card-badge">Opt-in</span></div>
      <p class="prism-card-desc">Use React-shaped or Vue-shaped APIs while keeping the native Prism SDK as the default.</p>
    </div>
    <span class="prism-card-link">Read compatibility guide →</span>
  </a>
  <a class="prism-card" href="/guide/multi-file-apps">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Multi-file Apps</span><span class="prism-card-badge">Structure</span></div>
      <p class="prism-card-desc">Organize a Prism app under src/ with reference-based modules, reusable components, and service boundaries.</p>
    </div>
    <span class="prism-card-link">Structure an app →</span>
  </a>
  <a class="prism-card" href="/guide/animations">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">120fps Animations</span><span class="prism-card-badge">Motion</span></div>
      <p class="prism-card-desc">Native Rust spring physics, hover transitions, and automatic Flexbox layout bounds animations.</p>
    </div>
    <span class="prism-card-link">Animate UI →</span>
  </a>
  <a class="prism-card" href="/guide/plugins">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Plugin Ecosystem</span><span class="prism-card-badge">Extensibility</span></div>
      <p class="prism-card-desc">Use built-in native system/crypto plugins or register custom Rust and TypeScript plugins.</p>
    </div>
    <span class="prism-card-link">Build plugins →</span>
  </a>
  <a class="prism-card" href="/cli/packaging">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Packaging & Installers</span><span class="prism-card-badge">Ship</span></div>
      <p class="prism-card-desc">Build ~11.6 MB (~5.6 MB UPX) single-file executables, standalone Windows installers, macOS .app/.dmg, and Linux AppDir/.deb.</p>
    </div>
    <span class="prism-card-link">Package apps →</span>
  </a>
</div>
