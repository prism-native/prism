const uiTheme = globalThis.__showcase.theme;
const uiComponents = globalThis.__showcase.components;
globalThis.__showcase.screens = globalThis.__showcase.screens || {};
globalThis.__showcase.screens.ui = function (log) {
  const count = prism.signal(3);
  const name = prism.signal("Prism");
  const progressValue = prism.signal(42);
  const progress = prism.ui.progress({ value: () => progressValue(), max: 100, style: { width: "100%", height: 9, accentColor: uiTheme.mint } });
  const counter = prism.ui.text(() => "signal() → " + count() + " • computed() → " + name() + " / count " + count(), { height: 24, fontSize: 13, color: uiTheme.cyan });
  const timer = prism.ui.text("setInterval: waiting…", { height: 22, fontSize: 12, color: uiTheme.amber });
  let ticks = 0;
  const interval = setInterval(() => { ticks += 1; timer.setText("setInterval: tick " + ticks + " • queueMicrotask is ready"); }, 1000);
  queueMicrotask(() => log("queueMicrotask completed", "amber"));
  return uiComponents.card("UI primitives + reactivity", "box · text · controls · scroll · media · signals", [
    uiComponents.heading("Signals"),
    prism.ui.input({ value: () => name(), placeholder: "Update signal name", style: { height: 34 }, onChange: (value) => name.set(value || "Prism") }),
    counter,
    uiComponents.row([uiComponents.button("signal.update()", () => count.update((value) => value + 1)), uiComponents.button("set()", () => count.set(0)), prism.ui.badge("effect() active", { backgroundColor: "#12352d", color: uiTheme.mint })]),
    uiComponents.heading("Controls"),
    prism.ui.textarea({ placeholder: "textarea({ onChange })", style: { height: 52 }, onChange: (value) => log("textarea changed: " + value.slice(0, 24), "muted") }),
    prism.ui.select({ options: ["QuickJS + OXC", "wgpu + SDF", "Taffy Flexbox"], onChange: (value) => log("select → " + value, "cyan") }),
    prism.ui.checkbox({ label: "checkbox({ checked, onChange })", checked: true, onChange: (value) => log("checkbox → " + value, "muted") }),
    prism.ui.switch({ label: "switch({ checked, onChange })", checked: true, onChange: (value) => log("switch → " + value, "muted") }),
    prism.ui.slider({ min: 0, max: 100, value: () => progressValue(), style: { width: "100%", accentColor: uiTheme.cyan }, onChange: (value) => progressValue.set(Math.round(value)) }),
    progress,
    uiComponents.row([prism.ui.badge("reactive", { backgroundColor: "#12352d", color: uiTheme.mint }), prism.ui.badge("GPU-native", { backgroundColor: "#14344a", color: uiTheme.cyan }), prism.ui.badge(() => "progress " + progressValue() + "%", { backgroundColor: "#44331a", color: uiTheme.amber })]),
    prism.ui.image({ src: "https://raw.githubusercontent.com/georgedimitrov/prism/main/docs/public/favicon.svg", style: { width: 36, height: 36, objectFit: "contain" } }),
    uiComponents.button("open docs", () => prism.openUrl("https://github.com/georgedimitrov/prism")),
  ]);
};
