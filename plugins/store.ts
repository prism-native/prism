const PREFIX = "prism.store:";
const memory = new Map<string, any>();

function fullKey(key: string): string {
  return PREFIX + String(key);
}

function decode(raw: string | null): any {
  if (raw === null) return undefined;
  try {
    return JSON.parse(raw);
  } catch {
    return raw;
  }
}

export const storePlugin = {
  get<T = any>(payload: string | { key: string; fallback?: T }): T | null {
    const key = typeof payload === "string" ? payload : payload.key;
    const fallback = typeof payload === "object" && payload !== null ? payload.fallback : null;
    if (memory.has(key)) {
      return memory.get(key) as T;
    }
    const val = decode(prism.storage.get(fullKey(key)));
    if (val !== undefined) {
      memory.set(key, val);
      return val as T;
    }
    return (fallback ?? null) as T | null;
  },

  set(payload: { key: string; value: any }): any {
    if (!payload || typeof payload.key !== "string") {
      throw new Error("store.set expects { key: string, value: any }");
    }
    memory.set(payload.key, payload.value);
    prism.storage.set(fullKey(payload.key), JSON.stringify(payload.value));
    return payload.value;
  },

  patch(payload: { key: string; value: Record<string, any> }): Record<string, any> {
    if (!payload || typeof payload.key !== "string" || typeof payload.value !== "object") {
      throw new Error("store.patch expects { key: string, value: object }");
    }
    const existing = storePlugin.get<Record<string, any>>({ key: payload.key, fallback: {} });
    const base = existing && typeof existing === "object" && !Array.isArray(existing) ? existing : {};
    const merged = Object.assign({}, base, payload.value);
    storePlugin.set({ key: payload.key, value: merged });
    return merged;
  },

  has(payload: string | { key: string }): boolean {
    const key = typeof payload === "string" ? payload : payload.key;
    return memory.has(key) || prism.storage.get(fullKey(key)) !== null;
  },

  delete(payload: string | { key: string }): boolean {
    const key = typeof payload === "string" ? payload : payload.key;
    const existed = storePlugin.has(key);
    memory.delete(key);
    prism.storage.remove(fullKey(key));
    return existed;
  },

  all(): Record<string, any> {
    const out: Record<string, any> = {};
    for (const k of prism.storage.keys()) {
      if (k.startsWith(PREFIX)) {
        out[k.slice(PREFIX.length)] = decode(prism.storage.get(k));
      }
    }
    for (const [k, v] of Array.from(memory.entries())) {
      out[k] = v;
    }
    return out;
  },

  clear(): number {
    let removed = memory.size;
    memory.clear();
    for (const k of prism.storage.keys()) {
      if (k.startsWith(PREFIX)) {
        prism.storage.remove(k);
        removed++;
      }
    }
    return removed;
  },
};

prism.plugins.register("store", storePlugin, "1.0.0");
