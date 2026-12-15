export interface CommandSpec {
  id: string;
  title: string;
  category?: string;
  shortcut?: string;
  handler?: (args?: any) => any;
}

export interface CommandSummary {
  id: string;
  title: string;
  category: string;
  shortcut: string | null;
}

const registry = new Map<string, CommandSpec>();

function toSummary(cmd: CommandSpec): CommandSummary {
  return {
    id: cmd.id,
    title: cmd.title,
    category: cmd.category || "General",
    shortcut: cmd.shortcut || null,
  };
}

function scoreMatch(cmd: CommandSpec, query: string): number {
  const q = query.trim().toLowerCase();
  if (!q) return 1;
  const title = cmd.title.toLowerCase();
  const cat = (cmd.category || "").toLowerCase();
  const id = cmd.id.toLowerCase();

  if (title === q || id === q) return 100;
  if (title.startsWith(q)) return 80;
  if (title.includes(q)) return 60;
  if (cat.includes(q) || id.includes(q)) return 40;

  // Subsequence fuzzy check
  let qi = 0;
  for (let i = 0; i < title.length && qi < q.length; i++) {
    if (title[i] === q[qi]) qi++;
  }
  return qi === q.length ? 20 : 0;
}

export const commandsPlugin = {
  register(spec: CommandSpec): CommandSummary {
    if (!spec || typeof spec.id !== "string" || typeof spec.title !== "string") {
      throw new Error("commands.register expects { id: string, title: string, handler?: fn }");
    }
    registry.set(spec.id, spec);
    if (spec.shortcut && typeof spec.handler === "function") {
      prism.app.onShortcut(spec.shortcut, () => spec.handler!());
    }
    return toSummary(spec);
  },

  unregister(payload: string | { id: string }): boolean {
    const id = typeof payload === "string" ? payload : payload?.id;
    return registry.delete(String(id));
  },

  list(): CommandSummary[] {
    return Array.from(registry.values()).map(toSummary);
  },

  search(query: string = ""): CommandSummary[] {
    return Array.from(registry.values())
      .map((cmd) => ({ cmd, score: scoreMatch(cmd, String(query || "")) }))
      .filter((entry) => entry.score > 0)
      .sort((a, b) => b.score - a.score || a.cmd.title.localeCompare(b.cmd.title))
      .map((entry) => toSummary(entry.cmd));
  },

  run(payload: string | { id: string; args?: any }): any {
    const id = typeof payload === "string" ? payload : payload?.id;
    const args = typeof payload === "object" && payload !== null ? payload.args : undefined;
    const cmd = registry.get(String(id));
    if (!cmd) throw new Error(`Unknown command '${id}'`);
    return typeof cmd.handler === "function" ? cmd.handler(args) : null;
  },
};

prism.plugins.register("commands", commandsPlugin, "1.0.0");
