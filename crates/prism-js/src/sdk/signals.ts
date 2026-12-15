(function () {
  let currentEffect: (() => void) | null = null;

  function effect(fn) {
    const runner = () => {
      const prev = currentEffect;
      currentEffect = runner;
      try {
        fn();
      } finally {
        currentEffect = prev;
      }
    };
    runner();
    return runner;
  }

  function signal(initialValue) {
    let value = initialValue;
    const subscribers = new Set<() => void>();

    function read() {
      if (currentEffect) subscribers.add(currentEffect);
      return value;
    }

    read.get = read;
    read.peek = () => value;
    read.set = (next) => {
      const resolved = typeof next === "function" ? next(value) : next;
      if (!Object.is(value, resolved)) {
        value = resolved;
        for (const sub of Array.from(subscribers)) sub();
      }
      return value;
    };
    read.update = (fn) => read.set(fn(value));
    read.subscribe = (fn) => {
      subscribers.add(fn);
      return () => subscribers.delete(fn);
    };
    return read;
  }

  function computed(fn) {
    const out = signal(undefined);
    effect(() => out.set(fn()));
    return out;
  }

  function bindReactive(valOrFn, apply) {
    if (typeof valOrFn === "function") {
      effect(() => apply(valOrFn()));
    } else if (valOrFn !== undefined) {
      apply(valOrFn);
    }
  }

  globalThis.__prismInternal.bindReactive = bindReactive;
  globalThis.prism.signal = signal;
  globalThis.prism.computed = computed;
  globalThis.prism.effect = effect;
})();
