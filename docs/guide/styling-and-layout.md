# Styling, Flexbox & RTL

Prism uses **Taffy 0.16** for CSS Flexbox layout and a custom **WGSL SDF shader** for visual styling.

## Layout Properties

| Property | Values | Notes |
| :--- | :--- | :--- |
| `display` | `"flex"` \| `"none"` | `"none"` hides the node and removes it from layout. |
| `flexDirection` | `"column"` \| `"row"` \| `"column-reverse"` \| `"row-reverse"` | Defaults to `"column"`. |
| `flexWrap` | `"nowrap"` \| `"wrap"` \| `"wrap-reverse"` | Wraps overflowing flex items. |
| `alignItems` | `"start"` \| `"center"` \| `"end"` \| `"stretch"` | Cross-axis alignment. |
| `justifyContent` | `"start"` \| `"center"` \| `"end"` \| `"space-between"` \| `"space-around"` \| `"space-evenly"` | Main-axis distribution. |
| `flexGrow`, `flexShrink` | `number` | Flex sizing weights. |
| `width`, `height`, `minWidth`, `minHeight`, `maxWidth`, `maxHeight` | `number` (px) \| `"100%"` \| `"auto"` | Supports px numbers or percentage strings. |
| `padding`, `paddingX`, `paddingY`, `margin`, `marginX`, `marginY`, `gap` | `number` (px) | Spacing in logical pixels. |
| `overflow` | `"visible"` \| `"hidden"` \| `"scroll"` | `"hidden"` and `"scroll"` apply GPU scissor clipping. |

## Visual & Typography Properties

```ts
const card = prism.ui.box({
  backgroundColor: "#111827",
  hoverBackgroundColor: "#1e293b",
  gradientTo: "#0f172a",       // vertical linear gradient
  borderColor: "#334155",
  focusBorderColor: "#38bdf8",
  borderWidth: 1,
  borderRadius: 14,
  shadowColor: "#00000066",    // soft SDF drop shadow
  shadowBlur: 16,
  shadowOffsetY: 6,
  opacity: 0.95,
  color: "#f8fafc",
  placeholderColor: "#64748b",
  accentColor: "#2563eb",      // checkbox, switch, slider, progress, select active color
  fontSize: 15,
  textAlign: "left",           // "left" | "center" | "right"
});
```

Colors accept `#RGB`, `#RRGGBB`, or `#RRGGBBAA` hex strings.

## Right-to-Left (RTL) & BiDi Support

Set `direction: "rtl"` on any container to automatically mirror `row` ↔ `row-reverse` Flexbox layout while `cosmic-text` handles Unicode BiDi shaping (Arabic, Hebrew, mixed scripts):

```ts
prism.ui.box({
  flexDirection: "row",
  direction: "rtl",
  gap: 12,
}, [firstButton, secondButton]);
```
