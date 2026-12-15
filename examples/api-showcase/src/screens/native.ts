import { theme } from "../theme";
import { components } from "../components";
import { services } from "../services";

export function createNativeScreen(log) {
  const output = prism.ui.text("No native action yet.", { height: 42, fontSize: 12, color: theme.muted });
  const storage = prism.ui.text("storage.keys() → " + prism.storage.keys().join(", "), { height: 20, fontSize: 11, color: theme.muted });
  return components.card("Native OS bridge", "dialogs · filesystem · storage · SQLite · process · window · tray", [
    components.row([
      components.button("openFile + readText", () => services.inspectFile(log, output)),
      components.button("openFolder + readDir", () => { const path = prism.dialog.openFolder("Pick a folder"); if (path) output.setText(path + "\n" + prism.fs.readDir(path).slice(0, 8).join("  ")); }),
      components.button("saveFile + writeText", () => { const path = prism.dialog.saveFile("Save Prism note"); if (path) prism.fs.writeText(path, "Hello from Prism API Showcase\n"); }),
      components.button("native alert", () => prism.dialog.alert("Prism API", "This is a native dialog.")),
      components.button("clipboard", () => { prism.clipboard.writeText("Prism clipboard API"); output.setText("clipboard.readText() → " + prism.clipboard.readText()); }),
    ]),
    output,
    storage,
    components.row([
      components.button("storage.set", () => { prism.storage.set("lastAction", new Date().toISOString()); storage.setText("storage.keys() → " + prism.storage.keys().join(", ")); }),
      components.button("path helpers", () => output.setText("home: " + prism.path.home() + "\ndocuments: " + prism.path.documents() + "\njoined: " + prism.path.join("prism", "showcase.db"))),
      components.button("SQLite", () => services.sqlite(output)),
      components.button("process.run", () => { const result = prism.process.run("where", ["prism"]); output.setText("status=" + result.status + "\n" + result.stdout.slice(0, 120)); }),
      components.button("notify", () => prism.notifications.show({ title: "Prism Showcase", body: "Native notification API works." })),
    ]),
    components.row([
      components.button("window controls", () => { prism.window.setTitle("Prism API Showcase • active"); prism.window.focus(); }),
      components.button("tray.create", () => prism.tray.create({ tooltip: "Prism Showcase", items: [{ id: "show", label: "Show window" }] })),
      components.button("menu.popup", () => prism.menu.popup([{ id: "copy", label: "Copy" }, { id: "about", label: "About Prism" }])),
      components.button("prevent sleep", () => prism.power.preventSleep(true)),
    ]),
  ]);
};
