const { signal, h, ui } = prism;

const seconds = signal(0);
const running = signal(true);
const zenQuote = signal("Click 'Fetch GitHub Zen' to run an async HTTPS request.");
const savedNote = signal(prism.storage.get("note") || "");
const droppedFile = signal("Drag & drop any file onto this window.");

setInterval(() => {
  if (running.peek()) {
    seconds.update((s) => s + 1);
  }
}, 1000);

prism.window.onFileDrop((path) => {
  droppedFile.set("Dropped: " + path);
});

async function fetchZen() {
  zenQuote.set("Fetching https://api.github.com/zen ...");
  try {
    const res = await fetch("https://api.github.com/zen", {
      headers: { "User-Agent": "Prism-Runtime/0.2" },
    });
    const text = await res.text();
    zenQuote.set(`[HTTP ${res.status}] ${text}`);
  } catch (err) {
    zenQuote.set("Fetch error: " + err.message);
  }
}

ui.mount(
  h(
    "box",
    {
      style: {
        width: "100%",
        height: "100%",
        flexDirection: "column",
        padding: 26,
        gap: 18,
        backgroundColor: "#0b1120",
      },
    },
    h("text", { style: { height: 34, fontSize: 24, color: "#f8fafc" } }, "Phase 5 — Async & OS APIs"),

    // Live Timer Card
    h(
      "box",
      {
        style: {
          flexDirection: "row",
          justifyContent: "space-between",
          alignItems: "center",
          padding: 18,
          backgroundColor: "#111827",
          borderColor: "#1f2937",
          borderWidth: 1,
          borderRadius: 12,
        },
      },
      h("text", { style: { height: 28, fontSize: 20, color: "#38bdf8" } }, () => `Uptime timer: ${seconds()}s`),
      h(
        "button",
        {
          style: { width: 110, height: 36, backgroundColor: "#2563eb", hoverBackgroundColor: "#3b82f6", borderRadius: 8, fontSize: 13 },
          onClick: () => running.update((r) => !r),
        },
        () => (running() ? "Pause" : "Resume")
      )
    ),

    // Async Fetch Card
    h(
      "box",
      {
        style: {
          flexDirection: "column",
          padding: 18,
          gap: 12,
          backgroundColor: "#111827",
          borderColor: "#1f2937",
          borderWidth: 1,
          borderRadius: 12,
        },
      },
      h("text", { style: { height: 22, fontSize: 15, color: "#f8fafc" } }, "Non-Blocking async/await fetch()"),
      h("text", { style: { height: 24, fontSize: 14, color: "#94a3b8" } }, zenQuote),
      h(
        "button",
        {
          style: { width: 170, height: 36, backgroundColor: "#059669", hoverBackgroundColor: "#10b981", borderRadius: 8, fontSize: 13 },
          onClick: fetchZen,
        },
        "Fetch GitHub Zen"
      )
    ),

    // Persistent Storage + File Drop Card
    h(
      "box",
      {
        style: {
          flexDirection: "column",
          padding: 18,
          gap: 12,
          backgroundColor: "#111827",
          borderColor: "#1f2937",
          borderWidth: 1,
          borderRadius: 12,
        },
      },
      h("text", { style: { height: 22, fontSize: 15, color: "#f8fafc" } }, "Persistent prism.storage (survives app restart)"),
      h("input", {
        value: savedNote,
        placeholder: "Type a note — saved automatically to disk...",
        onChange: (val) => {
          savedNote.set(val);
          prism.storage.set("note", val);
        },
      }),
      h("divider"),
      h("text", { style: { height: 24, fontSize: 13, color: "#cbd5e1" } }, droppedFile)
    )
  )
);
