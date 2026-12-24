/// <reference path="../../../../prism.d.ts" />
import type { ResourceUtilization } from "../db";

export function buildCapacityChartCommands(
  resources: ResourceUtilization[],
  width = 760,
  height = 170
): PrismCanvasCommand[] {
  const cmds: PrismCanvasCommand[] = [
    { type: "rect", x: 0, y: 0, width, height, color: "#0b1220", radius: 10 },
  ];

  if (resources.length === 0) {
    cmds.push({
      type: "text",
      x: 24,
      y: height / 2 - 8,
      text: "No resources yet. Add a team member or asset below.",
      color: "#64748b",
      fontSize: 13,
    });
    return cmds;
  }

  const padL = 20;
  const padR = 20;
  const padT = 26;
  const padB = 34;
  const chartW = Math.max(120, width - padL - padR);
  const chartH = Math.max(50, height - padT - padB);

  // 100% capacity reference line
  const maxPct = Math.max(120, ...resources.map((r) => r.utilizationPct));
  const line100Y = padT + chartH * (1 - 100 / maxPct);
  cmds.push({
    type: "line",
    x1: padL,
    y1: line100Y,
    x2: padL + chartW,
    y2: line100Y,
    thickness: 1,
    color: "#334155",
  });
  cmds.push({
    type: "text",
    x: padL + 4,
    y: Math.max(6, line100Y - 16),
    text: "100% capacity",
    color: "#64748b",
    fontSize: 10,
  });

  const gap = 14;
  const barW = Math.min(74, Math.max(24, (chartW - gap * (resources.length - 1)) / resources.length));

  resources.forEach((res, idx) => {
    const x = padL + idx * (barW + gap);
    const barH = Math.max(6, (Math.min(res.utilizationPct, maxPct) / maxPct) * chartH);
    const y = padT + chartH - barH;
    const fill =
      res.utilizationPct > 100
        ? "#ef4444"
        : res.utilizationPct >= 85
          ? "#f59e0b"
          : res.color || "#38bdf8";

    cmds.push({
      type: "rect",
      x,
      y: padT,
      width: barW,
      height: chartH,
      color: "#111c32",
      radius: 6,
    });
    cmds.push({
      type: "rect",
      x,
      y,
      width: barW,
      height: barH,
      color: fill,
      radius: 6,
    });
    cmds.push({
      type: "text",
      x: x + 4,
      y: Math.max(6, y - 16),
      text: `${res.utilizationPct}%`,
      color: "#e2e8f0",
      fontSize: 11,
    });
    const shortName = res.name.length > 10 ? `${res.name.slice(0, 9)}..` : res.name;
    cmds.push({
      type: "text",
      x: x + 2,
      y: padT + chartH + 8,
      text: shortName,
      color: "#94a3b8",
      fontSize: 11,
    });
  });

  return cmds;
}
