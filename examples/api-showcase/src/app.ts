import { theme } from "./theme";
import { createUiScreen } from "./screens/ui";
import { createNativeScreen } from "./screens/native";
import { createRuntimeScreen } from "./screens/runtime";

const appTheme = theme;
const logLines = prism.ui.scroll({ flexGrow: 1, flexDirection: "column", gap: 7, padding: 10, backgroundColor: "#0d141f", borderRadius: 8 });
function log(message, tone = "muted") {
  logLines.append(prism.ui.text(new Date().toLocaleTimeString() + "  " + message, { height: 20, fontSize: 11, color: appTheme[tone] || appTheme.muted }));
}

const panels = {
  ui: createUiScreen(log),
  native: createNativeScreen(log),
  runtime: createRuntimeScreen(log),
};
function showPanel(id) {
  Object.keys(panels).forEach((key) => panels[key].setVisible(key === id));
}

const navigation = prism.ui.tabs({
  items: [{ id: "ui", label: "UI & Signals" }, { id: "native", label: "Native OS" }, { id: "runtime", label: "Runtime & Plugins" }],
  activeId: "ui",
  onChange: showPanel,
});

prism.menu.setBar([
  {
    label: "&Navigate",
    items: [
      { id: "nav.ui", label: "UI & Signals" },
      { id: "nav.native", label: "Native OS" },
      { id: "nav.runtime", label: "Runtime & Plugins" },
    ],
  },
  {
    label: "&App",
    items: [
      { id: "app.about", label: "About Prism" },
      { id: "app.quit", label: "Quit" },
    ],
  },
]);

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

const runtimeEvents = [
  "app-ready", "app-activate", "app-suspend", "app-resume", "app-quit",
  "second-instance", "deep-link", "display-changed", "network-status",
  "process-exit", "notification-click", "window-focus", "window-blur", "window-close-requested",
];
runtimeEvents.forEach((eventName) => {
  prism.events.on(eventName, (payload) => log("events." + eventName + " -> " + JSON.stringify(payload), "cyan"));
});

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
log("Prism API Showcase mounted; capabilities -> " + JSON.stringify(prism.permissions.get()), "mint");
