/// <reference path="../../../../prism.d.ts" />
import {
  assignResourceToTask,
  createTask,
  deleteTask,
  listAllAssignments,
  listAssignmentsForTask,
  listResources,
  listTasks,
  setAssignmentHours,
  unassignResource,
  updateTaskStatus,
  type TaskPriority,
  type TaskStatus,
} from "../db";

const { box, scroll, text, button, input, select, progress, badge, divider } = prism.ui;

const STATUS_FILTERS: Array<{ id: string; label: string }> = [
  { id: "all", label: "All" },
  { id: "todo", label: "To Do" },
  { id: "in_progress", label: "In Progress" },
  { id: "done", label: "Done" },
];

const PRIORITY_COLORS: Record<TaskPriority, { bg: string; fg: string }> = {
  high: { bg: "#7f1d1d", fg: "#fca5a5" },
  medium: { bg: "#78350f", fg: "#fcd34d" },
  low: { bg: "#1e3a8a", fg: "#93c5fd" },
};

const STATUS_LABELS: Record<TaskStatus, string> = {
  todo: "To Do",
  in_progress: "In Progress",
  done: "Done",
};

export function createPlannerScreen(
  revision: PrismSignal<number>,
  bump: () => void,
  onStatusBanner: (msg: string) => void
): PrismElement {
  const statusFilter = prism.signal<string>("all");
  const searchQuery = prism.signal<string>("");
  const selectedTaskId = prism.signal<number>(0);

  let newTaskTitle = "";
  let newTaskProject = "Core Runtime";
  let newTaskHours = "12";
  let newTaskPriority: TaskPriority = "medium";
  let assignHoursText = "8";
  let selectedResourceIdx = 0;

  // KPI cards container
  const kpiRow = box({ flexDirection: "row", gap: 12, width: "100%" });
  const taskListContainer = scroll({
    flexDirection: "column",
    gap: 8,
    flexGrow: 1,
    width: "100%",
    paddingX: 4,
  });
  const inspectorContainer = scroll({
    flexDirection: "column",
    gap: 12,
    flexGrow: 1,
    width: "100%",
  });

  // New task inline bar
  const titleInput = input({
    placeholder: "New task title...",
    style: { flexGrow: 1 },
    onChange: (v) => {
      newTaskTitle = v;
    },
  });
  const projectInput = input({
    value: newTaskProject,
    placeholder: "Project",
    style: { width: 140 },
    onChange: (v) => {
      newTaskProject = v;
    },
  });
  const hoursInput = input({
    value: newTaskHours,
    placeholder: "Est hrs",
    style: { width: 76 },
    onChange: (v) => {
      newTaskHours = v;
    },
  });
  const prioritySelect = select({
    options: ["High", "Medium", "Low"],
    selectedIndex: 1,
    style: { width: 105 },
    onChange: (label) => {
      newTaskPriority = label === "High" ? "high" : label === "Low" ? "low" : "medium";
    },
  });

  const addTaskBar = box(
    {
      flexDirection: "row",
      gap: 8,
      alignItems: "center",
      padding: 12,
      backgroundColor: "#0f172a",
      borderColor: "#1e293b",
      borderWidth: 1,
      borderRadius: 10,
      width: "100%",
    },
    [
      titleInput,
      projectInput,
      hoursInput,
      prioritySelect,
      button(
        "+ Add Task",
        {
          height: 38,
          paddingX: 14,
          backgroundColor: "#2563eb",
          hoverBackgroundColor: "#3b82f6",
          borderRadius: 8,
          fontSize: 13,
        },
        () => {
          if (!newTaskTitle.trim()) {
            onStatusBanner("Enter a task title first.");
            return;
          }
          const est = Number(newTaskHours) || 8;
          const id = createTask(newTaskTitle, newTaskProject, newTaskPriority, est);
          newTaskTitle = "";
          titleInput.setValue("");
          selectedTaskId.set(id);
          bump();
          onStatusBanner(`Created task #${id} (${est}h estimated).`);
        }
      ),
    ]
  );

  // Filter chips
  const filterRow = box({ flexDirection: "row", gap: 8, alignItems: "center" });
  const filterButtons = STATUS_FILTERS.map((f) =>
    button(
      f.label,
      {
        height: 30,
        paddingX: 12,
        borderRadius: 999,
        fontSize: 12,
        backgroundColor: "#1e293b",
        hoverBackgroundColor: "#334155",
      },
      () => statusFilter.set(f.id)
    )
  );
  filterButtons.forEach((b) => filterRow.append(b));

  const searchInput = input({
    placeholder: "Search tasks or projects...",
    style: { width: "100%" },
    onChange: (v) => searchQuery.set(v),
  });

  // Reactive KPI + Task list + Inspector sync
  prism.effect(() => {
    revision();
    const curStatus = statusFilter();
    const curSearch = searchQuery();

    STATUS_FILTERS.forEach((f, idx) => {
      const active = f.id === curStatus;
      filterButtons[idx].setStyle({
        backgroundColor: active ? "#2563eb" : "#1e293b",
        color: active ? "#ffffff" : "#cbd5e1",
      });
    });

    const allTasks = listTasks("all", "");
    const visibleTasks = listTasks(curStatus, curSearch);
    const resources = listResources();
    const allAssignments = listAllAssignments();

    if (
      visibleTasks.length > 0 &&
      !visibleTasks.some((t) => t.id === selectedTaskId())
    ) {
      selectedTaskId.set(visibleTasks[0].id);
    }

    const totalAssigned = allAssignments.reduce((acc, a) => acc + a.allocatedHours, 0);
    const totalCapacity = resources
      .filter((r) => r.available)
      .reduce((acc, r) => acc + r.capacityHours, 0);
    const avgUtil = totalCapacity > 0 ? Math.round((totalAssigned / totalCapacity) * 100) : 0;
    const overAllocated = resources.filter((r) => r.utilizationPct > 100).length;

    kpiRow.clear();
    const cards: Array<[string, string, string]> = [
      ["Active Tasks", `${allTasks.filter((t) => t.status !== "done").length}`, "#38bdf8"],
      ["Allocated Hours", `${totalAssigned}h / ${totalCapacity}h`, "#a78bfa"],
      ["Team Utilization", `${avgUtil}%`, avgUtil > 100 ? "#ef4444" : "#34d399"],
      [
        "Over-Allocated",
        `${overAllocated} ${overAllocated === 1 ? "resource" : "resources"}`,
        overAllocated > 0 ? "#ef4444" : "#64748b",
      ],
    ];
    for (const [label, val, accent] of cards) {
      kpiRow.append(
        box(
          {
            flexGrow: 1,
            padding: 12,
            gap: 4,
            backgroundColor: "#0f172a",
            borderColor: "#1e293b",
            borderWidth: 1,
            borderRadius: 10,
          },
          [
            text(label, { height: 18, fontSize: 12, color: "#94a3b8" }),
            text(val, { height: 26, fontSize: 20, color: accent }),
          ]
        )
      );
    }

    // Populate task queue
    taskListContainer.clear();
    if (visibleTasks.length === 0) {
      taskListContainer.append(
        box(
          {
            padding: 24,
            backgroundColor: "#0f172a",
            borderRadius: 10,
            borderColor: "#1e293b",
            borderWidth: 1,
          },
          [text("No tasks match this filter.", { height: 22, fontSize: 14, color: "#64748b" })]
        )
      );
    } else {
      const activeId = selectedTaskId();
      for (const task of visibleTasks) {
        const taskAssigns = allAssignments.filter((a) => a.taskId === task.id);
        const hrs = taskAssigns.reduce((acc, a) => acc + a.allocatedHours, 0);
        const selected = task.id === activeId;
        const pColor = PRIORITY_COLORS[task.priority];

        const assigneeRow = box({
          flexDirection: "row",
          gap: 6,
          flexWrap: "wrap",
          alignItems: "center",
        });
        if (taskAssigns.length === 0) {
          assigneeRow.append(
            badge("Unassigned", { backgroundColor: "#1e293b", color: "#94a3b8" })
          );
        } else {
          for (const a of taskAssigns) {
            assigneeRow.append(
              badge(`${a.resourceName} (${a.allocatedHours}h)`, {
                backgroundColor: "#1e293b",
                color: a.resourceColor,
              })
            );
          }
        }

        const card = box(
          {
            padding: 12,
            gap: 8,
            backgroundColor: selected ? "#172554" : "#0f172a",
            hoverBackgroundColor: selected ? "#1e3a8a" : "#162033",
            borderColor: selected ? "#3b82f6" : "#1e293b",
            borderWidth: 1,
            borderRadius: 10,
          },
          [
            box(
              {
                flexDirection: "row",
                justifyContent: "space-between",
                alignItems: "center",
                gap: 8,
              },
              [
                text(task.title, {
                  height: 22,
                  fontSize: 15,
                  color: "#f8fafc",
                  flexGrow: 1,
                }),
                badge(task.priority.toUpperCase(), {
                  backgroundColor: pColor.bg,
                  color: pColor.fg,
                }),
              ]
            ),
            box(
              { flexDirection: "row", justifyContent: "space-between", alignItems: "center" },
              [
                text(`${task.project}  •  ${STATUS_LABELS[task.status]}`, {
                  height: 18,
                  fontSize: 12,
                  color: "#94a3b8",
                }),
                text(`${hrs}h / ${task.estimatedHours}h`, {
                  height: 18,
                  fontSize: 12,
                  color: hrs >= task.estimatedHours ? "#34d399" : "#cbd5e1",
                }),
              ]
            ),
            progress({
              value: Math.min(hrs, task.estimatedHours),
              max: Math.max(1, task.estimatedHours),
              style: {
                width: "100%",
                height: 6,
                accentColor: hrs >= task.estimatedHours ? "#34d399" : "#38bdf8",
              },
            }),
            assigneeRow,
          ]
        );
        card.onClick(() => selectedTaskId.set(task.id));
        taskListContainer.append(card);
      }
    }

    // Populate Assignment Inspector (right panel)
    inspectorContainer.clear();
    const activeTask = visibleTasks.find((t) => t.id === selectedTaskId()) || allTasks[0];
    if (!activeTask) {
      inspectorContainer.append(
        text("Select or create a task to assign resources.", {
          height: 24,
          fontSize: 14,
          color: "#64748b",
        })
      );
      return;
    }

    const taskAssigns = listAssignmentsForTask(activeTask.id);
    const totalTaskHrs = taskAssigns.reduce((acc, a) => acc + a.allocatedHours, 0);
    const statusOrder: TaskStatus[] = ["todo", "in_progress", "done"];
    const curStatusIdx = Math.max(0, statusOrder.indexOf(activeTask.status));

    const headerCard = box(
      {
        padding: 14,
        gap: 10,
        backgroundColor: "#0f172a",
        borderColor: "#1e293b",
        borderWidth: 1,
        borderRadius: 10,
      },
      [
        box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
          text(activeTask.title, { height: 26, fontSize: 18, color: "#f8fafc", flexGrow: 1 }),
          button(
            "Delete",
            {
              height: 28,
              paddingX: 10,
              backgroundColor: "#7f1d1d",
              hoverBackgroundColor: "#991b1b",
              borderRadius: 6,
              fontSize: 12,
            },
            () => {
              deleteTask(activeTask.id);
              bump();
              onStatusBanner(`Deleted task "${activeTask.title}".`);
            }
          ),
        ]),
        text(
          `Project: ${activeTask.project}  •  Allocated ${totalTaskHrs}h of ${activeTask.estimatedHours}h estimate`,
          { height: 20, fontSize: 13, color: "#94a3b8" }
        ),
        box({ flexDirection: "row", gap: 10, alignItems: "center" }, [
          text("Status:", { height: 20, fontSize: 13, color: "#cbd5e1", width: 54 }),
          select({
            options: ["To Do", "In Progress", "Done"],
            selectedIndex: curStatusIdx,
            style: { flexGrow: 1 },
            onChange: (label) => {
              const next: TaskStatus =
                label === "In Progress" ? "in_progress" : label === "Done" ? "done" : "todo";
              updateTaskStatus(activeTask.id, next);
              bump();
            },
          }),
        ]),
      ]
    );
    inspectorContainer.append(headerCard);

    // Assign resource form
    const assignable = resources.filter((r) => r.available);
    if (selectedResourceIdx >= assignable.length) selectedResourceIdx = 0;

    const assignCard = box(
      {
        padding: 14,
        gap: 10,
        backgroundColor: "#0f172a",
        borderColor: "#1e293b",
        borderWidth: 1,
        borderRadius: 10,
      },
      [
        text("Assign Resource to Task", { height: 22, fontSize: 15, color: "#f8fafc" }),
        assignable.length === 0
          ? text("No available resources. Enable or add one in the Resources tab.", {
              height: 22,
              fontSize: 13,
              color: "#fbbf24",
            })
          : box({ flexDirection: "row", gap: 8, alignItems: "center" }, [
              select({
                options: assignable.map(
                  (r) => `${r.name} (${r.allocatedHours}/${r.capacityHours}h)`
                ),
                selectedIndex: selectedResourceIdx,
                style: { flexGrow: 1 },
                onChange: (label) => {
                  const found = assignable.findIndex(
                    (r) => `${r.name} (${r.allocatedHours}/${r.capacityHours}h)` === label
                  );
                  if (found >= 0) selectedResourceIdx = found;
                },
              }),
              input({
                value: assignHoursText,
                placeholder: "Hrs",
                style: { width: 68 },
                onChange: (v) => {
                  assignHoursText = v;
                },
              }),
              button(
                "Assign",
                {
                  height: 38,
                  paddingX: 16,
                  backgroundColor: "#2563eb",
                  hoverBackgroundColor: "#3b82f6",
                  borderRadius: 8,
                  fontSize: 13,
                },
                () => {
                  const chosen = assignable[selectedResourceIdx];
                  if (!chosen) return;
                  const hrs = Math.max(1, Number(assignHoursText) || 4);
                  assignResourceToTask(activeTask.id, chosen.id, hrs);
                  const newTotal = chosen.allocatedHours + hrs;
                  if (newTotal > chosen.capacityHours) {
                    prism.notifications.show({
                      title: "Resource Over-Allocated",
                      body: `${chosen.name} is now at ${newTotal}h / ${chosen.capacityHours}h capacity.`,
                    });
                    onStatusBanner(
                      `Warning: ${chosen.name} exceeds weekly capacity (${newTotal}h / ${chosen.capacityHours}h).`
                    );
                  } else {
                    onStatusBanner(
                      `Assigned ${chosen.name} (+${hrs}h) to "${activeTask.title}".`
                    );
                  }
                  bump();
                }
              ),
            ]),
      ]
    );
    inspectorContainer.append(assignCard);

    // Current assignments for selected task
    const currentCard = box(
      {
        padding: 14,
        gap: 10,
        backgroundColor: "#0f172a",
        borderColor: "#1e293b",
        borderWidth: 1,
        borderRadius: 10,
      },
      [
        text(`Assigned Resources (${taskAssigns.length})`, {
          height: 22,
          fontSize: 15,
          color: "#f8fafc",
        }),
      ]
    );
    if (taskAssigns.length === 0) {
      currentCard.append(
        text("No resources assigned yet. Pick one above or click Quick Assign below.", {
          height: 20,
          fontSize: 13,
          color: "#64748b",
        })
      );
    } else {
      for (const a of taskAssigns) {
        currentCard.append(
          box(
            {
              flexDirection: "row",
              justifyContent: "space-between",
              alignItems: "center",
              padding: 10,
              backgroundColor: "#111c32",
              borderRadius: 8,
              gap: 8,
            },
            [
              box({ flexGrow: 1, gap: 2 }, [
                text(a.resourceName, { height: 20, fontSize: 14, color: a.resourceColor }),
                text(a.resourceRole, { height: 16, fontSize: 11, color: "#94a3b8" }),
              ]),
              button(
                "-2h",
                {
                  height: 28,
                  paddingX: 8,
                  backgroundColor: "#1e293b",
                  hoverBackgroundColor: "#334155",
                  borderRadius: 6,
                  fontSize: 12,
                },
                () => {
                  setAssignmentHours(a.id, a.allocatedHours - 2);
                  bump();
                }
              ),
              text(`${a.allocatedHours}h`, {
                height: 20,
                width: 40,
                fontSize: 13,
                color: "#f8fafc",
              }),
              button(
                "+2h",
                {
                  height: 28,
                  paddingX: 8,
                  backgroundColor: "#1e293b",
                  hoverBackgroundColor: "#334155",
                  borderRadius: 6,
                  fontSize: 12,
                },
                () => {
                  setAssignmentHours(a.id, a.allocatedHours + 2);
                  bump();
                }
              ),
              button(
                "Unassign",
                {
                  height: 28,
                  paddingX: 10,
                  backgroundColor: "#451a1a",
                  hoverBackgroundColor: "#7f1d1d",
                  borderRadius: 6,
                  fontSize: 12,
                },
                () => {
                  unassignResource(a.id);
                  bump();
                  onStatusBanner(`Unassigned ${a.resourceName}.`);
                }
              ),
            ]
          )
        );
      }
    }
    inspectorContainer.append(currentCard);

    // Quick-assign Resource Pool overview
    const poolCard = box(
      {
        padding: 14,
        gap: 8,
        backgroundColor: "#0f172a",
        borderColor: "#1e293b",
        borderWidth: 1,
        borderRadius: 10,
      },
      [text("Resource Pool Capacity", { height: 22, fontSize: 15, color: "#f8fafc" })]
    );
    for (const r of resources) {
      const barColor =
        r.utilizationPct > 100
          ? "#ef4444"
          : r.utilizationPct >= 85
            ? "#f59e0b"
            : r.color;
      poolCard.append(
        box({ gap: 4, paddingY: 4 }, [
          box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
            text(`${r.name}  •  ${r.role}`, {
              height: 18,
              fontSize: 13,
              color: r.available ? "#e2e8f0" : "#64748b",
            }),
            text(`${r.allocatedHours}h / ${r.capacityHours}h (${r.utilizationPct}%)`, {
              height: 18,
              fontSize: 12,
              color: barColor,
            }),
          ]),
          progress({
            value: Math.min(r.allocatedHours, r.capacityHours),
            max: r.capacityHours,
            style: { width: "100%", height: 6, accentColor: barColor },
          }),
        ])
      );
    }
    inspectorContainer.append(poolCard);
  });

  return box({ flexDirection: "column", gap: 14, width: "100%", flexGrow: 1 }, [
    kpiRow,
    addTaskBar,
    box({ flexDirection: "row", gap: 14, width: "100%", flexGrow: 1 }, [
      box({ flexDirection: "column", gap: 10, width: 470, height: "100%" }, [
        searchInput,
        filterRow,
        divider(),
        taskListContainer,
      ]),
      box({ flexDirection: "column", gap: 10, flexGrow: 1, height: "100%" }, [
        inspectorContainer,
      ]),
    ]),
  ]);
}
