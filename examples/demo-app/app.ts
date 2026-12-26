const {
  box,
  scroll,
  text,
  button,
  input,
  textarea,
  select,
  image,
  checkbox,
  switch: toggleSwitch,
  slider,
  progress,
  divider,
  badge,
  tabs,
  mount,
} = prism.ui;

prism.menu.setBar([
  {
    label: "&File",
    items: [
      { id: "file.open", label: "Open File..." },
      { id: "file.folder", label: "Open Folder..." },
      "---",
      { id: "file.quit", label: "Quit" },
    ],
  },
  {
    label: "&Help",
    items: [{ id: "help.about", label: "About Prism" }],
  },
]);

// --- Shared Header ---
const osBadge = badge("OS: " + prism.env.os().toUpperCase(), {
  backgroundColor: "#1e293b",
  borderColor: "#334155",
  borderWidth: 1,
  color: "#38bdf8",
});

// ============================================================================
// TAB 1: UI Primitives & Controls
// ============================================================================
const liveName = text("Live input preview: (empty)", {
  height: 24,
  fontSize: 13,
  color: "#94a3b8",
});

const sliderLabel = text("Volume: 65%", {
  height: 22,
  fontSize: 14,
  color: "#e2e8f0",
});

const progressBar = progress({
  value: 65,
  max: 100,
  style: { width: "100%", height: 10, accentColor: "#38bdf8" },
});

const toggleStatus = badge("Dark GPU Mode: ON", {
  backgroundColor: "#064e3b",
  color: "#6ee7b7",
});

const controlsTab = box({ flexDirection: "row", gap: 18, flexGrow: 1 }, [
  // Left Card: Inputs & Toggles
  box(
    {
      flexGrow: 1,
      flexDirection: "column",
      padding: 20,
      gap: 14,
      backgroundColor: "#111827",
      gradientTo: "#0f172a",
      borderColor: "#1f2937",
      borderWidth: 1,
      borderRadius: 14,
      shadowColor: "#00000066",
      shadowBlur: 14,
      shadowOffsetY: 6,
    },
    [
      text("Text Inputs, Textarea & Select", { height: 24, fontSize: 16, color: "#f8fafc" }),
      input({
        placeholder: "Try Arrow keys, Shift+Arrow, Ctrl+A / C / V...",
        onChange: (val) => liveName.setText("Live input preview: " + (val || "(empty)")),
        onSubmit: (val) => prism.dialog.alert("Input Submitted", "You typed: " + val),
      }),
      liveName,
      textarea({
        placeholder: "Multi-line textarea (Enter adds a newline, Ctrl+C/V supported)...",
        style: { height: 84 },
      }),
      select({
        options: ["GPU Renderer: DX12 / Metal / Vulkan", "Layout: Taffy Flexbox", "JS Engine: QuickJS ES2023"],
        selectedIndex: 0,
        onChange: (choice) => console.log("Selected:", choice),
      }),
      divider(),
      checkbox({
        label: "Enable hardware anti-aliasing",
        checked: true,
        onChange: (checked) => console.log("Checkbox:", checked),
      }),
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
        toggleSwitch({
          label: "GPU Acceleration",
          checked: true,
          onChange: (on) => {
            toggleStatus
              .setText(on ? "Dark GPU Mode: ON" : "Dark GPU Mode: OFF")
              .setStyle({
                backgroundColor: on ? "#064e3b" : "#3f1d2e",
                color: on ? "#6ee7b7" : "#fda4af",
              });
          },
        }),
        toggleStatus,
      ]),
    ]
  ),

  // Right Card: Sliders & Progress
  box(
    {
      flexGrow: 1,
      flexDirection: "column",
      padding: 20,
      gap: 16,
      backgroundColor: "#111827",
      borderColor: "#1f2937",
      borderWidth: 1,
      borderRadius: 14,
    },
    [
      text("Sliders & Progress", { height: 24, fontSize: 16, color: "#f8fafc" }),
      sliderLabel,
      slider({
        min: 0,
        max: 100,
        step: 1,
        value: 65,
        style: { width: "100%", accentColor: "#38bdf8" },
        onChange: (val) => {
          const rounded = Math.round(val);
          sliderLabel.setText("Volume: " + rounded + "%");
          progressBar.setValue(rounded);
        },
      }),
      progressBar,
      divider(),
      text("Badges & Status Pills", { height: 22, fontSize: 14, color: "#cbd5e1" }),
      box({ flexDirection: "row", gap: 8, flexWrap: "wrap" }, [
        badge("wgpu DX12/Metal/Vulkan", { backgroundColor: "#1e3a8a", color: "#93c5fd" }),
        badge("Taffy Flexbox", { backgroundColor: "#3b0764", color: "#d8b4fe" }),
        badge("QuickJS ES2023", { backgroundColor: "#064e3b", color: "#6ee7b7" }),
        badge("Zero WebView", { backgroundColor: "#7c2d12", color: "#fdba74" }),
      ]),
    ]
  ),
]);

// ============================================================================
// TAB 2: Dynamic Scrollable Task List
// ============================================================================
let tasks = [
  { id: 1, text: "Build GPU SDF rounded-rect shader", done: true },
  { id: 2, text: "Add text inputs, checkboxes, switches, sliders", done: true },
  { id: 3, text: "Support scissor-clipped scrollable containers", done: true },
  { id: 4, text: "Ship standalone prism runtime with hot reload", done: true },
  { id: 5, text: "Add image textures & SVG icons", done: false },
  { id: 6, text: "Add HTTP fetch & SQLite plugin", done: false },
  { id: 7, text: "Add TypeScript/JSX bundler CLI", done: false },
];
let nextTaskId = 8;

const taskListScroll = scroll({
  flexGrow: 1,
  flexDirection: "column",
  gap: 8,
  padding: 12,
  backgroundColor: "#0f172a",
  borderColor: "#1e293b",
  borderWidth: 1,
  borderRadius: 12,
});

function renderTasks() {
  taskListScroll.clear();
  for (const t of tasks) {
    const row = box(
      {
        flexDirection: "row",
        justifyContent: "space-between",
        alignItems: "center",
        paddingX: 14,
        paddingY: 10,
        backgroundColor: "#111827",
        borderColor: "#1f2937",
        borderWidth: 1,
        borderRadius: 10,
      },
      [
        checkbox({
          label: t.text,
          checked: t.done,
          style: { flexGrow: 1, color: t.done ? "#64748b" : "#f8fafc" },
          onChange: (checked) => {
            t.done = checked;
            renderTasks();
          },
        }),
        button(
          "Delete",
          {
            width: 68,
            height: 28,
            backgroundColor: "#3f1d2e",
            hoverBackgroundColor: "#7f1d1d",
            borderRadius: 6,
            color: "#fda4af",
            fontSize: 12,
          },
          () => {
            tasks = tasks.filter((item) => item.id !== t.id);
            renderTasks();
          }
        ),
      ]
    );
    taskListScroll.append(row);
  }
}

const taskInput = input({
  placeholder: "Add a new task and press Enter...",
  style: { flexGrow: 1 },
  onSubmit: (val) => addTask(val),
});

function addTask(val) {
  const trimmed = (val || "").trim();
  if (!trimmed) return;
  tasks.unshift({ id: nextTaskId++, text: trimmed, done: false });
  taskInput.setValue("");
  renderTasks();
}

renderTasks();

const tasksTab = box(
  {
    flexDirection: "column",
    gap: 14,
    flexGrow: 1,
    display: "none",
  },
  [
    box({ flexDirection: "row", gap: 10 }, [
      taskInput,
      button(
        "+ Add Task",
        {
          width: 110,
          height: 38,
          backgroundColor: "#2563eb",
          hoverBackgroundColor: "#3b82f6",
          borderRadius: 8,
          fontSize: 13,
        },
        () => addTask(taskInput.getValue())
      ),
    ]),
    text("Use mouse wheel to scroll inside the clipped GPU container below:", {
      height: 20,
      fontSize: 13,
      color: "#94a3b8",
    }),
    taskListScroll,
  ]
);

// ============================================================================
// TAB 3: Native OS & Filesystem
// ============================================================================
const fsOutput = text("Pick a file or folder to inspect via prism.dialog & prism.fs.", {
  height: 26,
  fontSize: 14,
  color: "#94a3b8",
});

const fsPreview = text("", {
  height: 26,
  fontSize: 13,
  color: "#cbd5e1",
});

function openAndReadFile() {
  const path = prism.dialog.openFile("Open a text file");
  if (!path) return;
  fsOutput.setText("File: " + path);
  try {
    const content = prism.fs.readText(path);
    const firstLine = content.split(/\r?\n/)[0] || "(empty file)";
    fsPreview.setText("Size: " + content.length + " chars | First line: " + firstLine.slice(0, 70));
  } catch (e) {
    fsPreview.setText("Could not read as UTF-8 text: " + e.message);
  }
}

function openAndListFolder() {
  const folder = prism.dialog.openFolder("Pick a folder");
  if (!folder) return;
  fsOutput.setText("Folder: " + folder);
  try {
    const entries = prism.fs.readDir(folder);
    fsPreview.setText(entries.length + " items: " + entries.slice(0, 6).join(", "));
  } catch (e) {
    fsPreview.setText("Error: " + e.message);
  }
}

const nativeTab = box(
  {
    flexDirection: "column",
    padding: 22,
    gap: 16,
    backgroundColor: "#111827",
    borderColor: "#1f2937",
    borderWidth: 1,
    borderRadius: 14,
    flexGrow: 1,
    display: "none",
  },
  [
    text("Native OS Dialogs & Permission-Gated Filesystem", {
      height: 26,
      fontSize: 16,
      color: "#f8fafc",
    }),
    box({ flexDirection: "row", gap: 10 }, [
      button(
        "Open & Read File",
        { width: 150, height: 38, backgroundColor: "#059669", hoverBackgroundColor: "#10b981", borderRadius: 8, fontSize: 13 },
        openAndReadFile
      ),
      button(
        "Inspect Folder",
        { width: 135, height: 38, backgroundColor: "#2563eb", hoverBackgroundColor: "#3b82f6", borderRadius: 8, fontSize: 13 },
        openAndListFolder
      ),
      button(
        "Native Alert",
        { width: 120, height: 38, backgroundColor: "#7c3aed", hoverBackgroundColor: "#8b5cf6", borderRadius: 8, fontSize: 13 },
        () => prism.dialog.alert("Prism Native Alert", "Triggered directly from QuickJS!")
      ),
      button(
        "Copy Info",
        { width: 110, height: 38, backgroundColor: "#0f766e", hoverBackgroundColor: "#14b8a6", borderRadius: 8, fontSize: 13 },
        () => {
          prism.clipboard.writeText("Prism v0.3 — Zero-WebView GPU Desktop Runtime");
          fsPreview.setText("Copied to OS clipboard: " + prism.clipboard.readText());
        }
      ),
    ]),
    divider(),
    fsOutput,
    fsPreview,
  ]
);

// ============================================================================
// Tabs Navigation & Native Menu Hooks
// ============================================================================
const navTabs = tabs({
  items: [
    { id: "controls", label: "UI Primitives" },
    { id: "tasks", label: "Scroll & Dynamic List" },
    { id: "native", label: "Native OS & FS" },
  ],
  activeId: "controls",
  onChange: (id) => {
    controlsTab.setVisible(id === "controls");
    tasksTab.setVisible(id === "tasks");
    nativeTab.setVisible(id === "native");
  },
});

prism.app.onMenu((menuId) => {
  if (menuId === "file.open") openAndReadFile();
  if (menuId === "file.folder") openAndListFolder();
  if (menuId === "file.quit") prism.app.quit();
  if (menuId === "help.about") {
    prism.dialog.alert(
      "About Prism",
      "Prism v" + prism.app.version() + " — Standalone Zero-WebView JS Desktop Runtime\nRust + wgpu + Taffy + QuickJS"
    );
  }
});

mount(
  box(
    {
      width: "100%",
      height: "100%",
      flexDirection: "column",
      padding: 24,
      gap: 18,
      backgroundColor: "#0b1120",
    },
    [
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
        box({ flexDirection: "column", gap: 4 }, [
          text("Prism Desktop Runtime", { height: 34, fontSize: 24, color: "#f8fafc" }),
          text("Standalone JS runtime • GPU-rendered primitives • Native OS chrome", {
            height: 20,
            fontSize: 13,
            color: "#94a3b8",
          }),
        ]),
        osBadge,
      ]),
      navTabs,
      controlsTab,
      tasksTab,
      nativeTab,
    ]
  )
);

console.log("Prism showcase mounted.");
