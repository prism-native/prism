/// <reference path="./theme.ts" />
/// <reference path="./components.ts" />
/// <reference path="./services.ts" />
/// <reference path="./screens/ui.ts" />
/// <reference path="./screens/native.ts" />
/// <reference path="./screens/runtime.ts" />

const appTheme = globalThis.__showcase.theme;
const screens = globalThis.__showcase.screens;
const logLines = prism.ui.scroll({ flexGrow: 1, flexDirection: "column", gap: 7, padding: 10, backgroundColor: "#0d141f", borderRadius: 8 });
function log(message, tone = "muted") {
  logLines.append(prism.ui.text(new Date().toLocaleTimeString() + "  " + message, { height: 20, fontSize: 11, color: appTheme[tone] || appTheme.muted }));
}

const panels = {
  ui: screens.ui(log),
  native: screens.native(log),
  runtime: screens.runtime(log),
};
function showPanel(id) {
  Object.keys(panels).forEach((key) => panels[key].setVisible(key === id));
}

const navigation = prism.ui.tabs({
  items: [{ id: "ui", label: "UI & Signals" }, { id: "native", label: "Native OS" }, { id: "runtime", label: "Runtime & Plugins" }],
  activeId: "ui",
  onChange: showPanel,
});

prism.app.onMenu((id) => {
  if (id === "nav.ui" || id === "nav.native" || id === "nav.runtime") {
    const key = id.slice(4);
    navigation.setActive(key);
    showPanel(key);
  }
  if (id === "app.about") prism.dialog.alert("Prism API Showcase", "A living tour of the native GPU desktop runtime.");
  if (id === "app.quit") prism.app.quit();
});
prism.theme.onChange((theme) => log("theme.onChange → " + theme, "amber"));
prism.deepLink.onOpen((url) => log("deep link received → " + url, "cyan"));
prism.window.onResize((size) => log("window.onResize → " + size.width + "×" + size.height));
prism.window.onFileDrop((path) => log("file dropped → " + path, "mint"));
prism.app.onShortcut("Ctrl+Shift+L", () => log("app.onShortcut Ctrl+Shift+L", "cyan"));

prism.ui.mount(prism.ui.box({ width: "100%", height: "100%", flexDirection: "column", padding: 24, gap: 16, backgroundColor: appTheme.bg }, [
  prism.ui.box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
    prism.ui.box({ flexDirection: "column", gap: 4 }, [
      prism.ui.text("PRISM / API CONTROL ROOM", { height: 30, fontSize: 23, color: appTheme.ink }),
      prism.ui.text("Every surface, one native window", { height: 19, fontSize: 12, color: appTheme.muted }),
    ]),
    prism.ui.box({ flexDirection: "row", gap: 8, alignItems: "center" }, [
      prism.ui.badge("v" + prism.app.version(), { backgroundColor: "#14344a", color: appTheme.cyan }),
      prism.ui.badge(prism.env.os().toUpperCase(), { backgroundColor: "#12352d", color: appTheme.mint }),
    ]),
  ]),
  navigation,
  prism.ui.box({ flexDirection: "row", gap: 16, flexGrow: 1 }, [panels.ui, panels.native, panels.runtime]),
  prism.ui.text("Application event stream", { height: 18, fontSize: 12, color: appTheme.mint }),
  prism.ui.box({ height: 86, flexDirection: "column", borderColor: appTheme.line, borderWidth: 1, borderRadius: 8 }, [logLines]),
]));

showPanel("ui");
log("Prism API Showcase mounted.", "mint");
