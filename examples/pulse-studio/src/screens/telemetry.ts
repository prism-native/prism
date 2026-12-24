import { actionButton, cardStyle, palette, statPill } from "../theme";

export function buildChartCommands(
  samples: number[],
  threshold: number,
  width = 1040,
  height = 220
): PrismCanvasCommand[] {
  const cmds: PrismCanvasCommand[] = [];
  const padL = 44;
  const padR = 20;
  const padT = 24;
  const padB = 26;
  const plotW = width - padL - padR;
  const plotH = height - padT - padB;

  // Horizontal grid lines + Y-axis labels
  for (const pct of [0, 25, 50, 75, 100]) {
    const y = padT + plotH * (1 - pct / 100);
    cmds.push({
      type: "line",
      x1: padL,
      y1: y,
      x2: width - padR,
      y2: y,
      thickness: 1,
      color: "#1e293b",
    });
    cmds.push({
      type: "text",
      x: 8,
      y: y - 7,
      text: `${pct}%`,
      color: palette.faint,
      fontSize: 11,
    });
  }

  // Alert threshold line
  const threshY = padT + plotH * (1 - Math.max(0, Math.min(100, threshold)) / 100);
  cmds.push({
    type: "line",
    x1: padL,
    y1: threshY,
    x2: width - padR,
    y2: threshY,
    thickness: 1.5,
    color: palette.amber,
  });
  cmds.push({
    type: "text",
    x: width - padR - 108,
    y: Math.max(6, threshY - 16),
    text: `Threshold ${Math.round(threshold)}%`,
    color: palette.amber,
    fontSize: 11,
  });

  const count = Math.max(2, samples.length);
  const stepX = plotW / (count - 1);
  const barW = Math.max(6, stepX * 0.48);

  // Background workload bars
  for (let i = 0; i < samples.length; i++) {
    const val = Math.max(2, Math.min(100, samples[i]));
    const bh = (val / 100) * plotH;
    const bx = padL + i * stepX - barW * 0.5;
    const by = padT + plotH - bh;
    cmds.push({
      type: "rect",
      x: bx,
      y: by,
      width: barW,
      height: bh,
      radius: 3,
      color: val >= threshold ? "#fb718566" : "#6366f144",
    });
  }

  // Connected sparkline + vertices
  for (let i = 0; i < samples.length - 1; i++) {
    const x1 = padL + i * stepX;
    const y1 = padT + plotH * (1 - samples[i] / 100);
    const x2 = padL + (i + 1) * stepX;
    const y2 = padT + plotH * (1 - samples[i + 1] / 100);
    cmds.push({
      type: "line",
      x1,
      y1,
      x2,
      y2,
      thickness: 2.5,
      color: palette.cyan,
    });
  }

  const lastIdx = samples.length - 1;
  if (lastIdx >= 0) {
    const lx = padL + lastIdx * stepX;
    const ly = padT + plotH * (1 - samples[lastIdx] / 100);
    cmds.push({
      type: "circle",
      cx: lx,
      cy: ly,
      r: 5,
      color: palette.emerald,
      borderColor: "#ffffff",
      borderWidth: 1.5,
    });
  }

  return cmds;
}

export function createTelemetryScreen(notify: (msg: string) => void): PrismElement {
  const { box, text, slider, switch: toggle, canvas, badge } = prism.ui;

  const samples = prism.signal<number[]>([
    24, 28, 31, 26, 35, 42, 38, 33, 29, 36, 44, 51, 47, 39, 34, 41, 46, 53, 49, 43, 37, 45, 52, 48,
    40, 36, 42, 47, 44, 39,
  ]);
  const threshold = prism.signal(72);
  const liveSampling = prism.signal(true);
  const online = prism.signal(prism.network.isOnline());
  const uptimeSec = prism.signal(
    Math.round(prism.plugins.invoke<number>("system", "uptimeMs") / 1000)
  );

  prism.network.onChange((isUp) => online.set(isUp));

  const lanIp = prism.network.localIp() || "127.0.0.1";
  const osLabel = `${prism.env.os()} (${prism.env.arch()})`;
  const cpuLabel = `${prism.env.cpus()} logical cores`;

  const chartCommands = prism.computed(() => buildChartCommands(samples(), threshold()));

  setInterval(() => {
    uptimeSec.set(Math.round(prism.plugins.invoke<number>("system", "uptimeMs") / 1000));
    if (!liveSampling()) return;
    samples.update((prev) => {
      const last = prev[prev.length - 1] ?? 40;
      const delta = (Math.random() - 0.48) * 18;
      const next = Math.round(Math.max(10, Math.min(96, last + delta)));
      return prev.slice(1).concat(next);
    });
  }, 550);

  const displays = prism.screen.displays();
  const displaySummary =
    displays.length > 0
      ? displays
          .map(
            (d) =>
              `${d.name}: ${d.width}x${d.height} @ ${d.scaleFactor.toFixed(2)}x${
                d.isPrimary ? " (Primary)" : ""
              }`
          )
          .join("   •   ")
      : `Hostname: ${prism.env.hostname() || "local"}   •   Locale: ${prism.env.locale()}`;

  return box({ flexGrow: 1, flexDirection: "column", gap: 14 }, [
    box({ flexDirection: "row", gap: 12 }, [
      statPill("PLATFORM & ARCH", osLabel, palette.cyan),
      statPill("COMPUTE THREADS", cpuLabel, palette.emerald),
      statPill(
        "NETWORK & LAN IP",
        () => (online() ? `Online • ${lanIp}` : "Offline"),
        palette.indigoHover
      ),
      statPill("SESSION UPTIME", () => `${uptimeSec()}s`, palette.amber),
    ]),

    box(cardStyle, [
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
        box({ flexDirection: "column", gap: 2 }, [
          text("GPU 2D Vector Telemetry Canvas (wgpu SDF Pipeline)", {
            fontSize: 16,
            height: 24,
            color: palette.ink,
          }),
          text(displaySummary, { fontSize: 12, height: 18, color: palette.muted }),
        ]),
        box({ flexDirection: "row", gap: 10, alignItems: "center" }, [
          badge(
            () => {
              const cur = samples()[samples().length - 1] ?? 0;
              return `Load ${cur}%`;
            },
            { backgroundColor: "#1e293b", color: palette.cyan, height: 26, paddingX: 12 }
          ),
          actionButton("Simulate Spike", () => {
            samples.update((prev) => prev.slice(1).concat(92));
            notify("Injected 92% workload spike into GPU telemetry stream");
          }),
          actionButton(
            "Copy Snapshot JSON",
            () => {
              const report = JSON.stringify(
                {
                  os: prism.env.os(),
                  arch: prism.env.arch(),
                  cpus: prism.env.cpus(),
                  lanIp,
                  online: online(),
                  threshold: threshold(),
                  recentSamples: samples().slice(-10),
                },
                null,
                2
              );
              prism.clipboard.writeText(report);
              notify("Copied diagnostics JSON snapshot to clipboard");
            },
            "primary"
          ),
        ]),
      ]),

      canvas({
        commands: chartCommands,
        style: {
          width: "100%",
          height: 224,
          backgroundColor: "#09101d",
          borderColor: palette.border,
          borderWidth: 1,
          borderRadius: 10,
        },
      }),

      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center", gap: 18 }, [
        toggle({
          label: "Live Telemetry Stream",
          checked: liveSampling,
          onChange: (on) => {
            liveSampling.set(on);
            notify(on ? "Resumed live telemetry stream" : "Paused telemetry stream");
          },
        }),
        box({ flexGrow: 1, flexDirection: "row", alignItems: "center", gap: 12 }, [
          text(() => `Alert Threshold: ${Math.round(threshold())}%`, {
            fontSize: 12,
            height: 18,
            color: palette.amber,
          }),
          slider({
            min: 20,
            max: 95,
            step: 1,
            value: threshold,
            style: { flexGrow: 1 },
            onChange: (v) => threshold.set(v),
          }),
        ]),
      ]),
    ]),
  ]);
}
