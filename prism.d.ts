/// <reference lib="es2024" />

declare type PrismDimension = number | string;
declare type MaybeReactive<T> = T | (() => T);

declare interface PrismFileFilter {
  name: string;
  extensions: string[];
}

declare interface PrismStyle {
  display?: "flex" | "none";
  overflow?: "visible" | "hidden" | "scroll";
  direction?: "ltr" | "rtl";
  flexDirection?: "row" | "row-reverse" | "column" | "column-reverse";
  flexWrap?: "nowrap" | "wrap" | "wrap-reverse";
  alignItems?: "start" | "flex-start" | "center" | "end" | "flex-end" | "stretch";
  justifyContent?:
    | "start"
    | "flex-start"
    | "center"
    | "end"
    | "flex-end"
    | "space-between"
    | "space-around"
    | "space-evenly";
  flexGrow?: number;
  flexShrink?: number;
  gap?: number;
  padding?: number;
  paddingX?: number;
  paddingY?: number;
  margin?: number;
  marginX?: number;
  marginY?: number;
  width?: PrismDimension;
  height?: PrismDimension;
  minWidth?: PrismDimension;
  minHeight?: PrismDimension;
  maxWidth?: PrismDimension;
  maxHeight?: PrismDimension;
  backgroundColor?: string;
  hoverBackgroundColor?: string;
  gradientTo?: string;
  borderColor?: string;
  focusBorderColor?: string;
  borderWidth?: number;
  borderRadius?: number;
  shadowColor?: string;
  shadowBlur?: number;
  shadowOffsetY?: number;
  opacity?: number;
  translateX?: number;
  translateY?: number;
  transitionMs?: number;
  layoutTransitionMs?: number;
  accentColor?: string;
  color?: string;
  placeholderColor?: string;
  fontSize?: number;
  textAlign?: "left" | "center" | "right";
  objectFit?: "cover" | "contain" | "fill";
}

declare interface PrismAnimateSpec {
  translateX?: number;
  translateY?: number;
  opacity?: number;
  duration?: number;
  easing?: "linear" | "ease-out" | "ease-in-out" | "spring";
}

declare interface PrismElement {
  readonly id: number;
  setText(text: string): this;
  getText(): string;
  setValue(val: string | number): this;
  getValue(): string;
  setChecked(checked: boolean): this;
  setPlaceholder(text: string): this;
  setSrc(src: string): this;
  setCommands(commands: PrismCanvasCommand[]): this;
  setOptions(options: string[]): this;
  setSelectedIndex(index: number): this;
  setStyle(style: PrismStyle): this;
  setVisible(visible: boolean): this;
  setAriaLabel(label: string): this;
  setRole(role: string): this;
  animate(spec: PrismAnimateSpec): this;
  append(...children: (PrismElement | PrismElement[] | null | undefined)[]): this;
  remove(child: PrismElement): this;
  clear(): this;
  onClick(fn: () => void): this;
  onContextMenu(fn: (pos: { x: number; y: number }) => void): this;
  onChange(fn: (value: any) => void): this;
  onSubmit(fn: (value: string) => void): this;
}

declare interface PrismSignal<T> {
  (): T;
  get(): T;
  peek(): T;
  set(next: T | ((prev: T) => T)): T;
  update(fn: (prev: T) => T): T;
  subscribe(fn: () => void): () => void;
}

declare interface PrismRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

declare interface PrismA11yNode {
  id: number;
  role: string;
  name: string | null;
  bounds: [number, number, number, number];
  focused: boolean;
  checked: boolean | null;
  value: number | null;
}

declare interface PrismPluginInfo {
  name: string;
  version: string;
  kind: "native" | "js";
  commands: string[];
}

declare interface PrismUpdateInfo {
  available: boolean;
  currentVersion: string;
  latestVersion: string;
  notes: string;
  url: string;
  sha256?: string;
  signatureVerified?: boolean;
}

declare interface PrismResponse {
  ok: boolean;
  status: number;
  text(): Promise<string>;
  json<T = any>(): Promise<T>;
}

declare class WebSocket {
  static readonly CONNECTING: 0;
  static readonly OPEN: 1;
  static readonly CLOSING: 2;
  static readonly CLOSED: 3;
  readonly url: string;
  readonly readyState: number;
  onopen: ((ev: { type: "open" }) => void) | null;
  onmessage: ((ev: { type: "message"; data: string }) => void) | null;
  onclose: ((ev: { type: "close" }) => void) | null;
  onerror: ((ev: { type: "error"; message: string }) => void) | null;
  constructor(url: string);
  send(data: string): void;
  close(): void;
}

declare type PrismCanvasCommand =
  | {
      type: "rect";
      x: number;
      y: number;
      width: number;
      height: number;
      color: string;
      radius?: number;
      borderColor?: string;
      borderWidth?: number;
    }
  | {
      type: "circle";
      cx: number;
      cy: number;
      r: number;
      color: string;
      borderColor?: string;
      borderWidth?: number;
    }
  | {
      type: "line";
      x1: number;
      y1: number;
      x2: number;
      y2: number;
      thickness?: number;
      color: string;
    }
  | {
      type: "text";
      x: number;
      y: number;
      text: string;
      color?: string;
      fontSize?: number;
    };

declare interface PrismDisplayInfo {
  name: string;
  width: number;
  height: number;
  scaleFactor: number;
  x: number;
  y: number;
  isPrimary: boolean;
}

declare interface PrismSpawnedProcess {
  readonly id: number;
  readonly pid: number;
  write(data: string): boolean;
  kill(): boolean;
}

declare interface PrismFsStat {
  isFile: boolean;
  isDir: boolean;
  size: number;
  modifiedMs: number;
}

declare interface PrismEventMap {
  "app-ready": Record<string, never>;
  "app-activate": Record<string, never>;
  "app-suspend": Record<string, never>;
  "app-resume": Record<string, never>;
  "app-quit": Record<string, never>;
  "second-instance": string[];
  "deep-link": { url: string };
  "display-changed": { x?: number; y?: number; scaleFactor?: number };
  "network-status": { online: boolean };
  "process-exit": { command: string; args: string[]; status: number };
  "window-focus": { isMain: boolean };
  "window-blur": { isMain: boolean };
  "window-close-requested": { isMain: boolean };
}

declare interface PrismDbHandle {
  readonly id: number;
  execute(sql: string, params?: Array<string | number | boolean | null>): number;
  query<T = Record<string, any>>(sql: string, params?: Array<string | number | boolean | null>): T[];
  close(): boolean;
}

declare const console: {
  log(...args: any[]): void;
  info(...args: any[]): void;
  debug(...args: any[]): void;
  warn(...args: any[]): void;
  error(...args: any[]): void;
};

declare function fetch(
  url: string,
  opts?: { method?: string; headers?: Record<string, string>; body?: string }
): Promise<PrismResponse>;
declare function setTimeout(fn: () => void, ms?: number): number;
declare function clearTimeout(id: number): void;
declare function setInterval(fn: () => void, ms?: number): number;
declare function clearInterval(id: number): void;
declare function queueMicrotask(fn: () => void): void;

declare const prism: {
  signal<T>(initialValue: T): PrismSignal<T>;
  computed<T>(fn: () => T): PrismSignal<T>;
  effect(fn: () => void): () => void;
  h(tag: string | symbol | ((props: any) => any), props?: Record<string, any> | null, ...children: any[]): any;
  readonly Fragment: symbol;
  ui: {
    box(style?: MaybeReactive<PrismStyle>, children?: PrismElement[]): PrismElement;
    scroll(style?: MaybeReactive<PrismStyle>, children?: PrismElement[]): PrismElement;
    text(content?: MaybeReactive<string>, style?: MaybeReactive<PrismStyle>): PrismElement;
    button(label?: MaybeReactive<string>, style?: MaybeReactive<PrismStyle>, onClick?: () => void): PrismElement;
    input(opts?: {
      value?: MaybeReactive<string>;
      placeholder?: string;
      secure?: boolean;
      style?: PrismStyle;
      onChange?: (val: string) => void;
      onSubmit?: (val: string) => void;
    }): PrismElement;
    textarea(opts?: {
      value?: MaybeReactive<string>;
      placeholder?: string;
      style?: PrismStyle;
      onChange?: (val: string) => void;
    }): PrismElement;
    image(opts?: { src?: MaybeReactive<string>; style?: PrismStyle }): PrismElement;
    canvas(opts?: {
      commands?: MaybeReactive<PrismCanvasCommand[]>;
      style?: PrismStyle;
    }): PrismElement;
    webview(opts?: { url?: string; style?: PrismStyle; onClick?: (url: string) => void }): PrismElement;
    select(opts?: {
      options?: string[];
      selectedIndex?: number;
      style?: PrismStyle;
      onChange?: (val: string) => void;
    }): PrismElement;
    checkbox(opts?: {
      label?: string;
      checked?: MaybeReactive<boolean>;
      style?: PrismStyle;
      onChange?: (checked: boolean) => void;
    }): PrismElement;
    switch(opts?: {
      label?: string;
      checked?: MaybeReactive<boolean>;
      style?: PrismStyle;
      onChange?: (checked: boolean) => void;
    }): PrismElement;
    slider(opts?: {
      min?: number;
      max?: number;
      step?: number;
      value?: MaybeReactive<number>;
      style?: PrismStyle;
      onChange?: (val: number) => void;
    }): PrismElement;
    progress(opts?: { value?: MaybeReactive<number>; max?: number; style?: PrismStyle }): PrismElement;
    divider(style?: PrismStyle): PrismElement;
    badge(label?: MaybeReactive<string>, style?: MaybeReactive<PrismStyle>): PrismElement;
    tabs(opts?: {
      items?: { id: string; label: string }[];
      activeId?: string;
      style?: PrismStyle;
      onChange?: (id: string) => void;
    }): PrismElement & { setActive(id: string): void };
    each<T>(
      listSignal: MaybeReactive<T[]>,
      container: PrismElement,
      renderItem: (item: T, index: number) => PrismElement | null | undefined
    ): PrismElement;
    mount(rootElement: PrismElement): void;
  };
  dialog: {
    openFile(title?: string | { title?: string; defaultPath?: string; filters?: PrismFileFilter[] }): string | null;
    openFiles(options?: { title?: string; defaultPath?: string; filters?: PrismFileFilter[] }): string[];
    saveFile(
      title?: string | { title?: string; defaultPath?: string; filters?: PrismFileFilter[] }
    ): string | null;
    openFolder(title?: string): string | null;
    alert(title?: string, message?: string): void;
    confirm(title?: string, message?: string): boolean;
  };
  fs: {
    readText(path: string): string;
    writeText(path: string, content: string): boolean;
    readBytes(path: string): string;
    writeBytes(path: string, base64: string): boolean;
    exists(path: string): boolean;
    mkdir(path: string): boolean;
    remove(path: string): boolean;
    rename(from: string, to: string): boolean;
    copy(from: string, to: string): boolean;
    stat(path: string): PrismFsStat;
    readDir(path: string): string[];
    watch(path: string, cb: (changedPath: string) => void): number;
    unwatch(id: number): boolean;
  };
  path: {
    home(): string;
    desktop(): string;
    documents(): string;
    downloads(): string;
    appData(): string;
    temp(): string;
    join(...parts: string[]): string;
  };
  theme: {
    current(): "dark" | "light";
    onChange(fn: (theme: "dark" | "light") => void): void;
  };
  menu: {
    popup(
      items: Array<
        | "---"
        | { separator: true }
        | { id?: string; label: string; onClick?: () => void }
      >
    ): void;
    setBar(
      menus: Array<{
        label: string;
        items: Array<
          | "---"
          | { separator: true }
          | { id?: string; label: string; onClick?: () => void }
        >;
      }>
    ): void;
  };
  notifications: {
    show(opts: string | { title: string; body?: string }): boolean;
  };
  secrets: {
    set(service: string, key: string, secret: string): boolean;
    get(service: string, key: string): string | null;
    delete(service: string, key: string): boolean;
  };
  tray: {
    create(opts?: { tooltip?: string; items?: Array<{ id: string; label: string }> }): void;
    setTooltip(tooltip: string): void;
    destroy(): void;
  };
  globalShortcut: {
    register(combo: string, fn: () => void): void;
    unregisterAll(): void;
  };
  db: {
    open(path?: string): PrismDbHandle;
  };
  autostart: {
    enable(name?: string): boolean;
    disable(name?: string): boolean;
    isEnabled(name?: string): boolean;
  };
  deepLink: {
    register(scheme: string): boolean;
    unregister(scheme: string): boolean;
    onOpen(fn: (url: string) => void): void;
  };
  power: {
    preventSleep(prevent?: boolean): boolean;
  };
  env: {
    os(): string;
    get(name: string): string | null;
    args(): string[];
    cwd(): string;
    arch(): string;
    family(): string;
    hostname(): string;
    locale(): string;
    cpus(): number;
  };
  clipboard: {
    readText(): string;
    writeText(text: string): boolean;
    readImage(): string | null;
    writeImage(base64Png: string): boolean;
    clear(): boolean;
  };
  storage: {
    get(key: string): string | null;
    set(key: string, value: string): void;
    remove(key: string): void;
    clear(): void;
    keys(): string[];
  };
  process: {
    run(cmd: string, args?: string[]): { status: number; stdout: string; stderr: string };
    runAsync(cmd: string, args?: string[]): Promise<{ status: number; stdout: string; stderr: string }>;
    spawn(
      cmd: string,
      args?: string[],
      opts?: {
        cwd?: string;
        env?: Record<string, string>;
        onStdout?: (line: string) => void;
        onStderr?: (line: string) => void;
        onExit?: (code: number) => void;
        onError?: (err: Error) => void;
      }
    ): PrismSpawnedProcess;
  };
  openUrl(url: string): boolean;
  shell: {
    openPath(path: string): boolean;
    showInFolder(path: string): boolean;
    trash(path: string): boolean;
  };
  screen: {
    displays(): PrismDisplayInfo[];
    primary(): PrismDisplayInfo | null;
  };
  fonts: {
    load(path: string): boolean;
    families(): string[];
  };
  crypto: {
    sha256(text: string): string;
    sha256Bytes(base64: string): string;
    hmacSha256(key: string, data: string): string;
    randomBytes(length?: number): string;
    uuid(): string;
    verifyEd25519(payload: string, signatureBase64: string, publicKeyBase64: string): boolean;
  };
  network: {
    isOnline(): boolean;
    localIp(): string | null;
    checkPort(host: string, port: number, timeoutMs?: number): boolean;
    onChange(fn: (online: boolean) => void): () => void;
  };
  archive: {
    zip(srcPath: string, destZip: string): boolean;
    unzip(zipPath: string, destDir: string): boolean;
  };
  audio: {
    beep(): boolean;
    play(path: string, opts?: { loop?: boolean }): boolean;
    stop(): boolean;
  };
  permissions: {
    get(): {
      dialog: boolean;
      fs: boolean;
      http: boolean;
      process: boolean;
      shell: boolean;
      clipboard: boolean;
      notifications: boolean;
      env: boolean;
      secrets: boolean;
    };
  };
  events: {
    on<K extends keyof PrismEventMap>(name: K, handler: (payload: PrismEventMap[K]) => void): () => void;
    on(name: string, handler: (payload: any) => void): () => void;
    off<K extends keyof PrismEventMap>(name: K, handler: (payload: PrismEventMap[K]) => void): void;
    off(name: string, handler: (payload: any) => void): void;
    once<K extends keyof PrismEventMap>(name: K, handler: (payload: PrismEventMap[K]) => void): () => void;
    once(name: string, handler: (payload: any) => void): () => void;
    emit(name: string, payload?: any): void;
  };
  window: {
    setTitle(title: string): void;
    minimize(): void;
    maximize(): void;
    unmaximize(): void;
    setFullscreen(on: boolean): void;
    setAlwaysOnTop(on: boolean): void;
    setDecorations(on: boolean): void;
    setResizable(on: boolean): void;
    setSize(width: number, height: number): void;
    setPosition(x: number, y: number): void;
    center(): void;
    show(): void;
    hide(): void;
    focus(): void;
    create(opts: {
      id?: string;
      title?: string;
      width?: number;
      height?: number;
      root?: PrismElement;
    }): { id: string; close(): void };
    close(id: string): void;
    onFileDrop(fn: (path: string) => void): void;
    onResize(fn: (size: { width: number; height: number }) => void): void;
  };
  app: {
    version(): string;
    quit(): void;
    onMenu(fn: (menuId: string) => void): void;
    onShortcut(combo: string, fn: () => void): void;
    onSecondInstance(fn: (args: string[]) => void): () => void;
  };
  updater: {
    check(manifestUrl: string): Promise<PrismUpdateInfo & { sha256: string; signatureVerified: boolean }>;
    stage(url: string, sha256: string): string;
    relaunch(stagedPath: string): boolean;
  };
  plugins: {
    register(name: string, handlers: Record<string, (payload: any) => any>, version?: string): void;
    list(): PrismPluginInfo[];
    invoke<T = any>(pluginName: string, command: string, payload?: any): T;
  };
  test: {
    run(name: string, fn: () => void): void;
    assert(cond: unknown, msg?: string): void;
    assertEqual<T>(actual: T, expected: T, msg?: string): void;
    assertThrows(fn: () => unknown, msg?: string): void;
    wait(ms?: number): Promise<void>;
    layout(width?: number, height?: number): void;
    click(el: PrismElement): void;
    type(el: PrismElement, text: string): string;
    getRect(el: PrismElement): PrismRect | null;
    snapshot(): Array<PrismRect & { id: number; kind: string; text: string | null }>;
    a11yTree(): PrismA11yNode[];
  };
};

