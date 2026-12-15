const { box, text, button, mount } = prism.ui;

let count = 0;

const counterValue = text("Count: 0", {
  height: 36,
  fontSize: 24,
  color: "#38bdf8",
});

const fileStatus = text("No file selected yet.", {
  height: 28,
  fontSize: 14,
  color: "#94a3b8",
});

function updateCount(next) {
  count = next;
  counterValue.setText("Count: " + count);
  prism.window.setTitle("Prism Demo — Count: " + count);
  console.log("Counter updated:", count);
}

function openFilePicker() {
  const path = prism.dialog.openFile("Pick any file via Native OS Dialog");
  if (path) {
    fileStatus.setText("Selected: " + path);
    console.log("Opened file:", path);
  } else {
    fileStatus.setText("File selection cancelled.");
  }
}

prism.app.onMenu((menuId) => {
  console.log("Native menu clicked:", menuId);
  if (menuId === "file.open") {
    openFilePicker();
  } else if (menuId === "file.quit") {
    prism.app.quit();
  } else if (menuId === "help.about") {
    prism.dialog.alert(
      "About Prism",
      "Prism v0.1.0\nGPU-rendered JS desktop runtime (Rust + wgpu + Taffy + QuickJS).\nNo WebView. No Chromium."
    );
  }
});

const root = box(
  {
    width: "100%",
    height: "100%",
    flexDirection: "column",
    padding: 28,
    gap: 20,
    backgroundColor: "#0b1120",
  },
  [
    // Header
    box(
      {
        flexDirection: "column",
        gap: 6,
      },
      [
        text("Prism Desktop Runtime", {
          height: 38,
          fontSize: 28,
          color: "#f8fafc",
        }),
        text("Zero-WebView GPU-rendered UI (wgpu + Taffy + QuickJS) with Native OS Chrome", {
          height: 24,
          fontSize: 14,
          color: "#94a3b8",
        }),
      ]
    ),

    // Cards Row
    box(
      {
        flexDirection: "row",
        gap: 18,
        flexGrow: 1,
      },
      [
        // Counter Card
        box(
          {
            flexGrow: 1,
            flexDirection: "column",
            padding: 22,
            gap: 16,
            backgroundColor: "#111827",
            borderColor: "#1f2937",
            borderWidth: 1,
            borderRadius: 14,
          },
          [
            text("Reactive JS State -> GPU UI", {
              height: 26,
              fontSize: 16,
              color: "#e2e8f0",
            }),
            counterValue,
            box(
              {
                flexDirection: "row",
                gap: 10,
              },
              [
                button(
                  "+ Increment",
                  {
                    width: 120,
                    height: 40,
                    backgroundColor: "#2563eb",
                    hoverBackgroundColor: "#3b82f6",
                    borderRadius: 8,
                    color: "#ffffff",
                    fontSize: 14,
                  },
                  () => updateCount(count + 1)
                ),
                button(
                  "- Decrement",
                  {
                    width: 120,
                    height: 40,
                    backgroundColor: "#1e293b",
                    hoverBackgroundColor: "#334155",
                    borderColor: "#334155",
                    borderWidth: 1,
                    borderRadius: 8,
                    color: "#f8fafc",
                    fontSize: 14,
                  },
                  () => updateCount(count - 1)
                ),
                button(
                  "Reset",
                  {
                    width: 80,
                    height: 40,
                    backgroundColor: "#1e293b",
                    hoverBackgroundColor: "#334155",
                    borderRadius: 8,
                    color: "#cbd5e1",
                    fontSize: 14,
                  },
                  () => updateCount(0)
                ),
              ]
            ),
          ]
        ),

        // Native OS Integration Card
        box(
          {
            flexGrow: 1,
            flexDirection: "column",
            padding: 22,
            gap: 16,
            backgroundColor: "#111827",
            borderColor: "#1f2937",
            borderWidth: 1,
            borderRadius: 14,
          },
          [
            text("Native OS Bridge", {
              height: 26,
              fontSize: 16,
              color: "#e2e8f0",
            }),
            fileStatus,
            box(
              {
                flexDirection: "row",
                gap: 10,
              },
              [
                button(
                  "Open File Dialog",
                  {
                    width: 150,
                    height: 40,
                    backgroundColor: "#059669",
                    hoverBackgroundColor: "#10b981",
                    borderRadius: 8,
                    color: "#ffffff",
                    fontSize: 14,
                  },
                  openFilePicker
                ),
                button(
                  "Native Alert",
                  {
                    width: 120,
                    height: 40,
                    backgroundColor: "#7c3aed",
                    hoverBackgroundColor: "#8b5cf6",
                    borderRadius: 8,
                    color: "#ffffff",
                    fontSize: 14,
                  },
                  () =>
                    prism.dialog.alert(
                      "Hello from QuickJS!",
                      "This native OS dialog was triggered directly from JS without a WebView."
                    )
                ),
              ]
            ),
          ]
        ),
      ]
    ),
  ]
);

mount(root);
console.log("Prism demo app mounted.");
