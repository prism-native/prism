# Reactivity & JSX

Prism ships with a zero-dependency fine-grained **Signals** engine and a **JSX / hyperscript (`prism.h`)** factory built directly into the runtime.

## Signals, Computed & Effects

```ts
const { signal, computed, effect } = prism;

const count = signal(1);
const doubled = computed(() => count() * 2);

effect(() => {
  console.log("Count is now:", count(), "Doubled:", doubled());
});

count.set(5);            // triggers effect
count.update((c) => c + 1);
const raw = count.peek(); // reads without subscribing
```

## Reactive UI Bindings

Pass getter functions directly to `prism.ui` primitives or `prism.h`—only the affected node updates in Rust:

```ts
const name = prism.signal("Prism");

prism.ui.text(() => `Hello, ${name()}!`, {
  fontSize: 20,
  color: "#38bdf8",
});

prism.ui.progress({
  value: () => Math.min(100, name().length * 10),
  max: 100,
});
```

## Reactive Lists (`prism.ui.each`)

```ts
const items = prism.signal(["Alpha", "Beta"]);
const list = prism.ui.scroll({ flexGrow: 1, gap: 8 });

prism.ui.each(items, list, (item, index) =>
  prism.h("text", { style: { height: 24 } }, `${index + 1}. ${item}`)
);
```

## Components & JSX (`prism.h` / `prism.Fragment`)

Prism's embedded OXC transpiler automatically compiles `.tsx` / `.jsx` using `jsxFactory: "prism.h"` and `jsxFragmentFactory: "prism.Fragment"`:

```tsx
function Card({ title, children }: { title: string; children?: any[] }) {
  return (
    <box style={{ padding: 20, gap: 12, backgroundColor: "#111827", borderRadius: 12 }}>
      <text style={{ height: 24, fontSize: 16, color: "#f8fafc" }}>{title}</text>
      {children}
    </box>
  );
}
```

You can also call `prism.h("box", { style: ... }, ...children)` directly in plain `.ts` files without JSX syntax.
