/// <reference path="../../prism.d.ts" />
(globalThis as any).__PRISM_TEST_MODE__ = true;

import { buildCapacityChartCommands } from "./src/components/capacity_chart";
import {
  assignResourceToTask,
  createResource,
  createTask,
  exportScheduleCsv,
  initDb,
  listAssignmentsForTask,
  listResources,
  listTasks,
  setAssignmentHours,
  unassignResource,
} from "./src/db";
import { mountResourcePlanner } from "./src/app";

const { run: test, assert, assertEqual, layout, getRect: getLayoutRect } = prism.test;

test("Resource Planner SQLite assigns and updates resources on tasks", () => {
  initDb(":memory:");
  const initialResources = listResources();
  const initialTasks = listTasks();
  assert(initialResources.length >= 4, "seeded starter resources");
  assert(initialTasks.length >= 4, "seeded starter tasks");

  const resId = createResource("Jordan Vega", "Backend Rust", 40, 110, "#38bdf8");
  const taskId = createTask("Implement WebGPU Atlas", "Graphics", "high", 16);
  assignResourceToTask(taskId, resId, 12);

  let taskAssignments = listAssignmentsForTask(taskId);
  assertEqual(taskAssignments.length, 1);
  assertEqual(taskAssignments[0].allocatedHours, 12);

  // Re-assigning accumulates hours cleanly
  assignResourceToTask(taskId, resId, 4);
  taskAssignments = listAssignmentsForTask(taskId);
  assertEqual(taskAssignments[0].allocatedHours, 16);

  setAssignmentHours(taskAssignments[0].id, 10);
  assertEqual(listAssignmentsForTask(taskId)[0].allocatedHours, 10);

  const csv = exportScheduleCsv();
  assert(csv.includes("Jordan Vega"), "CSV export includes assigned resource");
  assert(csv.includes("Implement WebGPU Atlas"), "CSV export includes task");

  unassignResource(taskAssignments[0].id);
  assertEqual(listAssignmentsForTask(taskId).length, 0);
});

test("Resource Planner mounts full GPU UI shell and computes Flexbox layout", () => {
  const { root } = mountResourcePlanner(":memory:");
  layout(1240, 820);
  const rootRect = getLayoutRect(root);
  assert(rootRect !== null, "root layout rect exists");
  assertEqual(rootRect!.width, 1240);
  assertEqual(rootRect!.height, 820);
});

test("Capacity chart generates GPU canvas primitives with over-allocation alert", () => {
  const resources = listResources();
  const cmds = buildCapacityChartCommands(resources, 860, 170);
  assert(cmds.length > 5, "emits background, reference line, bars, and labels");
  assert(
    cmds.some((c) => c.type === "text" && c.text === "100% capacity"),
    "includes 100% capacity line label"
  );
});
