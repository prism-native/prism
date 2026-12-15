const { signal, computed, h, ui } = prism;

// Reactive state — zero manual DOM/element updates!
const count = signal(0);
const step = signal(1);
const items = signal(["Reactive Signals", "Zero-WebView GPU UI", "Declarative h() / JSX"]);
const draft = signal("");

const summary = computed(() => `Count: ${count()} (doubled: ${count() * 2})`);
const progressPct = computed(() => Math.min(100, Math.max(0, count() * 5)));

function Card({ title, children }) {
  return h(
    "box",
    {
      style: {
        flexDirection: "column",
        padding: 20,
        gap: 14,
        backgroundColor: "#111827",
        gradientTo: "#0f172a",
        borderColor: "#1f2937",
        borderWidth: 1,
        borderRadius: 14,
        shadowColor: "#00000066",
        shadowBlur: 12,
        shadowOffsetY: 5,
      },
    },
    h("text", { style: { height: 24, fontSize: 16, color: "#f8fafc" } }, title),
    ...children
  );
}

const listContainer = ui.scroll({
  flexGrow: 1,
  flexDirection: "column",
  gap: 8,
  padding: 10,
  backgroundColor: "#0b1120",
  borderColor: "#1e293b",
  borderWidth: 1,
  borderRadius: 10,
});

ui.each(items, listContainer, (item, idx) =>
  h(
    "box",
    {
      style: {
        flexDirection: "row",
        justifyContent: "space-between",
        alignItems: "center",
        paddingX: 12,
        paddingY: 8,
        backgroundColor: "#111827",
        borderRadius: 8,
      },
    },
    h("text", { style: { flexGrow: 1, height: 22, fontSize: 14, color: "#e2e8f0" } }, item),
    h(
      "button",
      {
        style: {
          width: 64,
          height: 26,
          backgroundColor: "#3f1d2e",
          hoverBackgroundColor: "#7f1d1d",
          borderRadius: 6,
          color: "#fda4af",
          fontSize: 12,
        },
        onClick: () => items.set(items.peek().filter((_, i) => i !== idx)),
      },
      "Remove"
    )
  )
);

function addDraft() {
  const val = draft.peek().trim();
  if (!val) return;
  items.set([val, ...items.peek()]);
  draft.set("");
}

ui.mount(
  h(
    "box",
    {
      style: {
        width: "100%",
        height: "100%",
        flexDirection: "column",
        padding: 24,
        gap: 18,
        backgroundColor: "#0b1120",
      },
    },
    h(
      "box",
      { style: { flexDirection: "row", justifyContent: "space-between", alignItems: "center" } },
      h("text", { style: { height: 34, fontSize: 24, color: "#f8fafc" } }, "Declarative Signals App"),
      h("badge", { style: { backgroundColor: "#1e3a8a", color: "#93c5fd" } }, () => `${items().length} items`)
    ),
    h(
      Card,
      { title: "Fine-Grained Reactive Counter" },
      h("text", { style: { height: 28, fontSize: 20, color: "#38bdf8" } }, summary),
      h("progress", { value: progressPct, max: 100, style: { width: "100%", accentColor: "#38bdf8" } }),
      h("slider", {
        min: 1,
        max: 10,
        step: 1,
        value: step,
        onChange: (v) => step.set(Math.round(v)),
      }),
      h(
        "box",
        { style: { flexDirection: "row", gap: 10 } },
        h(
          "button",
          {
            style: { width: 120, height: 36, backgroundColor: "#2563eb", hoverBackgroundColor: "#3b82f6", borderRadius: 8, fontSize: 13 },
            onClick: () => count.update((c) => c + step.peek()),
          },
          () => `+ Add ${step()}`
        ),
        h(
          "button",
          {
            style: { width: 90, height: 36, backgroundColor: "#1e293b", hoverBackgroundColor: "#334155", borderRadius: 8, fontSize: 13 },
            onClick: () => count.set(0),
          },
          "Reset"
        )
      )
    ),
    h(
      Card,
      { title: "Reactive List (prism.ui.each)" },
      h(
        "box",
        { style: { flexDirection: "row", gap: 10 } },
        h("input", {
          value: draft,
          placeholder: "Add reactive list item & press Enter...",
          style: { flexGrow: 1 },
          onChange: (v) => draft.set(v),
          onSubmit: addDraft,
        }),
        h(
          "button",
          {
            style: { width: 90, height: 38, backgroundColor: "#059669", hoverBackgroundColor: "#10b981", borderRadius: 8, fontSize: 13 },
            onClick: addDraft,
          },
          "+ Add"
        )
      ),
      listContainer
    )
  )
);
