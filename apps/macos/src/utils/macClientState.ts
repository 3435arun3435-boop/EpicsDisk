export type MacClientSessionState =
  | "DISCONNECTED"
  | "DISCOVERING"
  | "PAIRING"
  | "CONNECTED"
  | "AUTHENTICATING"
  | "READY"
  | "STARTING_DESKTOP"
  | "DESKTOP_ACTIVE"
  | "STARTING_GAMING"
  | "GAMING_ACTIVE"
  | "RECONNECTING"
  | "STOPPING"
  | "ERROR";

export type EngineMode = "desktop" | "gaming";

export interface MacOsPermissionState {
  screenRecordingGranted: boolean;
  accessibilityGranted: boolean;
  bluetoothAllowed: boolean;
  appleHardwareVerified: boolean;
}

export interface MacControllerSummary {
  sessionScopedId: string;
  displayName: string;
  transport: "usb" | "bluetooth";
  dualRumbleSupported: boolean;
  triggerHapticsSupported: boolean;
  batteryPct: number | null;
}

export function resolveMacDefaultMode(
  manualOverride: EngineMode | null,
  savedPreference: EngineMode | null,
  controllerConnected: boolean,
  hasKeyboard: boolean
): EngineMode {
  if (manualOverride) return manualOverride;
  if (savedPreference) return savedPreference;
  if (controllerConnected && !hasKeyboard) return "gaming";
  return "desktop";
}

export function validateMacTargetHostIp(raw: string): { valid: boolean; reason?: string } {
  const trimmed = raw.trim();
  if (!trimmed) return { valid: false, reason: "Host IP required." };
  if (trimmed === "0.0.0.0" || trimmed.startsWith("127.")) {
    return { valid: false, reason: "Wildcard and loopback addresses cannot reach remote Windows Host." };
  }
  const parts = trimmed.split(".");
  if (parts.length !== 4 || parts.some((p) => !/^\d{1,3}$/.test(p) || Number(p) > 255)) {
    return { valid: false, reason: `Invalid IPv4 format: ${trimmed}` };
  }
  const [a, b] = parts.map(Number);
  const isRfc1918 = a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168);
  const isTrustedVpn = a === 100 && b >= 64 && b <= 127;
  if (!isRfc1918 && !isTrustedVpn) {
    return { valid: false, reason: "Non-private IP requires explicit trusted VPN/relay policy." };
  }
  return { valid: true };
}

export class MacFullscreenInputGuard {
  private heldKeys = new Set<string>();
  private heldMouseButtons = new Set<number>();

  public pressKey(code: string): void {
    if (code) this.heldKeys.add(code);
  }

  public releaseKey(code: string): void {
    this.heldKeys.delete(code);
  }

  public pressMouse(button: number): void {
    this.heldMouseButtons.add(button);
  }

  public releaseAllOnBlurOrFullscreenExit(): { releasedKeys: string[]; releasedButtons: number[] } {
    const releasedKeys = [...this.heldKeys].sort();
    const releasedButtons = [...this.heldMouseButtons].sort((a, b) => a - b);
    this.heldKeys.clear();
    this.heldMouseButtons.clear();
    return { releasedKeys, releasedButtons };
  }

  public activeCount(): number {
    return this.heldKeys.size + this.heldMouseButtons.size;
  }
}
