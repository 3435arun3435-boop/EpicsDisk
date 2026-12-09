export type StreamingTransportMode = "usb_wired" | "local_wifi" | "secure_wan";

export type WanProfilePresetKey =
  | "mobile_saver"
  | "balanced"
  | "high_quality"
  | "custom";

export interface WanProfileSpec {
  key: WanProfilePresetKey;
  label: string;
  resolution: string;
  fps: number;
  bitrateMbps: number;
  estimatedGbPerHour: number;
}

export const WAN_PROFILES: WanProfileSpec[] = [
  {
    key: "mobile_saver",
    label: "Mobile Saver (720p30 @ 3 Mbps)",
    resolution: "1280x720",
    fps: 30,
    bitrateMbps: 3,
    estimatedGbPerHour: 1.35,
  },
  {
    key: "balanced",
    label: "Balanced (720p60 @ 5 Mbps)",
    resolution: "1280x720",
    fps: 60,
    bitrateMbps: 5,
    estimatedGbPerHour: 2.25,
  },
  {
    key: "high_quality",
    label: "High Quality (1080p60 @ 10 Mbps)",
    resolution: "1920x1080",
    fps: 60,
    bitrateMbps: 10,
    estimatedGbPerHour: 4.5,
  },
];

export function estimateGbPerHour(bitrateMbps: number): number {
  if (!Number.isFinite(bitrateMbps) || bitrateMbps <= 0) return 0;
  return Math.round(bitrateMbps * 0.45 * 1000) / 1000;
}

export function estimateSessionGb(bitrateMbps: number, durationSecs: number): number {
  if (!Number.isFinite(durationSecs) || durationSecs <= 0) return 0;
  return Math.round(estimateGbPerHour(bitrateMbps) * (durationSecs / 3600) * 1000) / 1000;
}

export function formatWanRouteMessage(routeType: string, hostOnline: boolean): string {
  if (!hostOnline) return "Host offline or overlay disconnected.";
  switch (routeType) {
    case "direct_peer_to_peer":
      return "Direct connection established.";
    case "peer_relay":
    case "encrypted_relay":
      return "Relay connection in use.";
    default:
      return "Encrypted WAN route unreachable.";
  }
}

export function modeWorksOffline(mode: StreamingTransportMode): boolean {
  return mode === "usb_wired" || mode === "local_wifi";
}

export function isValidOverlayEndpoint(rawIp: string): { ok: boolean; normalized: string; error?: string } {
  const trimmed = rawIp.trim();
  if (!trimmed) {
    return { ok: false, normalized: "", error: "Overlay endpoint cannot be empty." };
  }
  const v4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(trimmed);
  if (v4) {
    const octets = v4.slice(1).map((n) => Number(n));
    if (octets.some((o) => o < 0 || o > 255)) {
      return { ok: false, normalized: trimmed, error: "IPv4 octet out of range." };
    }
    if (octets[0] === 100 && octets[1] >= 64 && octets[1] <= 127) {
      return { ok: true, normalized: trimmed };
    }
    return {
      ok: false,
      normalized: trimmed,
      error: "WAN requires encrypted overlay CGNAT (100.64.0.0/10) or IPv6 ULA (fd00::/8), never public/LAN IPs.",
    };
  }
  const lower = trimmed.toLowerCase();
  if (lower.includes(":") && /^[0-9a-f:]+$/.test(lower)) {
    if (lower.startsWith("fd") && lower !== "::1") {
      return { ok: true, normalized: lower };
    }
    return {
      ok: false,
      normalized: lower,
      error: "Public/link-local IPv6 blocked; use Tailscale/WireGuard IPv6 ULA (fd00::/8).",
    };
  }
  return { ok: false, normalized: trimmed, error: "Invalid overlay IPv4/IPv6 format." };
}
