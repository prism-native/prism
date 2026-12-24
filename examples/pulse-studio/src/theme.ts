export const palette = {
  bg: "#070b14",
  surface: "#0e1525",
  surfaceAlt: "#141e33",
  surfaceHover: "#1d2b47",
  border: "#1f2d47",
  borderBright: "#38bdf8",
  ink: "#f1f5f9",
  muted: "#94a3b8",
  faint: "#64748b",
  cyan: "#38bdf8",
  indigo: "#6366f1",
  indigoHover: "#818cf8",
  emerald: "#34d399",
  amber: "#fbbf24",
  rose: "#fb7185",
};

export const cardStyle: PrismStyle = {
  flexDirection: "column",
  gap: 12,
  padding: 18,
  backgroundColor: palette.surface,
  borderColor: palette.border,
  borderWidth: 1,
  borderRadius: 12,
  shadowColor: "#00000055",
  shadowBlur: 12,
  shadowOffsetY: 4,
};

export function actionButton(
  label: MaybeReactive<string>,
  onClick: () => void,
  variant: "primary" | "ghost" | "danger" = "ghost"
): PrismElement {
  const bg =
    variant === "primary"
      ? palette.indigo
      : variant === "danger"
      ? "#881337"
      : palette.surfaceAlt;
  const hover =
    variant === "primary"
      ? palette.indigoHover
      : variant === "danger"
      ? "#be123c"
      : palette.surfaceHover;

  return prism.ui.button(
    label,
    {
      height: 34,
      paddingX: 14,
      backgroundColor: bg,
      hoverBackgroundColor: hover,
      borderColor: variant === "ghost" ? palette.border : "#00000000",
      borderWidth: variant === "ghost" ? 1 : 0,
      borderRadius: 8,
      fontSize: 13,
      color: palette.ink,
      transitionMs: 120,
    },
    onClick
  );
}

export function statPill(title: string, value: MaybeReactive<string>, accent = palette.cyan): PrismElement {
  return prism.ui.box(
    {
      flexGrow: 1,
      flexDirection: "column",
      gap: 4,
      padding: 14,
      backgroundColor: palette.surface,
      borderColor: palette.border,
      borderWidth: 1,
      borderRadius: 10,
    },
    [
      prism.ui.text(title, { fontSize: 11, height: 16, color: palette.faint }),
      prism.ui.text(value, { fontSize: 18, height: 26, color: accent }),
    ]
  );
}
