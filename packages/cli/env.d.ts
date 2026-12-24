/// <reference lib="es2024" />

// Zero-dependency Node.js 22+ ambient declarations for `@prism-native/cli`
// so editor type-checking works cleanly without requiring `@types/node`.

declare module "node:crypto" {
  const crypto: {
    createHash(algorithm: string): {
      update(data: Uint8Array | string): {
        digest(encoding: "hex"): string;
      };
    };
  };
  export default crypto;
}

declare module "node:fs" {
  const fs: {
    existsSync(path: string): boolean;
    readFileSync(path: string, encoding: BufferEncoding): string;
    mkdirSync(path: string, options?: { recursive?: boolean }): string | undefined;
    writeFileSync(path: string, data: Uint8Array | string): void;
    chmodSync(path: string, mode: number): void;
    renameSync(oldPath: string, newPath: string): void;
  };
  export default fs;
}

declare module "node:os" {
  const os: {
    homedir(): string;
  };
  export default os;
}

declare module "node:path" {
  const path: {
    basename(p: string): string;
    dirname(p: string): string;
    resolve(...paths: string[]): string;
    join(...paths: string[]): string;
  };
  export default path;
}

declare module "node:child_process" {
  type StdioOption = "inherit" | "pipe" | "ignore";
  export function spawnSync(
    command: string,
    args?: readonly string[],
    options?: {
      stdio?: StdioOption | readonly StdioOption[];
      cwd?: string;
      shell?: boolean;
    }
  ): { status: number | null; error?: Error };
}

declare module "node:url" {
  export function fileURLToPath(url: string): string;
}

declare module "node:module" {
  export function stripTypeScriptTypes(code: string): string;
}

type BufferEncoding = "utf8" | "utf-8";

interface ImportMeta {
  readonly url: string;
  readonly dirname: string;
  readonly filename: string;
}

declare const process: {
  readonly versions: { readonly node: string };
  readonly platform: string;
  readonly arch: string;
  readonly pid: number;
  readonly execPath: string;
  readonly argv: string[];
  readonly env: Record<string, string | undefined>;
  exit(code?: number): never;
  cwd(): string;
  chdir(directory: string): void;
};

declare const Buffer: {
  from(data: ArrayBuffer | Uint8Array | string): Uint8Array;
};

declare const console: {
  log(...args: unknown[]): void;
  warn(...args: unknown[]): void;
  error(...args: unknown[]): void;
};

declare function fetch(
  url: string,
  init?: {
    redirect?: "follow" | "error" | "manual";
    headers?: Record<string, string>;
  }
): Promise<{
  readonly ok: boolean;
  readonly status: number;
  arrayBuffer(): Promise<ArrayBuffer>;
  text(): Promise<string>;
  json(): Promise<unknown>;
}>;
