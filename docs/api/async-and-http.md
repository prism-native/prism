# Async, Fetch & Auto-Updater

Prism drives timers and background HTTP requests without blocking the GPU render thread, using `winit`'s `ControlFlow::WaitUntil` and QuickJS `ctx.drain_jobs()`.

## Timers & Microtasks

```ts
const t = setTimeout(() => console.log("After 500ms"), 500);
clearTimeout(t);

const interval = setInterval(() => console.log("Tick"), 1000);
clearInterval(interval);

queueMicrotask(() => console.log("Microtask"));
```

## Non-Blocking `fetch()`

Requires `permissions.http: true` in `prism.config.json`. If `permissions.httpAllowlist` is non-empty, requests to unlisted hosts are rejected.

```ts
const res = await fetch("https://api.github.com/zen", {
  method: "GET",
  headers: { "User-Agent": "Prism-App/1.0" },
});

if (res.ok) {
  const text = await res.text();
  // or: const data = await res.json();
  console.log(res.status, text);
}
```

Supports `GET`, `POST`, `PUT`, and `DELETE` with HTTPS via `ureq` + `rustls`.

## Real-Time `WebSocket`

Full-duplex background WebSocket client (`ws://` and `wss://`) powered by `tungstenite` + `rustls`. Requires `permissions.http: true`.

```ts
const ws = new WebSocket("wss://echo.websocket.events");
ws.onopen = () => ws.send("Hello from Prism!");
ws.onmessage = (ev) => console.log("Received:", ev.data);
ws.onerror = (ev) => console.error("WS error:", ev.message);
ws.onclose = () => console.log("Closed");
```

## Built-In Auto-Updater (`prism.updater`)

Compares `prism.app.version()` against a signed remote JSON manifest. The manifest contains a
payload, an Ed25519 signature, and the trusted public key:

```json
{
  "version": "1.2.0",
  "payload": "{\"version\":\"1.2.0\",\"artifacts\":[...]}",
  "signature": "base64-ed25519-signature",
  "publicKey": "base64-ed25519-public-key"
}
```

Unsigned or invalid manifests are rejected before an update is reported.

```ts
const update = await prism.updater.check("https://example.com/prism-update.json");

if (update.available) {
  const staged = prism.updater.stage(update.url, update.sha256);
  prism.updater.relaunch(staged);
}
```

`stage()` downloads into Prism's app-owned update directory and promotes the file only
after SHA-256 verification. `relaunch()` schedules a platform helper that backs up the
current executable, replaces it after shutdown, and starts the staged executable.
