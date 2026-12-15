export type LogLevel = "debug" | "info" | "warn" | "error";

export interface LogEntry {
  timestamp: string;
  timeMs: number;
  level: LogLevel;
  message: string;
  context?: Record<string, any>;
}

const MAX_ENTRIES = 500;
const entries: LogEntry[] = [];

function normalizePayload(payload: any): { message: string; context?: Record<string, any> } {
  if (typeof payload === "string") return { message: payload };
  if (payload && typeof payload === "object" && "message" in payload) {
    return { message: String(payload.message), context: payload.context };
  }
  return { message: payload == null ? "" : JSON.stringify(payload) };
}

function record(level: LogLevel, payload: any): LogEntry {
  const { message, context } = normalizePayload(payload);
  const now = new Date();
  const entry: LogEntry = {
    timestamp: now.toISOString(),
    timeMs: now.getTime(),
    level,
    message,
    ...(context ? { context } : {}),
  };
  entries.push(entry);
  if (entries.length > MAX_ENTRIES) entries.shift();

  const tag = `[${level.toUpperCase()}]`;
  const suffix = context ? " " + JSON.stringify(context) : "";
  if (level === "error") console.error(`${tag} ${message}${suffix}`);
  else if (level === "warn") console.warn(`${tag} ${message}${suffix}`);
  else console.log(`${tag} ${message}${suffix}`);

  return entry;
}

function formatEntries(list: LogEntry[] = entries): string {
  return list
    .map(
      (e) =>
        `${e.timestamp} [${e.level.toUpperCase()}] ${e.message}${
          e.context ? " " + JSON.stringify(e.context) : ""
        }`
    )
    .join("\n");
}

export const loggerPlugin = {
  debug: (payload: any) => record("debug", payload),
  info: (payload: any) => record("info", payload),
  warn: (payload: any) => record("warn", payload),
  error: (payload: any) => record("error", payload),
  history(opts?: { level?: LogLevel; limit?: number }): LogEntry[] {
    const filtered = opts?.level ? entries.filter((e) => e.level === opts.level) : entries.slice();
    return opts?.limit && opts.limit > 0 ? filtered.slice(-opts.limit) : filtered;
  },
  format: () => formatEntries(entries),
  saveToFile(payload: string | { path: string }): boolean {
    const target = typeof payload === "string" ? payload : payload?.path;
    if (!target) throw new Error("logger.saveToFile requires a file path");
    return prism.fs.writeText(target, formatEntries(entries));
  },
  clear(): number {
    const count = entries.length;
    entries.length = 0;
    return count;
  },
};

prism.plugins.register("logger", loggerPlugin, "1.0.0");
