const nativeTheme = globalThis.__showcase.theme;
const nativeComponents = globalThis.__showcase.components;
const nativeServices = globalThis.__showcase.services;
globalThis.__showcase.screens.native = function (log) {
  const output = prism.ui.text("No native action yet.", { height: 42, fontSize: 12, color: nativeTheme.muted });
  const storage = prism.ui.text("storage.keys() → " + prism.storage.keys().join(", "), { height: 20, fontSize: 11, color: nativeTheme.muted });
  return nativeComponents.card("Native OS bridge", "dialogs · filesystem · storage · SQLite · process · window · tray", [
    nativeComponents.row([
      nativeComponents.button("openFile + readText", () => nativeServices.inspectFile(log, output)),
      nativeComponents.button("openFolder + readDir", () => { const path = prism.dialog.openFolder("Pick a folder"); if (path) output.setText(path + "\n" + prism.fs.readDir(path).slice(0, 8).join("  ")); }),
      nativeComponents.button("saveFile + writeText", () => { const path = prism.dialog.saveFile("Save Prism note"); if (path) prism.fs.writeText(path, "Hello from Prism API Showcase\n"); }),
      nativeComponents.button("native alert", () => prism.dialog.alert("Prism API", "This is a native dialog.")),
      nativeComponents.button("clipboard", () => { prism.clipboard.writeText("Prism clipboard API"); output.setText("clipboard.readText() → " + prism.clipboard.readText()); }),
    ]),
    output,
    storage,
    nativeComponents.row([
      nativeComponents.button("storage.set", () => { prism.storage.set("lastAction", new Date().toISOString()); storage.setText("storage.keys() → " + prism.storage.keys().join(", ")); }),
      nativeComponents.button("path helpers", () => output.setText("home: " + prism.path.home() + "\ndocuments: " + prism.path.documents() + "\njoined: " + prism.path.join("prism", "showcase.db"))),
      nativeComponents.button("SQLite", () => nativeServices.sqlite(output)),
      nativeComponents.button("process.run", () => { const result = prism.process.run("where", ["prism"]); output.setText("status=" + result.status + "\n" + result.stdout.slice(0, 120)); }),
      nativeComponents.button("notify", () => prism.notifications.show({ title: "Prism Showcase", body: "Native notification API works." })),
    ]),
    nativeComponents.row([
      nativeComponents.button("window controls", () => { prism.window.setTitle("Prism API Showcase • active"); prism.window.focus(); }),
      nativeComponents.button("tray.create", () => prism.tray.create({ tooltip: "Prism Showcase", items: [{ id: "show", label: "Show window" }] })),
      nativeComponents.button("menu.popup", () => prism.menu.popup([{ id: "copy", label: "Copy" }, { id: "about", label: "About Prism" }])),
      nativeComponents.button("prevent sleep", () => prism.power.preventSleep(true)),
    ]),
  ]);
};
