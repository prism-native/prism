// Opt-in Vue-shaped API backed by Prism's native element and signal APIs.
export function ref<T>(initial: T) {
  const signal = prism.signal(initial);
  return {
    get value() { return signal(); },
    set value(next: T) { signal.set(next); },
  };
}

export function computed<T>(getter: () => T) { return ref(getter()); }
export function watch<T>(source: (() => T) | { value: T }, callback: (next: T, previous: T) => void) {
  let previous = typeof source === "function" ? source() : source.value;
  return prism.effect(() => {
    const next = typeof source === "function" ? source() : source.value;
    if (next !== previous) { const old = previous; previous = next; callback(next, old); }
  });
}

export function reactive<T extends object>(value: T): T { return value; }
export function onMounted(callback: () => void) { callback(); }
export function onUnmounted(_callback: () => void) {}
export function h(tag: any, props?: any, ...children: any[]) { return prism.h(tag, props, ...children); }
export function defineComponent<T>(component: T): T { return component; }

export function createApp(component: any, props?: any) {
  return {
    mount() {
      const root = typeof component === "function"
        ? component(props || {})
        : component && typeof component.setup === "function"
          ? component.setup(props || {})
          : component;
      const element = typeof root === "function" ? root() : root;
      prism.ui.mount(element);
      return element;
    },
    unmount() {},
  };
}

export default { ref, computed, watch, reactive, onMounted, onUnmounted, h, defineComponent, createApp };
