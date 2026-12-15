# Accessibility & Keyboard Navigation

Prism provides first-class keyboard navigation, visible focus rings, global keyboard shortcuts, and a structured accessibility tree (`prism-core/src/a11y.rs`).

## Keyboard Navigation

All interactive primitives (`button`, `input`, `textarea`, `checkbox`, `switch`, `slider`, `select`) are keyboard-focusable:

| Key | Behavior |
| :--- | :--- |
| `Tab` / `Shift+Tab` | Cycles focus forward / backward with a `#38bdf8` GPU focus ring. |
| `Space` / `Enter` | Activates focused `button`, toggles `checkbox`/`switch`, or opens `select`. |
| `ArrowLeft` / `ArrowRight` | Steps focused `slider` by `step`, or moves text caret in `input`/`textarea`. |
| `ArrowUp` / `ArrowDown` | Cycles options on a focused `select`. |
| `Shift+Arrow` / `Home` / `End` / `Ctrl+A` | Text selection & navigation in `input` and `textarea`. |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Native OS clipboard copy, cut, and paste. |
| `Escape` | Closes open dropdowns and clears focus. |

## Global Keyboard Shortcuts

Register app-wide shortcuts via `prism.app.onShortcut`:

```ts
prism.app.onShortcut("Ctrl+K", () => {
  console.log("Command palette triggered!");
});

prism.app.onShortcut("Ctrl+Shift+S", () => {
  prism.dialog.alert("Saved", "Document saved via shortcut.");
});
```

## Semantic Accessibility Metadata

Attach `ariaLabel` and `role` via props or element methods:

```ts
const saveBtn = prism.h(
  "button",
  { ariaLabel: "Save Document", role: "Button", onClick: save },
  "Save"
);
```

In headless tests, inspect the generated accessibility tree with `prism.test.a11yTree()`.
