import { theme } from "../theme";
import { components } from "../components";
import { services } from "../services";

export function createRuntimeScreen(log) {
  const output = prism.ui.text("Ready. Runtime diagnostics are idle.", { height: 48, fontSize: 12, color: theme.muted });
  const activity = prism.ui.scroll({ flexGrow: 1, flexDirection: "column", gap: 7, padding: 10, backgroundColor: "#0d141f", borderRadius: 8 });
  const record = (message, tone = "muted") => activity.append(prism.ui.text(new Date().toLocaleTimeString() + "  " + message, { height: 20, fontSize: 11, color: theme[tone] || theme.muted }));
  const inspect = () => services.inspectRuntime(output, record);
  return components.card("Runtime, network & extensibility", "fetch · WebSocket · timers · updater · plugins · test harness · inspector", [
    components.row([
      components.button("fetch GitHub Zen", async () => { try { const response = await fetch("https://api.github.com/zen", { headers: { "User-Agent": "Prism-API-Showcase" } }); output.setText("fetch status=" + response.status + "\n" + await response.text()); record("fetch() completed", "mint"); } catch (error) { output.setText("fetch error: " + error.message); } }),
      components.button("WebSocket", () => { const socket = new WebSocket("wss://echo.websocket.events"); socket.onopen = () => { socket.send("Prism WebSocket test"); record("WebSocket opened", "mint"); }; socket.onmessage = (event) => { output.setText("WebSocket message -> " + event.data); socket.close(); }; socket.onerror = () => output.setText("WebSocket connection failed"); }),
      components.button("plugins", () => { prism.plugins.register("showcase", { ping: (value) => "pong:" + value }, "1.0.0"); output.setText("plugins.list() -> " + prism.plugins.list().map((plugin) => plugin.name).join(", ") + "\ninvoke() -> " + prism.plugins.invoke("showcase", "ping", "prism")); }),
      components.button("crypto + system", () => { const uuid = prism.plugins.invoke("crypto", "uuid"); const hash = prism.plugins.invoke("crypto", "hash", { input: "Prism" }); const info = prism.plugins.invoke("system", "info"); output.setText("crypto.uuid() -> " + uuid + "\ncrypto.hash() -> " + hash + "\nsystem.info() -> " + JSON.stringify(info)); }),
      components.button("runtime inspector", inspect),
      components.button("snapshot + a11y", () => { prism.test.layout(1180, 760); output.setText("snapshot() -> " + prism.test.snapshot().length + " paint items\na11yTree() -> " + prism.test.a11yTree().length + " semantic nodes"); }),
      components.button("assertThrows + wait", async () => { const assertThrows = prism.test.assertThrows || ((fn) => { try { fn(); } catch (_) { return; } throw new Error("Expected function to throw"); }); const wait = prism.test.wait || ((ms = 0) => new Promise((resolve) => setTimeout(resolve, ms))); assertThrows(() => { throw new Error("expected"); }); output.setText("assertThrows() passed\nwait(100) pending..."); await wait(100); output.setText("assertThrows() passed\nwait(100) resolved"); }),
    ]),
    output,
    components.heading("Explicit native actions"),
    components.row([
      components.button("secrets keychain", () => { prism.secrets.set("prism-showcase", "demo", "stored-by-user-action"); output.setText("secrets.get() -> " + prism.secrets.get("prism-showcase", "demo") + "\ndelete() -> " + prism.secrets.delete("prism-showcase", "demo")); }),
      components.button("deepLink.register", () => { prism.deepLink.register("prismshowcase"); output.setText("Registered prismshowcase://"); }),
      components.button("deepLink.unregister", () => { prism.deepLink.unregister("prismshowcase"); output.setText("Unregistered prismshowcase://"); }),
      components.button("autostart status", () => output.setText("autostart.isEnabled() -> " + prism.autostart.isEnabled("Prism API Showcase"))),
      components.button("autostart toggle", () => { const name = "Prism API Showcase"; const enabled = prism.autostart.isEnabled(name); if (enabled) prism.autostart.disable(name); else prism.autostart.enable(name); output.setText("autostart " + (enabled ? "disabled" : "enabled")); }),
      components.button("events.emit", () => { prism.events.emit("showcase-ping", { source: "api-showcase", at: new Date().toISOString() }); record("events.emit(showcase-ping)", "cyan"); }),
      components.button("updater.check", async () => { try { const update = await prism.updater.check("https://example.com/prism-update.json"); output.setText("available=" + update.available + " latest=" + update.latestVersion + " signed=" + update.signatureVerified); } catch (error) { output.setText("Expected signed-manifest check result -> " + error.message); record("updater.check rejected unsigned/invalid manifest", "amber"); } }),
    ]),
    components.heading("Activity stream"),
    activity,
  ]);
}
