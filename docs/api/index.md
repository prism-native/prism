# API Reference

All Prism runtime APIs are available on the global `prism` object, plus standard globals (`console`, `fetch`, `setTimeout`, `clearTimeout`, `setInterval`, `clearInterval`, `queueMicrotask`). Full TypeScript definitions are shipped in `prism.d.ts`.

<div class="prism-card-grid">
  <a class="prism-card" href="/api/ui-primitives">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">UI Primitives & Elements</span><span class="prism-card-badge">prism.ui</span></div>
      <p class="prism-card-desc">All 17 primitives (box, scroll, input, textarea, select, slider, image, canvas, etc.), element methods, and prism.h().</p>
    </div>
    <span class="prism-card-link">View UI API →</span>
  </a>
  <a class="prism-card" href="/api/native-os">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Native OS & Storage</span><span class="prism-card-badge">OS Bridge</span></div>
      <p class="prism-card-desc">dialogs, fs, SQLite, tray, keychain, crypto, network, archives, audio, screen, fonts, streaming processes, clipboard, window, and app.</p>
    </div>
    <span class="prism-card-link">View OS API →</span>
  </a>
  <a class="prism-card" href="/api/async-and-http">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Async, Fetch & Updater</span><span class="prism-card-badge">Async</span></div>
      <p class="prism-card-desc">Timers, Promise microtasks, non-blocking HTTPS fetch() with allowlists, and prism.updater.check().</p>
    </div>
    <span class="prism-card-link">View Async API →</span>
  </a>
  <a class="prism-card" href="/api/plugins-and-test">
    <div>
      <div class="prism-card-head"><span class="prism-card-title">Plugins & Test Harness</span><span class="prism-card-badge">Extensible</span></div>
      <p class="prism-card-desc">prism.plugins.{register, list, invoke} and the prism.test headless layout & a11y testing API.</p>
    </div>
    <span class="prism-card-link">View Plugins & Test →</span>
  </a>
</div>
