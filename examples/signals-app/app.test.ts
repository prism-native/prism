import { formatGreeting } from "./helper";
import "@prism-native/plugins";

const { signal, computed, h, ui, test } = prism;

test.run("signals and computed update reactively", () => {
  const count = signal(2);
  const doubled = computed(() => count() * 2);
  test.assertEqual(doubled(), 4);
  count.set(7);
  test.assertEqual(doubled(), 14);
});

test.run("headless Taffy Flexbox layout computes exact rects", () => {
  const btn = ui.button("Click", { width: 160, height: 44 });
  const root = ui.box({ width: "100%", height: "100%", padding: 20 }, [btn]);
  ui.mount(root);
  test.layout(800, 600);

  const rect = test.getRect(btn);
  test.assert(rect !== null, "button rect should exist");
  test.assertEqual(rect.x, 20);
  test.assertEqual(rect.y, 20);
  test.assertEqual(rect.width, 160);
  test.assertEqual(rect.height, 44);
});

test.run("simulated click and text input update reactive UI", () => {
  const clicked = signal(0);
  const typed = signal("");

  const btn = h("button", { onClick: () => clicked.update((c) => c + 1) }, "Go");
  const inp = h("input", { onChange: (v) => typed.set(v) });
  ui.mount(h("box", { style: { width: "100%", height: "100%" } }, btn, inp));

  test.click(btn);
  test.click(btn);
  test.assertEqual(clicked(), 2, "click count");

  test.type(inp, "Hello Prism");
  test.assertEqual(typed(), "Hello Prism", "typed text");

  test.layout(640, 480);
  const snap = test.snapshot();
  test.assert(snap.length >= 3, "snapshot should contain mounted elements");
});

test.run("accessibility tree and RTL layout mirroring work", () => {
  const a = h("button", { ariaLabel: "First Action", style: { width: 100, height: 40 } }, "A");
  const b = h("button", { ariaLabel: "Second Action", style: { width: 100, height: 40 } }, "B");
  ui.mount(h("box", { style: { width: 400, height: 100, flexDirection: "row", direction: "rtl" } }, a, b));
  test.layout(400, 100);

  const rectA = test.getRect(a);
  const rectB = test.getRect(b);
  test.assert(rectA.x > rectB.x, "RTL row should place first item to the right of second item");

  const a11y = test.a11yTree();
  const btnNode = a11y.find((n) => n.name === "First Action");
  test.assert(btnNode && btnNode.role === "Button", "a11y tree should expose Button role and ariaLabel");
});

test.run("native Rust plugins and JS plugins work via prism.plugins", () => {
  const sysInfo = prism.plugins.invoke("system", "info");
  test.assert(typeof sysInfo.os === "string" && sysInfo.cpus >= 1, "system.info should return os and cpus");

  const id1 = prism.plugins.invoke("crypto", "uuid");
  const id2 = prism.plugins.invoke("crypto", "uuid");
  test.assert(id1.length === 36 && id1 !== id2, "crypto.uuid should generate unique UUIDs");

  const digest = prism.plugins.invoke("crypto", "hash", "prism");
  test.assertEqual(digest.length, 16, "crypto.hash should return 16-char hex digest");

  prism.plugins.register("greeter", {
    hello: (name) => "Hello, " + name + "!",
  });
  test.assertEqual(prism.plugins.invoke("greeter", "hello", "World"), "Hello, World!");

  const names = prism.plugins.list().map((p) => p.name);
  test.assert(names.includes("system") && names.includes("crypto") && names.includes("greeter"), "all plugins listed");
});

test.run("OS paths, theme, embedded SQLite (prism.db), and desktop APIs work", () => {
  test.assert(prism.path.temp().length > 0, "prism.path.temp() should return a directory");
  test.assertEqual(prism.path.join("a", "b", "c.txt"), "a/b/c.txt", "prism.path.join");
  const theme = prism.theme.current();
  test.assert(theme === "dark" || theme === "light", "prism.theme.current() should be dark or light");

  // Embedded SQLite (:memory:) CRUD
  const db = prism.db.open(":memory:");
  db.execute("CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL, score INTEGER)");
  const inserted = db.execute("INSERT INTO notes (title, score) VALUES (?1, ?2)", ["Prism", 100]);
  test.assertEqual(inserted, 1, "one row inserted");
  const rows = db.query("SELECT title, score FROM notes WHERE score >= ?1", [50]);
  test.assertEqual(rows.length, 1, "one row queried");
  test.assertEqual(rows[0].title, "Prism", "row title");
  test.assertEqual(rows[0].score, 100, "row score");
  test.assertEqual(db.close(), true, "db.close() should return true");

  // Verify Phase 11-13 desktop API surfaces exist
  test.assertEqual(typeof WebSocket, "function", "global WebSocket constructor");
  test.assertEqual(typeof prism.tray.create, "function", "prism.tray.create");
  test.assertEqual(typeof prism.notifications.show, "function", "prism.notifications.show");
  test.assertEqual(typeof prism.globalShortcut.register, "function", "prism.globalShortcut.register");
  test.assertEqual(typeof prism.secrets.get, "function", "prism.secrets.get");
  test.assertEqual(typeof prism.autostart.isEnabled, "function", "prism.autostart.isEnabled");
  test.assertEqual(typeof prism.deepLink.register, "function", "prism.deepLink.register");
  test.assertEqual(typeof prism.power.preventSleep, "function", "prism.power.preventSleep");
  test.assertEqual(typeof prism.menu.popup, "function", "prism.menu.popup");
});

test.run("native multi-file ES module imports and onContextMenu work", () => {
  test.assertEqual(formatGreeting("Prism"), "Hello from ES module, Prism!");

  let rightClickedAt: { x: number; y: number } | null = null;
  const card = h("box", {
    style: { width: 120, height: 60 },
    onContextMenu: (pos) => {
      rightClickedAt = pos;
    },
  });
  const handled = (prism as any)._dispatchContextMenu(card.id, 42, 84);
  test.assertEqual(handled, true, "onContextMenu should be handled");
  test.assert(rightClickedAt !== null && rightClickedAt.x === 42 && rightClickedAt.y === 84, "coordinates passed");

  const autoBtn = ui.button("UI & Signals", { height: 32, paddingX: 14, fontSize: 13 });
  const autoBadge = ui.badge("v" + prism.app.version(), { height: 24, paddingX: 10, fontSize: 12 });
  ui.mount(ui.box({ width: 600, height: 100, flexDirection: "row", gap: 8 }, [autoBtn, autoBadge]));
  test.layout(600, 100);
  const btnRect = test.getRect(autoBtn);
  const badgeRect = test.getRect(autoBadge);
  test.assert(btnRect !== null && btnRect.width > 90, "auto-width button should fit its full label");
  test.assert(badgeRect !== null && badgeRect.width > 55, "auto-width badge should fit its full label");
});

test.run("official plugins in plugins/ (logger, store, cache, i18n, markdown, commands) work", () => {
  const registered = prism.plugins.list().map((p) => p.name);
  for (const name of ["logger", "store", "cache", "i18n", "markdown", "commands"]) {
    test.assert(registered.includes(name), `plugin '${name}' should be registered`);
  }

  // logger
  prism.plugins.invoke("logger", "clear");
  prism.plugins.invoke("logger", "info", { message: "booted", context: { port: 3000 } });
  const logs = prism.plugins.invoke("logger", "history");
  test.assertEqual(logs.length, 1, "logger history count");
  test.assertEqual(logs[0].message, "booted", "logger entry message");

  // store
  prism.plugins.invoke("store", "set", { key: "prefs", value: { theme: "dark", zoom: 1 } });
  const patched = prism.plugins.invoke("store", "patch", { key: "prefs", value: { zoom: 1.25 } });
  test.assertEqual(patched.theme, "dark", "store.patch keeps existing keys");
  test.assertEqual(patched.zoom, 1.25, "store.patch updates patched key");
  prism.plugins.invoke("store", "delete", "prefs");

  // cache
  prism.plugins.invoke("cache", "clear");
  prism.plugins.invoke("cache", "set", { key: "user:1", value: { name: "Ada" }, ttlMs: 60000 });
  const cached = prism.plugins.invoke("cache", "get", "user:1");
  test.assertEqual(cached.name, "Ada", "cache hit returns stored object");
  test.assertEqual(prism.plugins.invoke("cache", "stats").hits, 1, "cache records hit");

  // i18n
  prism.plugins.invoke("i18n", "load", {
    locale: "en",
    messages: { nav: { welcome: "Welcome, {name}!" } },
    fallback: true,
  });
  prism.plugins.invoke("i18n", "load", {
    locale: "sw",
    messages: { nav: { welcome: "Karibu, {name}!" } },
  });
  prism.plugins.invoke("i18n", "setLocale", "sw");
  test.assertEqual(
    prism.plugins.invoke("i18n", "t", { key: "nav.welcome", params: { name: "Prism" } }),
    "Karibu, Prism!",
    "i18n translates and interpolates params"
  );

  // markdown -> GPU UI tree
  const blocks = prism.plugins.invoke("markdown", "parse", "# Title\n- Fast\n- Native\n```ts\nconst x = 1;\n```");
  test.assertEqual(blocks.length, 3, "markdown parses heading, list, code");
  const mdEl = prism.plugins.invoke("markdown", "render", "# Hello Markdown\n- Item A");
  ui.mount(ui.box({ width: 500, height: 300 }, [mdEl]));
  test.layout(500, 300);
  const mdRect = test.getRect(mdEl);
  test.assert(mdRect !== null && mdRect.height > 40, "markdown.render mounts valid GPU UI elements");

  // commands
  let ranCommand = 0;
  prism.plugins.invoke("commands", "register", {
    id: "build.release",
    title: "Build Release Package",
    category: "Build",
    handler: (n: number) => {
      ranCommand += n;
      return ranCommand;
    },
  });
  const matches = prism.plugins.invoke("commands", "search", "rel pkg");
  test.assertEqual(matches.length, 1, "commands.search fuzzy matches subsequence");
  test.assertEqual(prism.plugins.invoke("commands", "run", { id: "build.release", args: 5 }), 5, "commands.run executes handler");
});

test.run("Phase 14 & 15 APIs (crypto, canvas, screen, fonts, network, archive, audio, streaming process) work", () => {
  // Standard FIPS 180-4 SHA-256 & RFC 2104 HMAC-SHA256 & CSPRNG
  test.assertEqual(
    prism.crypto.sha256("abc"),
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "SHA-256('abc') matches FIPS 180-4 vector"
  );
  test.assertEqual(
    prism.crypto.hmacSha256("key", "The quick brown fox jumps over the lazy dog"),
    "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8",
    "HMAC-SHA256 matches RFC vector"
  );
  const randHex = prism.crypto.randomBytes(16);
  test.assertEqual(randHex.length, 32, "16 CSPRNG bytes -> 32 hex chars");
  const uuid = prism.crypto.uuid();
  test.assert(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(uuid), "CSPRNG UUID v4 format");

  // Extended env & events.once
  test.assert(prism.env.cpus() >= 1, "prism.env.cpus() >= 1");
  test.assert(prism.env.family().length > 0, "prism.env.family()");
  test.assert(prism.env.locale().length > 0, "prism.env.locale()");

  let onceCount = 0;
  prism.events.once("custom-once", () => {
    onceCount++;
  });
  prism.events.emit("custom-once");
  prism.events.emit("custom-once");
  test.assertEqual(onceCount, 1, "prism.events.once fires only once");

  // GPU 2D Vector Canvas primitive
  const chart = ui.canvas({
    style: { width: 320, height: 140 },
    commands: [
      { type: "rect", x: 10, y: 80, width: 28, height: 50, color: "#38bdf8", radius: 4 },
      { type: "circle", cx: 90, cy: 60, r: 16, color: "#34d399" },
      { type: "line", x1: 120, y1: 110, x2: 260, y2: 30, thickness: 3, color: "#f59e0b" },
      { type: "text", x: 12, y: 12, text: "120fps GPU Canvas", color: "#f8fafc", fontSize: 13 },
    ],
  });
  chart.setAriaLabel("Metrics Chart");
  ui.mount(ui.box({ width: 400, height: 200, padding: 10 }, [chart]));
  test.layout(400, 200);
  const chartRect = test.getRect(chart);
  test.assert(chartRect !== null && chartRect.width === 320 && chartRect.height === 140, "canvas layout dimensions");
  const canvasA11y = test.a11yTree().find((n) => n.name === "Metrics Chart");
  test.assert(canvasA11y !== undefined && canvasA11y.role === "Canvas", "canvas exposes Canvas semantic role");

  // Screen, fonts, network, archive, audio, shell.trash, process.spawn, window.center surfaces
  test.assert(Array.isArray(prism.screen.displays()), "prism.screen.displays() returns array");
  test.assert(Array.isArray(prism.fonts.families()), "prism.fonts.families() returns array");
  test.assertEqual(typeof prism.network.isOnline(), "boolean", "prism.network.isOnline() returns boolean");
  test.assertEqual(typeof prism.archive.zip, "function", "prism.archive.zip");
  test.assertEqual(typeof prism.archive.unzip, "function", "prism.archive.unzip");
  test.assertEqual(typeof prism.audio.play, "function", "prism.audio.play");
  test.assertEqual(typeof prism.shell.trash, "function", "prism.shell.trash");
  test.assertEqual(typeof prism.process.spawn, "function", "prism.process.spawn");
  test.assertEqual(typeof prism.window.center, "function", "prism.window.center");
});
