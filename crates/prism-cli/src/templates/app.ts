const {
  box,
  text,
  button,
  input,
  switch: toggle,
  slider,
  progress,
  badge,
  divider,
  mount,
} = prism.ui;

let progressVal = 40;
const progressBar = progress({
  value: progressVal,
  max: 100,
  style: { width: "100%", accentColor: "#38bdf8" },
});
const statusBadge = badge("40%", { backgroundColor: "#1e3a8a", color: "#93c5fd" });
const greeting = text("Type your name below!", { height: 26, fontSize: 15, color: "#94a3b8" });

let isFullscreen = false;
let isAlwaysOnTop = false;

prism.menu.setBar([
  {
    label: "&File",
    items: [
      { label: "New", onClick: () => console.log("New document") },
      { label: "Open...", onClick: () => prism.dialog.openFile() },
      { label: "Save", onClick: () => prism.dialog.saveFile() },
      { label: "Save As...", onClick: () => prism.dialog.saveFile({ title: "Save As" }) },
      "---",
      { label: "Open App Data Folder", onClick: () => prism.shell.openPath(prism.path.appData()) },
      "---",
      { label: "Quit", onClick: () => prism.app.quit() },
    ],
  },
  {
    label: "&Edit",
    items: [
      { label: "Copy Text", onClick: () => prism.clipboard.writeText(greeting.getText()) },
      {
        label: "Paste to Greeting",
        onClick: () => {
          const text = prism.clipboard.readText();
          if (text) greeting.setText(text);
        },
      },
      { label: "Clear Clipboard", onClick: () => prism.clipboard.clear() },
    ],
  },
  {
    label: "&View",
    items: [
      {
        label: "Toggle Fullscreen",
        onClick: () => {
          isFullscreen = !isFullscreen;
          prism.window.setFullscreen(isFullscreen);
        },
      },
      {
        label: "Always on Top",
        onClick: () => {
          isAlwaysOnTop = !isAlwaysOnTop;
          prism.window.setAlwaysOnTop(isAlwaysOnTop);
        },
      },
      { label: "Center Window", onClick: () => prism.window.center() },
    ],
  },
  {
    label: "&Window",
    items: [
      { label: "Minimize", onClick: () => prism.window.minimize() },
      { label: "Maximize", onClick: () => prism.window.maximize() },
      { label: "Restore", onClick: () => prism.window.unmaximize() },
    ],
  },
  {
    label: "&Help",
    items: [
      { label: "Documentation", onClick: () => prism.openUrl("https://github.com/prism-native/prism") },
      {
        label: "Report Issue",
        onClick: () => prism.openUrl("https://github.com/prism-native/prism/issues"),
      },
      "---",
      {
        label: "About",
        onClick: () =>
          prism.dialog.alert(
            "My Prism App",
            "Version " + prism.app.version() + " — Built with Prism standalone runtime."
          ),
      },
    ],
  },
]);

mount(
  box(
    { width: "100%", height: "100%", padding: 28, gap: 18, backgroundColor: "#0b1120" },
    [
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
        text("My Prism App", { height: 36, fontSize: 26, color: "#f8fafc" }),
        statusBadge,
      ]),
      greeting,
      input({
        placeholder: "Enter your name and press Enter...",
        onChange: (val) => greeting.setText(val ? "Hello, " + val + "!" : "Type your name below!"),
        onSubmit: (val) => prism.dialog.alert("Submitted", "Hello, " + (val || "World") + "!"),
      }),
      divider(),
      slider({
        min: 0,
        max: 100,
        value: progressVal,
        onChange: (v) => {
          progressBar.setValue(v);
          statusBadge.setText(Math.round(v) + "%");
        },
      }),
      progressBar,
      toggle({
        label: "Enable Notifications",
        checked: true,
        onChange: (on) => console.log("Notifications:", on),
      }),
      button(
        "Say Hello",
        {
          width: 140,
          height: 40,
          backgroundColor: "#2563eb",
          hoverBackgroundColor: "#3b82f6",
          borderRadius: 8,
        },
        () => prism.dialog.alert("Prism", "Running standalone without Rust or a WebView!")
      ),
    ]
  )
);
