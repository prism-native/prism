# 120fps Animations & Motion

Prism's animation engine (`prism-core/src/animation.rs`) runs **natively in Rust on the VSync render loop**—crossing the JS bridge only once when an animation starts, and dropping back to 0% CPU idle (`ControlFlow::Wait`) the instant all tweens settle.

## 1. Automatic Hover Transitions (`transitionMs`)

Add `transitionMs` to any hoverable element to smoothly interpolate `backgroundColor` ↔ `hoverBackgroundColor`:

```ts
prism.ui.button("Hover me", {
  width: 150,
  height: 40,
  backgroundColor: "#2563eb",
  hoverBackgroundColor: "#38bdf8",
  borderRadius: 8,
  transitionMs: 180,
});
```

## 2. Automatic Layout Bounds Animations (`layoutTransitionMs`)

Add `layoutTransitionMs` to smoothly animate `x`, `y`, `width`, and `height` whenever Flexbox items reorder, expand, or collapse:

```ts
const panel = prism.ui.box({
  width: 240,
  height: 120,
  backgroundColor: "#111827",
  borderRadius: 12,
  layoutTransitionMs: 220,
});

// Later, resizing or moving smoothly animates bounds at VSync:
panel.setStyle({ width: 420, height: 180 });
```

## 3. Imperative Animations (`el.animate`)

Animate `translateX`, `translateY`, and `opacity` with `"linear"`, `"ease-out"`, `"ease-in-out"`, or `"spring"` curves:

```ts
const card = prism.ui.box({
  translateY: 20,
  opacity: 0,
  backgroundColor: "#111827",
  borderRadius: 14,
});

// Slide in and fade up with damped spring physics
card.animate({
  translateY: 0,
  opacity: 1,
  duration: 380,
  easing: "spring",
});
```
