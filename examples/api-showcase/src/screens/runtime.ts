const runtimeTheme = globalThis.__showcase.theme;
const runtimeComponents = globalThis.__showcase.components;
globalThis.__showcase.screens.runtime = function (log) {
  const output = prism.ui.text("Ready. Runtime diagnostics are idle.", { height: 48, fontSize: 12, color: runtimeTheme.muted });
  const activity = prism.ui.scroll({ flexGrow: 1, flexDirection: "column", gap: 7, padding: 10, backgroundColor: "#0d141f", borderRadius: 8 });
  const record = (message, tone = "muted") => activity.append(prism.ui.text(new Date().toLocaleTimeString() + "  " + message, { height: 20, fontSize: 11, color: runtimeTheme[tone] || runtimeTheme.muted }));
  const inspect = () => globalThis.__showcase.services.inspectRuntime(output, record);
  return runtimeComponents.card("Runtime, network & extensibility", "fetch · WebSocket · timers · updater · plugins · test harness · inspector", [
    runtimeComponents.row([
      runtimeComponents.button("fetch GitHub Zen", async () => { try { const response = await fetch("https://api.github.com/zen", { headers: { "User-Agent": "Prism-API-Showcase" } }); output.setText("fetch status=" + response.status + "\n" + await response.text()); record("fetch() completed", "mint"); } catch (error) { output.setText("fetch error: " + error.message); } }),
      runtimeComponents.button("plugins", () => { prism.plugins.register("showcase", { ping: (value) => "pong:" + value }, "1.0.0"); output.setText("plugins.list() → " + prism.plugins.list().map((plugin) => plugin.name).join(", ") + "\ninvoke() → " + prism.plugins.invoke("showcase", "ping", "prism")); }),
      runtimeComponents.button("runtime inspector", inspect),
      runtimeComponents.button("snapshot + a11y", () => { prism.test.layout(1180, 760); output.setText("snapshot() → " + prism.test.snapshot().length + " paint items\na11yTree() → " + prism.test.a11yTree().length + " semantic nodes"); }),
      runtimeComponents.button("assertThrows + wait", async () => { const assertThrows = prism.test.assertThrows || ((fn) => { try { fn(); } catch (_) { return; } throw new Error("Expected function to throw"); }); const wait = prism.test.wait || ((ms = 0) => new Promise((resolve) => setTimeout(resolve, ms))); assertThrows(() => { throw new Error("expected"); }); output.setText("assertThrows() passed\nwait(100) pending…"); await wait(100); output.setText("assertThrows() passed\nwait(100) resolved"); }),
    ]),
    output,
    runtimeComponents.heading("Explicit native actions"),
    runtimeComponents.row([
      runtimeComponents.button("secrets keychain", () => { prism.secrets.set("prism-showcase", "demo", "stored-by-user-action"); output.setText("secrets.get() → " + prism.secrets.get("prism-showcase", "demo") + "\ndelete() → " + prism.secrets.delete("prism-showcase", "demo")); }),
      runtimeComponents.button("deepLink.register", () => { prism.deepLink.register("prismshowcase"); output.setText("Registered prismshowcase://"); }),
      runtimeComponents.button("autostart status", () => output.setText("autostart.isEnabled() → " + prism.autostart.isEnabled("Prism API Showcase"))),
      runtimeComponents.button("updater.check", async () => { try { const update = await prism.updater.check("https://example.com/prism-update.json"); output.setText("available=" + update.available + " latest=" + update.latestVersion); } catch (error) { output.setText("updater error → " + error.message); } }),
    ]),
    runtimeComponents.heading("Activity stream"),
    activity,
  ]);
};
