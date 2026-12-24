/// <reference path="../../../../prism.d.ts" />
import { buildCapacityChartCommands } from "../components/capacity_chart";
import {
  createResource,
  deleteResource,
  listResources,
  toggleResourceAvailability,
} from "../db";

const { box, scroll, text, button, input, switch: toggle, progress, badge, canvas } = prism.ui;

const PALETTE = ["#38bdf8", "#a78bfa", "#34d399", "#fbbf24", "#f472b6", "#fb7185"];

export function createResourcesScreen(
  revision: PrismSignal<number>,
  bump: () => void,
  onStatusBanner: (msg: string) => void
): PrismElement {
  let nameDraft = "";
  let roleDraft = "";
  let capDraft = "40";
  let rateDraft = "95";

  const chartEl = canvas({
    style: { width: "100%", height: 170, borderRadius: 10 },
  });

  const nameInput = input({
    placeholder: "Resource / teammate name...",
    style: { flexGrow: 1 },
    onChange: (v) => {
      nameDraft = v;
    },
  });
  const roleInput = input({
    placeholder: "Role or capability...",
    style: { width: 180 },
    onChange: (v) => {
      roleDraft = v;
    },
  });
  const capInput = input({
    value: capDraft,
    placeholder: "Cap hrs",
    style: { width: 80 },
    onChange: (v) => {
      capDraft = v;
    },
  });
  const rateInput = input({
    value: rateDraft,
    placeholder: "$/hr",
    style: { width: 80 },
    onChange: (v) => {
      rateDraft = v;
    },
  });

  const addBar = box(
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
      nameInput,
      roleInput,
      capInput,
      rateInput,
      button(
        "+ Add Resource",
        {
          height: 38,
          paddingX: 14,
          backgroundColor: "#2563eb",
          hoverBackgroundColor: "#3b82f6",
          borderRadius: 8,
          fontSize: 13,
        },
        () => {
          if (!nameDraft.trim()) {
            onStatusBanner("Enter a resource name first.");
            return;
          }
          const existing = listResources();
          const color = PALETTE[existing.length % PALETTE.length];
          const cap = Number(capDraft) || 40;
          const rate = Number(rateDraft) || 85;
          createResource(nameDraft, roleDraft || "Contributor", cap, rate, color);
          nameDraft = "";
          roleDraft = "";
          nameInput.setValue("");
          roleInput.setValue("");
          bump();
          onStatusBanner(`Added resource (${cap}h/wk capacity).`);
        }
      ),
    ]
  );

  const listContainer = scroll({
    flexDirection: "column",
    gap: 10,
    flexGrow: 1,
    width: "100%",
  });

  prism.effect(() => {
    revision();
    const resources = listResources();
    chartEl.setCommands(buildCapacityChartCommands(resources, 860, 170));

    listContainer.clear();
    for (const r of resources) {
      const accent =
        r.utilizationPct > 100
          ? "#ef4444"
          : r.utilizationPct >= 85
            ? "#f59e0b"
            : r.color;

      const row = box(
        {
          padding: 14,
          gap: 10,
          backgroundColor: "#0f172a",
          borderColor: "#1e293b",
          borderWidth: 1,
          borderRadius: 10,
        },
        [
          box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center", gap: 12 }, [
            box({ flexGrow: 1, gap: 2 }, [
              text(r.name, { height: 22, fontSize: 16, color: r.color }),
              text(
                `${r.role}  •  $${r.hourlyRate}/hr  •  ${r.taskCount} assigned ${r.taskCount === 1 ? "task" : "tasks"}`,
                { height: 18, fontSize: 12, color: "#94a3b8" }
              ),
            ]),
            badge(`${r.allocatedHours}h / ${r.capacityHours}h (${r.utilizationPct}%)`, {
              backgroundColor: r.utilizationPct > 100 ? "#7f1d1d" : "#1e293b",
              color: accent,
            }),
            toggle({
              label: r.available ? "Available" : "Unavailable",
              checked: r.available,
              onChange: (on) => {
                toggleResourceAvailability(r.id, on);
                bump();
              },
            }),
            button(
              "Remove",
              {
                height: 30,
                paddingX: 12,
                backgroundColor: "#451a1a",
                hoverBackgroundColor: "#7f1d1d",
                borderRadius: 6,
                fontSize: 12,
              },
              () => {
                deleteResource(r.id);
                bump();
                onStatusBanner(`Removed resource "${r.name}".`);
              }
            ),
          ]),
          progress({
            value: Math.min(r.allocatedHours, r.capacityHours),
            max: r.capacityHours,
            style: { width: "100%", height: 8, accentColor: accent },
          }),
        ]
      );
      listContainer.append(row);
    }
  });

  return box({ flexDirection: "column", gap: 14, width: "100%", flexGrow: 1 }, [
    box(
      {
        padding: 12,
        gap: 8,
        backgroundColor: "#0f172a",
        borderColor: "#1e293b",
        borderWidth: 1,
        borderRadius: 10,
      },
      [
        text("Team Capacity Utilization (GPU Canvas)", {
          height: 20,
          fontSize: 14,
          color: "#f8fafc",
        }),
        chartEl,
      ]
    ),
    addBar,
    listContainer,
  ]);
}
