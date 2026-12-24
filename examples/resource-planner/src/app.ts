/// <reference path="../../../prism.d.ts" />
import { exportScheduleCsv, initDb, resetDemoData } from "./db";
import { createPlannerScreen } from "./screens/planner";
import { createResourcesScreen } from "./screens/resources";

const { box, text, button, divider, mount } = prism.ui;

export function mountResourcePlanner(dbPath?: string): {
  root: PrismElement;
  bump: () => void;
} {
  initDb(dbPath);

  const activeTab = prism.signal<"planner" | "resources">("planner");
  const revision = prism.signal<number>(0);
  const statusMessage = prism.signal<string>("Ready — SQLite workspace loaded.");
  const bump = () => revision.update((n) => n + 1);

  function exportCsv(): void {
    const outPath = prism.dialog.saveFile({
      title: "Export Resource Schedule (CSV)",
      filters: [{ name: "CSV Spreadsheet", extensions: ["csv"] }],
    });
    if (!outPath) return;
    prism.fs.writeText(outPath, exportScheduleCsv());
    statusMessage.set(`Exported schedule to ${outPath}`);
  }

  prism.menu.setBar([
    {
      label: "&File",
      items: [
        { label: "Export Schedule CSV...", onClick: exportCsv },
        {
          label: "Reset Demo Data",
          onClick: () => {
            resetDemoData();
            bump();
            statusMessage.set("Reset SQLite workspace to starter resources & tasks.");
          },
        },
        "---",
        { label: "Quit", onClick: () => prism.app.quit() },
      ],
    },
    {
      label: "&View",
      items: [
        { label: "Task Planner", onClick: () => activeTab.set("planner") },
        { label: "Resources & Capacity", onClick: () => activeTab.set("resources") },
      ],
    },
  ]);

  const plannerScreen = createPlannerScreen(revision, bump, (msg) => statusMessage.set(msg));
  const resourcesScreen = createResourcesScreen(revision, bump, (msg) => statusMessage.set(msg));

  const contentHost = box({ flexGrow: 1, width: "100%", height: "100%" });
  const navPlannerBtn = button(
    "Task Planner",
    { width: "100%", height: 38, borderRadius: 8, fontSize: 13 },
    () => activeTab.set("planner")
  );
  const navResourcesBtn = button(
    "Resources & Capacity",
    { width: "100%", height: 38, borderRadius: 8, fontSize: 13 },
    () => activeTab.set("resources")
  );

  prism.effect(() => {
    const tab = activeTab();
    navPlannerBtn.setStyle({
      backgroundColor: tab === "planner" ? "#2563eb" : "#111c32",
      color: tab === "planner" ? "#ffffff" : "#cbd5e1",
    });
    navResourcesBtn.setStyle({
      backgroundColor: tab === "resources" ? "#2563eb" : "#111c32",
      color: tab === "resources" ? "#ffffff" : "#cbd5e1",
    });

    contentHost.clear();
    contentHost.append(tab === "planner" ? plannerScreen : resourcesScreen);
  });

  const sidebar = box(
    {
      width: 220,
      height: "100%",
      padding: 16,
      gap: 10,
      backgroundColor: "#0f172a",
      borderColor: "#1e293b",
      borderWidth: 1,
    },
    [
      text("Resource Planner", { height: 26, fontSize: 18, color: "#f8fafc" }),
      text("Zero-WebView GPU + SQLite", { height: 16, fontSize: 11, color: "#64748b" }),
      divider(),
      navPlannerBtn,
      navResourcesBtn,
      box({ flexGrow: 1 }),
      button(
        "Export CSV...",
        {
          width: "100%",
          height: 36,
          backgroundColor: "#1e293b",
          hoverBackgroundColor: "#334155",
          borderRadius: 8,
          fontSize: 12,
        },
        exportCsv
      ),
    ]
  );

  const root = box(
    {
      flexDirection: "row",
      width: "100%",
      height: "100%",
      backgroundColor: "#020617",
    },
    [
      sidebar,
      box({ flexGrow: 1, height: "100%", padding: 18, gap: 12 }, [
        contentHost,
        text(() => statusMessage(), { height: 18, fontSize: 12, color: "#94a3b8" }),
      ]),
    ]
  );

  mount(root);
  return { root, bump };
}

if (!(globalThis as any).__PRISM_TEST_MODE__) {
  mountResourcePlanner();
}
