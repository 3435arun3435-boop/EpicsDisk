export function isValidControlPlaneAddr(addr: string): boolean {
  const trimmed = addr.trim();
  const idx = trimmed.lastIndexOf(":");
  if (idx <= 0 || idx === trimmed.length - 1) return false;
  const host = trimmed.slice(0, idx).replace(/^\[|\]$/g, "");
  const portNum = Number(trimmed.slice(idx + 1));
  if (!Number.isInteger(portNum) || portNum < 1 || portNum > 65535) return false;
  if (!host || host === "0.0.0.0" || host === "::") return false;
  return true;
}

export function isValidSha256Pin(pin: string): boolean {
  return /^[0-9a-fA-F]{64}$/.test(pin.trim());
}

export interface PairingUriPreview {
  hostId: string;
  hostName: string;
  lanIp: string;
  challengeId: string;
  fingerprintPrefix: string;
}

export function parsePairingUriPreview(uri: string): PairingUriPreview | null {
  const trimmed = uri.trim();
  if (!trimmed.startsWith("nexadesk-pair://v1?")) return null;
  try {
    const query = trimmed.slice("nexadesk-pair://v1?".length);
    const params = new URLSearchParams(query);
    const hostId = params.get("host_id") ?? "";
    const hostName = params.get("host_name") ?? "";
    const lanIp = params.get("ip") ?? params.get("lan_ip") ?? "";
    const challengeId = params.get("challenge_id") ?? "";
    const fp = params.get("fp") ?? params.get("host_fp") ?? "";
    if (!hostId || !challengeId || !fp) return null;
    return {
      hostId,
      hostName: hostName || hostId,
      lanIp: lanIp || "unknown",
      challengeId,
      fingerprintPrefix: `${fp.slice(0, 12)}...`,
    };
  } catch {
    return null;
  }
}

export function sanitizeControlPlaneError(raw: string, secrets: string[] = []): string {
  let out = raw.replace(/(pin=|PIN=|password=|token=|Bearer\s+)[^\s,;]+/gi, "$1[REDACTED]");
  for (const s of secrets) {
    const t = s.trim();
    if (t.length > 0) {
      out = out.split(t).join("[REDACTED_SECRET]");
    }
  }
  return out;
}
