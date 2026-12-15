interface CacheEntry {
  value: any;
  expiresAt: number | null;
}

const bucket = new Map<string, CacheEntry>();
let hits = 0;
let misses = 0;

function extractKey(payload: string | { key: string }): string {
  return typeof payload === "string" ? payload : String(payload?.key ?? "");
}

function isExpired(entry: CacheEntry): boolean {
  return entry.expiresAt !== null && Date.now() > entry.expiresAt;
}

export const cachePlugin = {
  set(payload: { key: string; value: any; ttlMs?: number }): boolean {
    if (!payload || typeof payload.key !== "string") {
      throw new Error("cache.set expects { key: string, value: any, ttlMs?: number }");
    }
    const expiresAt =
      typeof payload.ttlMs === "number" && payload.ttlMs > 0 ? Date.now() + payload.ttlMs : null;
    bucket.set(payload.key, { value: payload.value, expiresAt });
    return true;
  },

  get<T = any>(payload: string | { key: string }): T | null {
    const key = extractKey(payload);
    const entry = bucket.get(key);
    if (!entry) {
      misses++;
      return null;
    }
    if (isExpired(entry)) {
      bucket.delete(key);
      misses++;
      return null;
    }
    hits++;
    return entry.value as T;
  },

  has(payload: string | { key: string }): boolean {
    const key = extractKey(payload);
    const entry = bucket.get(key);
    if (!entry) return false;
    if (isExpired(entry)) {
      bucket.delete(key);
      return false;
    }
    return true;
  },

  invalidate(payload: string | { key: string }): boolean {
    return bucket.delete(extractKey(payload));
  },

  prune(): number {
    let pruned = 0;
    for (const [key, entry] of Array.from(bucket.entries())) {
      if (isExpired(entry)) {
        bucket.delete(key);
        pruned++;
      }
    }
    return pruned;
  },

  clear(): void {
    bucket.clear();
    hits = 0;
    misses = 0;
  },

  stats() {
    cachePlugin.prune();
    return {
      size: bucket.size,
      hits,
      misses,
    };
  },
};

prism.plugins.register("cache", cachePlugin, "1.0.0");
