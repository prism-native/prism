import { actionButton, cardStyle, palette } from "../theme";

export function createToolboxScreen(notify: (msg: string) => void): PrismElement {
  const { box, text, input, slider, divider, badge } = prism.ui;

  const payload = prism.signal("Prism Zero-WebView Native Runtime");
  const secretKey = prism.signal("prism-hmac-secret-2026");
  const sha256Out = prism.computed(() => prism.crypto.sha256(payload()));
  const hmacOut = prism.computed(() => prism.crypto.hmacSha256(secretKey(), payload()));

  const tokenBytes = prism.signal(24);
  const generatedToken = prism.signal(prism.crypto.randomBytes(24));
  const generatedUuid = prism.signal(prism.crypto.uuid());

  const probeHost = prism.signal("127.0.0.1");
  const probePort = prism.signal("80");
  const probeStatus = prism.signal("Idle — click Probe TCP Port to test socket reachability");

  return box({ flexGrow: 1, flexDirection: "column", gap: 14, display: "none" }, [
    // SHA-256 & HMAC-SHA256 Card
    box(cardStyle, [
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
        text("FIPS 180-4 SHA-256 & RFC 2104 HMAC-SHA256", {
          fontSize: 16,
          height: 24,
          color: palette.ink,
        }),
        badge("Native Rust sha2", {
          backgroundColor: "#064e3b",
          color: palette.emerald,
          height: 24,
          paddingX: 10,
        }),
      ]),
      box({ flexDirection: "row", gap: 12 }, [
        box({ flexGrow: 1, flexDirection: "column", gap: 4 }, [
          text("MESSAGE PAYLOAD", { fontSize: 11, height: 16, color: palette.faint }),
          input({
            value: payload,
            placeholder: "Enter text to hash...",
            onChange: (v) => payload.set(v),
          }),
        ]),
        box({ width: 280, flexDirection: "column", gap: 4 }, [
          text("HMAC SECRET KEY", { fontSize: 11, height: 16, color: palette.faint }),
          input({
            value: secretKey,
            placeholder: "Secret key...",
            onChange: (v) => secretKey.set(v),
          }),
        ]),
      ]),
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center", gap: 10 }, [
        text(() => `SHA-256:  ${sha256Out()}`, {
          fontSize: 12,
          height: 20,
          color: palette.cyan,
        }),
        actionButton("Copy SHA-256", () => {
          prism.clipboard.writeText(sha256Out());
          notify("Copied SHA-256 hex digest");
        }),
      ]),
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center", gap: 10 }, [
        text(() => `HMAC-256: ${hmacOut()}`, {
          fontSize: 12,
          height: 20,
          color: palette.emerald,
        }),
        actionButton("Copy HMAC", () => {
          prism.clipboard.writeText(hmacOut());
          notify("Copied HMAC-SHA256 signature");
        }),
      ]),
    ]),

    // CSPRNG Tokens, UUID v4 & TCP Port Probe Row
    box({ flexDirection: "row", gap: 14 }, [
      box(Object.assign({}, cardStyle, { flexGrow: 1, width: "55%" }), [
        text("OS CSPRNG Key Generator & UUID v4", {
          fontSize: 15,
          height: 22,
          color: palette.ink,
        }),
        box({ flexDirection: "row", alignItems: "center", gap: 12 }, [
          text(() => `Entropy: ${Math.round(tokenBytes())} bytes (${Math.round(tokenBytes()) * 8}-bit)`, {
            fontSize: 12,
            height: 18,
            color: palette.muted,
          }),
          slider({
            min: 8,
            max: 32,
            step: 4,
            value: tokenBytes,
            style: { flexGrow: 1 },
            onChange: (v) => {
              tokenBytes.set(v);
              generatedToken.set(prism.crypto.randomBytes(v));
            },
          }),
        ]),
        text(() => `Token: ${generatedToken()}`, {
          fontSize: 12,
          height: 20,
          color: palette.amber,
        }),
        text(() => `UUID:  ${generatedUuid()}`, {
          fontSize: 12,
          height: 20,
          color: palette.indigoHover,
        }),
        box({ flexDirection: "row", gap: 10 }, [
          actionButton(
            "Regenerate Secrets",
            () => {
              generatedToken.set(prism.crypto.randomBytes(tokenBytes()));
              generatedUuid.set(prism.crypto.uuid());
              notify("Generated fresh OS CSPRNG token & UUID v4");
            },
            "primary"
          ),
          actionButton("Copy Token", () => {
            prism.clipboard.writeText(generatedToken());
            notify("Copied CSPRNG token to clipboard");
          }),
          actionButton("Copy UUID", () => {
            prism.clipboard.writeText(generatedUuid());
            notify("Copied UUID v4 to clipboard");
          }),
        ]),
      ]),

      box(Object.assign({}, cardStyle, { flexGrow: 1, width: "45%" }), [
        text("TCP Socket Reachability Probe", {
          fontSize: 15,
          height: 22,
          color: palette.ink,
        }),
        box({ flexDirection: "row", gap: 8 }, [
          input({
            value: probeHost,
            placeholder: "Host (e.g. 127.0.0.1)",
            style: { flexGrow: 1 },
            onChange: (v) => probeHost.set(v),
          }),
          input({
            value: probePort,
            placeholder: "Port",
            style: { width: 90 },
            onChange: (v) => probePort.set(v),
          }),
        ]),
        divider({ backgroundColor: palette.border }),
        text(probeStatus, { fontSize: 12, height: 22, color: palette.cyan }),
        box({ flexDirection: "row", gap: 10 }, [
          actionButton(
            "Probe TCP Port",
            () => {
              const host = probeHost().trim() || "127.0.0.1";
              const port = Number(probePort()) || 80;
              const open = prism.network.checkPort(host, port, 600);
              const msg = open
                ? `OPEN — ${host}:${port} accepted TCP connection`
                : `CLOSED / TIMEOUT — ${host}:${port} unreachable`;
              probeStatus.set(msg);
              notify(msg);
            },
            "primary"
          ),
          actionButton("Audio Beep", () => {
            prism.audio.beep();
            notify("Played native OS alert tone");
          }),
        ]),
      ]),
    ]),
  ]);
}
