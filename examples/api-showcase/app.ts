const {
  box, scroll, text, button, input, textarea, select, image, webview,
  checkbox, switch: toggleSwitch, slider, progress, divider, badge, tabs, mount,
} = prism.ui;

const C = {
  ink: "#e9edf5", muted: "#8994a8", faint: "#5d6a80", bg: "#0b1018",
  panel: "#111925", panel2: "#162131", line: "#263449", cyan: "#63d8ff",
  mint: "#8ff0c8", amber: "#ffc978", rose: "#ff8f9c",
};
const cardStyle = {
  flexDirection: "column" as const, gap: 12, padding: 18, backgroundColor: C.panel,
  borderColor: C.line, borderWidth: 1, borderRadius: 12,
};
const labelStyle = { height: 18, fontSize: 11, color: C.faint };
const titleStyle = { height: 27, fontSize: 17, color: C.ink };
const smallButton = { height: 32, paddingX: 12, backgroundColor: C.panel2, hoverBackgroundColor: "#22334b", borderColor: C.line, borderWidth: 1, borderRadius: 7, color: C.ink, fontSize: 12 };

const activity = scroll({ flexGrow: 1, flexDirection: "column", gap: 7, padding: 10, backgroundColor: "#0d141f", borderRadius: 8 });
function log(message, tone = C.muted) {
  activity.append(text(new Date().toLocaleTimeString() + "  " + message, { height: 20, fontSize: 11, color: tone }));
}
log("showcase mounted — select a surface to explore", C.mint);

const signalCount = prism.signal(3);
const signalName = prism.signal("Prism");
const computedLabel = prism.computed(() => signalName() + " / count " + signalCount());
const counterLabel = text(() => "signal() → " + signalCount() + "   •   computed() → " + computedLabel(), { height: 24, fontSize: 13, color: C.cyan });
const progressValue = prism.signal(42);
const timerLabel = text("setInterval: waiting…", { height: 22, fontSize: 12, color: C.amber });
let ticks = 0;
setInterval(() => { ticks += 1; timerLabel.setText("setInterval: tick " + ticks + "  •  queueMicrotask is ready"); }, 1000);
queueMicrotask(() => log("queueMicrotask completed", C.amber));

const uiPanel = box({ ...cardStyle, flexGrow: 1 }, [
  text("UI primitives + fine-grained reactivity", titleStyle),
  text("box · text · button · input · textarea · select · checkbox · switch · slider · progress · badge · divider · tabs · scroll · image · webview", labelStyle),
  divider({ backgroundColor: C.line }),
  text("Signals", { height: 18, fontSize: 12, color: C.mint }),
  input({ value: () => signalName(), placeholder: "Update signal name", style: { height: 34 }, onChange: (v) => signalName.set(v || "Prism") }),
  counterLabel,
  box({ flexDirection: "row", gap: 8 }, [
    button("signal.update()", smallButton, () => signalCount.update((n) => n + 1)),
    button("set()", smallButton, () => signalCount.set(0)),
    badge("effect() active", { backgroundColor: "#12352d", color: C.mint }),
  ]),
  divider({ backgroundColor: C.line }),
  text("Controls", { height: 18, fontSize: 12, color: C.mint }),
  textarea({ placeholder: "textarea({ onChange })", style: { height: 52 }, onChange: (v) => log("textarea changed: " + v.slice(0, 24)) }),
  select({ options: ["QuickJS + OXC", "wgpu + SDF", "Taffy Flexbox"], onChange: (v) => log("select → " + v, C.cyan) }),
  checkbox({ label: "checkbox({ checked, onChange })", checked: true, onChange: (v) => log("checkbox → " + v) }),
  toggleSwitch({ label: "switch({ checked, onChange })", checked: true, onChange: (v) => log("switch → " + v) }),
  slider({ min: 0, max: 100, value: () => progressValue(), style: { width: "100%", accentColor: C.cyan }, onChange: (v) => progressValue.set(Math.round(v)) }),
  progress({ value: () => progressValue(), max: 100, style: { width: "100%", height: 9, accentColor: C.mint } }),
  box({ flexDirection: "row", gap: 7, flexWrap: "wrap" }, [
    badge("reactive", { backgroundColor: "#12352d", color: C.mint }),
    badge("GPU-native", { backgroundColor: "#14344a", color: C.cyan }),
    badge(() => "progress " + progressValue() + "%", { backgroundColor: "#44331a", color: C.amber }),
  ]),
  image({ src: "https://raw.githubusercontent.com/georgedimitrov/prism/main/docs/public/favicon.svg", style: { width: 36, height: 36, objectFit: "contain" } }),
  button("webview escape hatch → open docs", smallButton, () => prism.openUrl("https://github.com/georgedimitrov/prism")),
]);

const fsResult = text("No filesystem action yet.", { height: 42, fontSize: 12, color: C.muted });
function inspectFile() {
  const path = prism.dialog.openFile("Pick a text file"); if (!path) return;
  const stat = prism.fs.stat(path); fsResult.setText(path + "\n" + stat.size + " bytes • file=" + stat.isFile); log("fs.stat/readText → " + path, C.mint);
  try { fsResult.setText(path + "\n" + stat.size + " bytes • " + prism.fs.readText(path).slice(0, 90)); } catch (e) { log("readText failed: " + e.message, C.rose); }
}
const storageValue = text("storage.keys() → " + prism.storage.keys().join(", "), { height: 20, fontSize: 11, color: C.muted });
const nativePanel = box({ ...cardStyle, flexGrow: 1 }, [
  text("Native OS bridge", titleStyle),
  text("Dialogs, filesystem, paths, clipboard, storage, SQLite, notifications, tray, hotkeys, windows, process and app lifecycle.", labelStyle),
  divider({ backgroundColor: C.line }),
  box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, [
    button("openFile + fs.readText", smallButton, inspectFile),
    button("openFolder + readDir", smallButton, () => { const p = prism.dialog.openFolder("Pick a folder"); if (p) { fsResult.setText(p + "\n" + prism.fs.readDir(p).slice(0, 8).join("  ")); log("fs.readDir → " + p, C.mint); } }),
    button("saveFile + writeText", smallButton, () => { const p = prism.dialog.saveFile("Save Prism note"); if (p && prism.fs.writeText(p, "Hello from Prism API Showcase\n")) log("fs.writeText → " + p, C.mint); }),
    button("native alert", smallButton, () => prism.dialog.alert("Prism API", "This is a native dialog.")),
    button("clipboard round-trip", smallButton, () => { prism.clipboard.writeText("Prism clipboard API"); fsResult.setText("clipboard.readText() → " + prism.clipboard.readText()); }),
  ]),
  fsResult,
  divider({ backgroundColor: C.line }),
  storageValue,
  box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, [
    button("storage.set", smallButton, () => { prism.storage.set("lastAction", new Date().toISOString()); storageValue.setText("storage.keys() → " + prism.storage.keys().join(", ")); log("storage.set/get/keys", C.cyan); }),
    button("path helpers", smallButton, () => fsResult.setText("home: " + prism.path.home() + "\ndocuments: " + prism.path.documents() + "\njoined: " + prism.path.join("prism", "showcase.db"))),
    button("SQLite :memory:", smallButton, () => { const db = prism.db.open(":memory:"); db.execute("CREATE TABLE demo (name TEXT, score INTEGER)"); db.execute("INSERT INTO demo VALUES (?1, ?2)", ["Prism", 100]); fsResult.setText("db.query() → " + JSON.stringify(db.query("SELECT * FROM demo"))); db.close(); }),
    button("process.run", smallButton, () => { const r = prism.process.run("where", ["prism"]); fsResult.setText("process.run status=" + r.status + "\n" + r.stdout.slice(0, 120)); }),
    button("notify", smallButton, () => prism.notifications.show({ title: "Prism Showcase", body: "Native notification API works." })),
    button("fs lifecycle", smallButton, () => { const dir = prism.path.join(prism.path.temp(), "prism-showcase"); const a = prism.path.join(dir, "a.txt"); const b = prism.path.join(dir, "b.txt"); const c = prism.path.join(dir, "c.txt"); prism.fs.mkdir(dir); prism.fs.writeBytes(a, "SGVsbG8gUHJpc20="); prism.fs.copy(a, b); prism.fs.rename(b, c); fsResult.setText("readBytes() → " + prism.fs.readBytes(c) + "\nexists/stat → " + prism.fs.exists(c) + " / " + prism.fs.stat(c).size + " bytes"); prism.fs.remove(a); prism.fs.remove(c); }),
  ]),
  divider({ backgroundColor: C.line }),
  box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, [
    button("window controls", smallButton, () => { prism.window.setTitle("Prism API Showcase • active"); prism.window.focus(); log("window.setTitle/focus", C.cyan); }),
    button("window geometry", smallButton, () => { prism.window.setSize(1180, 760); prism.window.setPosition(80, 80); prism.window.setResizable(true); prism.window.show(); log("window.setSize/setPosition/setResizable/show", C.cyan); }),
    button("tray.create", smallButton, () => { prism.tray.create({ tooltip: "Prism Showcase", items: [{ id: "show", label: "Show window" }] }); prism.tray.setTooltip("Prism Showcase • running"); log("tray.create/setTooltip", C.mint); }),
    button("global shortcut", smallButton, () => { prism.globalShortcut.register("Ctrl+Shift+P", () => prism.window.show()); log("globalShortcut.register Ctrl+Shift+P", C.mint); }),
    button("menu.popup", smallButton, () => prism.menu.popup([{ id: "copy", label: "Copy" }, { id: "about", label: "About Prism" }])),
    button("timer cancel", smallButton, () => { const id = setTimeout(() => log("cancelled timer fired unexpectedly", C.rose), 2500); clearTimeout(id); log("setTimeout → clearTimeout", C.amber); }),
    button("prevent sleep", smallButton, () => { prism.power.preventSleep(true); log("power.preventSleep(true)", C.amber); }),
  ]),
]);

const runtimeResult = text("Ready. Plugin registry and diagnostics are idle.", { height: 48, fontSize: 12, color: C.muted });
function inspectRuntime() {
  prism.test.layout(1180, 760);
  const snapshot = prism.test.snapshot();
  const a11y = prism.test.a11yTree();
  const plugins = prism.plugins.list();
  runtimeResult.setText(
    "Runtime inspector\n" +
    "paint items=" + snapshot.length + " • a11y nodes=" + a11y.length + " • plugins=" + plugins.length +
    "\nOS=" + prism.env.os() + " • theme=" + prism.theme.current() + " • storage keys=" + prism.storage.keys().length
  );
  log("diagnostics: snapshot/a11y/plugins/storage inspected", C.cyan);
}
const runtimePanel = box({ ...cardStyle, flexGrow: 1 }, [
  text("Runtime, network & extensibility", titleStyle),
  text("fetch · WebSocket · timers · updater · plugins · deep links · secrets · autostart · test harness · app/window lifecycle", labelStyle),
  divider({ backgroundColor: C.line }),
  box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, [
    button("fetch GitHub Zen", smallButton, async () => { runtimeResult.setText("fetch() pending…"); try { const r = await fetch("https://api.github.com/zen", { headers: { "User-Agent": "Prism-API-Showcase" } }); runtimeResult.setText("fetch status=" + r.status + "\n" + await r.text()); log("fetch() completed", C.mint); } catch (e) { runtimeResult.setText("fetch error: " + e.message); } }),
    button("WebSocket echo", smallButton, () => { try { const ws = new WebSocket("wss://echo.websocket.events"); ws.onopen = () => { ws.send("Hello from Prism"); runtimeResult.setText("WebSocket OPEN → sent greeting"); }; ws.onmessage = (e) => runtimeResult.setText("WebSocket message → " + e.data); ws.onerror = (e) => runtimeResult.setText("WebSocket error → " + e.message); ws.onclose = () => log("WebSocket closed", C.muted); } catch (e) { runtimeResult.setText("WebSocket error: " + e.message); } }),
    button("plugins.list + register", smallButton, () => { prism.plugins.register("showcase", { ping: (v) => "pong:" + v }, "1.0.0"); const list = prism.plugins.list(); const pong = prism.plugins.invoke("showcase", "ping", "prism"); runtimeResult.setText("plugins.list() → " + list.map((p) => p.name + "@" + p.version).join(", ") + "\ninvoke() → " + pong); }),
    button("test snapshot + a11y", smallButton, () => { prism.test.layout(1180, 760); runtimeResult.setText("snapshot() → " + prism.test.snapshot().length + " paint items\na11yTree() → " + prism.test.a11yTree().length + " semantic nodes"); }),
    button("runtime inspector", smallButton, inspectRuntime),
    button("assertThrows + wait", smallButton, async () => { const assertThrows = prism.test.assertThrows || ((fn) => { try { fn(); } catch (_) { return; } throw new Error("Expected function to throw"); }); const wait = prism.test.wait || ((ms = 0) => new Promise((resolve) => setTimeout(resolve, ms))); assertThrows(() => { throw new Error("expected"); }); runtimeResult.setText("assertThrows() passed\nwait(100) pending…"); await wait(100); runtimeResult.setText("assertThrows() passed\nwait(100) resolved without blocking the render loop"); }),
    button("app version + OS", smallButton, () => runtimeResult.setText("app.version() → " + prism.app.version() + "\nenv.os() → " + prism.env.os() + "\ntheme.current() → " + prism.theme.current())),
  ]),
  runtimeResult,
  divider({ backgroundColor: C.line }),
  text("Explicit native actions", { height: 18, fontSize: 12, color: C.rose }),
  box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, [
    button("secrets keychain", smallButton, () => { prism.secrets.set("prism-showcase", "demo", "stored-by-user-action"); runtimeResult.setText("secrets.get() → " + prism.secrets.get("prism-showcase", "demo") + "\nsecrets.delete() → " + prism.secrets.delete("prism-showcase", "demo")); }),
    button("deepLink.register", smallButton, () => { prism.deepLink.register("prismshowcase"); runtimeResult.setText("Registered prismshowcase:// and waiting for onOpen()."); }),
    button("autostart status", smallButton, () => runtimeResult.setText("autostart.isEnabled() → " + prism.autostart.isEnabled("Prism API Showcase") + "\nEnable/disable is intentionally manual in source.")),
    button("updater.check example.com", smallButton, async () => { try { const u = await prism.updater.check("https://example.com/prism-update.json"); runtimeResult.setText("updater.check() → available=" + u.available + " latest=" + u.latestVersion); } catch (e) { runtimeResult.setText("updater.check error → " + e.message); } }),
  ]),
  divider({ backgroundColor: C.line }),
  text("Activity stream", { height: 18, fontSize: 12, color: C.mint }),
  activity,
]);

const panels = { ui: uiPanel, native: nativePanel, runtime: runtimePanel };
function showPanel(id) { Object.keys(panels).forEach((key) => panels[key].setVisible(key === id)); }
const nav = tabs({ items: [{ id: "ui", label: "UI & Signals" }, { id: "native", label: "Native OS" }, { id: "runtime", label: "Runtime & Plugins" }], activeId: "ui", onChange: showPanel });
prism.app.onMenu((id) => { if (id === "nav.ui" || id === "nav.native" || id === "nav.runtime") { const key = id.slice(4); nav.setActive(key); showPanel(key); } if (id === "app.about") prism.dialog.alert("Prism API Showcase", "A living tour of the native GPU desktop runtime."); if (id === "app.quit") prism.app.quit(); });
prism.theme.onChange((theme) => log("theme.onChange → " + theme, C.amber));
prism.deepLink.onOpen((url) => { runtimeResult.setText("deepLink.onOpen() → " + url); log("deep link received", C.cyan); });
prism.window.onResize((size) => log("window.onResize → " + size.width + "×" + size.height, C.muted));
prism.window.onFileDrop((path) => { fsResult.setText("window.onFileDrop() → " + path); log("file dropped → " + path, C.mint); });
prism.app.onShortcut("Ctrl+Shift+L", () => log("app.onShortcut Ctrl+Shift+L", C.cyan));

mount(box({ width: "100%", height: "100%", flexDirection: "column", padding: 24, gap: 16, backgroundColor: C.bg }, [
  box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
    box({ flexDirection: "column", gap: 4 }, [text("PRISM / API CONTROL ROOM", { height: 30, fontSize: 23, color: C.ink }), text("Every surface, one native window", { height: 19, fontSize: 12, color: C.muted })]),
    box({ flexDirection: "row", gap: 8, alignItems: "center" }, [badge("v" + prism.app.version(), { backgroundColor: "#14344a", color: C.cyan }), badge(prism.env.os().toUpperCase(), { backgroundColor: "#12352d", color: C.mint })]),
  ]),
  nav,
  box({ flexDirection: "row", gap: 16, flexGrow: 1 }, [uiPanel, nativePanel, runtimePanel]),
]));

showPanel("ui");
log("Prism API Showcase mounted.", C.mint);
