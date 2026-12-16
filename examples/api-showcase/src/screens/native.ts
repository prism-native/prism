import { theme } from "../theme";
import { components } from "../components";
import { services } from "../services";

export function createNativeScreen(log) {
  const output = prism.ui.text("No native action yet.", { height: 42, fontSize: 12, color: theme.muted });
  const storage = prism.ui.text("storage.keys() -> " + prism.storage.keys().join(", "), { height: 20, fontSize: 11, color: theme.muted });
  let watcherId = null;
  const showPermissions = () => output.setText("permissions.get() -> " + JSON.stringify(prism.permissions.get(), null, 2));
  return components.card("Native OS bridge", "dialogs · filesystem · storage · SQLite · process · window · tray · clipboard", [
    components.row([
      components.button("openFile + readText", () => services.inspectFile(log, output)),
      components.button("openFiles + filters", () => { const paths = prism.dialog.openFiles({ title: "Pick text files", filters: [{ name: "Text", extensions: ["txt", "md", "json"] }] }); output.setText("openFiles() -> " + paths.join("\n")); }),
      components.button("openFolder + readDir", () => { const path = prism.dialog.openFolder("Pick a folder"); if (path) output.setText(path + "\n" + prism.fs.readDir(path).slice(0, 8).join("  ")); }),
      components.button("saveFile + writeText", () => { const path = prism.dialog.saveFile("Save Prism note"); if (path) prism.fs.writeText(path, "Hello from Prism API Showcase\n"); }),
      components.button("native alert", () => prism.dialog.alert("Prism API", "This is a native dialog.")),
      components.button("confirm", () => output.setText("confirm() -> " + prism.dialog.confirm("Prism API", "Does the native confirm dialog work?"))),
      components.button("clipboard", () => { prism.clipboard.writeText("Prism clipboard API"); output.setText("clipboard.readText() -> " + prism.clipboard.readText()); }),
      components.button("image clipboard", () => { const image = prism.clipboard.readImage(); output.setText(image ? "readImage() -> " + image.length + " base64 chars" : "readImage() -> no image available"); if (image) prism.clipboard.writeImage(image); }),
      components.button("clipboard.clear", () => { prism.clipboard.clear(); output.setText("clipboard.clear() -> done"); }),
    ]),
    output,
    storage,
    components.row([
      components.button("storage.set", () => { prism.storage.set("lastAction", new Date().toISOString()); storage.setText("storage.keys() -> " + prism.storage.keys().join(", ")); }),
      components.button("path helpers", () => output.setText("home: " + prism.path.home() + "\ndocuments: " + prism.path.documents() + "\njoined: " + prism.path.join("prism", "showcase.db"))),
      components.button("permissions.get", showPermissions),
      components.button("env details", () => output.setText("os=" + prism.env.os() + "\narch=" + prism.env.arch() + "\nhost=" + prism.env.hostname() + "\ncwd=" + prism.env.cwd() + "\nargs=" + JSON.stringify(prism.env.args()))),
      components.button("SQLite", () => services.sqlite(output)),
      components.button("process.run", () => { const result = prism.process.run("where", ["prism"]); output.setText("status=" + result.status + "\n" + result.stdout.slice(0, 120)); }),
      components.button("notify", () => output.setText("notifications.show() -> " + prism.notifications.show({ title: "Prism Showcase", body: "Native notification API works." }))),
    ]),
    components.row([
      components.button("window controls", () => { prism.window.setTitle("Prism API Showcase · active"); prism.window.focus(); }),
      components.button("tray.create", () => prism.tray.create({ tooltip: "Prism Showcase", items: [{ id: "show", label: "Show window" }] })),
      components.button("menu.popup", () => prism.menu.popup([{ id: "copy", label: "Copy" }, { id: "about", label: "About Prism" }])),
      components.button("prevent sleep", () => output.setText("power.preventSleep() -> " + prism.power.preventSleep(true))),
      components.button("shell helpers", () => { const path = prism.path.documents(); output.setText("showInFolder() -> " + prism.shell.showInFolder(path) + "\nopenPath() -> " + prism.shell.openPath(path)); }),
      components.button("openUrl", () => output.setText("openUrl() -> " + prism.openUrl("https://prism-native.github.io/prism/"))),
      components.button("global shortcut", () => { prism.globalShortcut.register("Ctrl+Shift+P", () => log("global shortcut fired", "cyan")); output.setText("Registered Ctrl+Shift+P"); }),
    ]),
    components.row([
      components.button("fs.watch", () => { if (watcherId !== null) { output.setText("fs.watch() already active: " + watcherId); return; } watcherId = prism.fs.watch(prism.path.appData(), (path) => { output.setText("fs.watch() -> " + path); log("filesystem changed -> " + path, "cyan"); }); output.setText("fs.watch() -> watcher " + watcherId); }),
      components.button("fs.unwatch", () => { if (watcherId === null) { output.setText("No active watcher."); return; } prism.fs.unwatch(watcherId); output.setText("fs.unwatch(" + watcherId + ") -> done"); watcherId = null; }),
      components.button("window.create", () => { const child = prism.window.create({ id: "showcase-child", title: "Prism API Child Window", width: 460, height: 300 }); output.setText("window.create() -> " + child.id + " (close it with the child window controls)"); }),
      components.button("shortcuts.clear", () => { prism.globalShortcut.unregisterAll(); output.setText("globalShortcut.unregisterAll() -> done"); }),
    ]),
  ]);
}
