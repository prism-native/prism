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
      components.button("plugins", () => { prism.plugins.register("showcase", { ping: (value) => "pong:" + value }, "1.0.0"); output.setText("plugins.list() → " + prism.plugins.list().map((plugin) => plugin.name).join(", ") + "\ninvoke() → " + prism.plugins.invoke("showcase", "ping", "prism")); }),
      components.button("runtime inspector", inspect),
      components.button("snapshot + a11y", () => { prism.test.layout(1180, 760); output.setText("snapshot() → " + prism.test.snapshot().length + " paint items\na11yTree() → " + prism.test.a11yTree().length + " semantic nodes"); }),
      components.button("assertThrows + wait", async () => { const assertThrows = prism.test.assertThrows || ((fn) => { try { fn(); } catch (_) { return; } throw new Error("Expected function to throw"); }); const wait = prism.test.wait || ((ms = 0) => new Promise((resolve) => setTimeout(resolve, ms))); assertThrows(() => { throw new Error("expected"); }); output.setText("assertThrows() passed\nwait(100) pending…"); await wait(100); output.setText("assertThrows() passed\nwait(100) resolved"); }),
    ]),
    output,
    components.heading("Explicit native actions"),
    components.row([
      components.button("secrets keychain", () => { prism.secrets.set("prism-showcase", "demo", "stored-by-user-action"); output.setText("secrets.get() → " + prism.secrets.get("prism-showcase", "demo") + "\ndelete() → " + prism.secrets.delete("prism-showcase", "demo")); }),
      components.button("deepLink.register", () => { prism.deepLink.register("prismshowcase"); output.setText("Registered prismshowcase://"); }),
      components.button("autostart status", () => output.setText("autostart.isEnabled() → " + prism.autostart.isEnabled("Prism API Showcase"))),
      components.button("updater.check", async () => { try { const update = await prism.updater.check("https://example.com/prism-update.json"); output.setText("available=" + update.available + " latest=" + update.latestVersion); } catch (error) { output.setText("updater error → " + error.message); } }),
    ]),
    components.heading("Activity stream"),
    activity,
  ]);
};
