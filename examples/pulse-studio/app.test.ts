import { openVault } from "./src/db";
import { buildChartCommands } from "./src/screens/telemetry";
import "./src/app";

const { test } = prism;

test.run("Pulse Studio mounts full GPU UI shell and computes Flexbox layout", () => {
  test.layout(1160, 740);
  const snap = test.snapshot();
  test.assert(snap.length > 25, "Pulse Studio should mount telemetry cards, canvas, tabs, and footer");

  const a11y = test.a11yTree();
  const hasCanvas = a11y.some((n) => n.role === "Canvas");
  test.assert(hasCanvas, "Telemetry screen should mount a native GPU Canvas node");
});

test.run("Pulse Studio SQLite vault seeds, searches, updates, and deletes notes", () => {
  const vault = openVault(":memory:");
  const initial = vault.list();
  test.assertEqual(initial.length, 2, "starter notes seeded automatically");

  const created = vault.create("GPU Benchmark", "## Results\n- 120fps VSync", "Ship");
  test.assertEqual(vault.list().length, 3, "created note persisted");
  test.assertEqual(vault.list("120fps").length, 1, "full-text SQLite LIKE search matches");

  vault.update(created.id, "GPU Benchmark v2", "## Results\n- 240fps", "Ship");
  test.assertEqual(vault.list("v2")[0].title, "GPU Benchmark v2", "note title updated");

  vault.remove(created.id);
  test.assertEqual(vault.list().length, 2, "deleted note removed");
  test.assertEqual(vault.close(), true, "vault DB closed cleanly");
});

test.run("Pulse Studio telemetry chart builder generates GPU canvas vector primitives", () => {
  const cmds = buildChartCommands([20, 45, 80, 60], 70, 800, 200);
  const hasGridLines = cmds.some((c) => c.type === "line");
  const hasBars = cmds.some((c) => c.type === "rect");
  const hasHeadDot = cmds.some((c) => c.type === "circle");
  test.assert(hasGridLines && hasBars && hasHeadDot, "chart emits line, rect, and circle commands");
});
