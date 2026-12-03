import assert from "node:assert/strict";
import test from "node:test";
import type { BridgeError, HostStatusSnapshot } from "../types/host.ts";
import {
  deriveGamingStatus,
  deriveHostManagerStatus,
  extractBridgeError,
  formatOwnershipLabel,
  normalizeQualityPreset,
  redactDisplayText,
  validateIncidentNote,
} from "./statusHelpers.ts";

function makeSnapshot(overrides: Partial<HostStatusSnapshot> = {}): HostStatusSnapshot {
  return {
    protocol_version: "1.0",
    runtime_state: "READY",
    host_state: "stopped",
    active_mode: null,
    gaming_health: "not_running",
    gaming_pid: null,
    gaming_managed_by_nexadesk: false,
    gaming_ownership: null,
    gaming_details: {
      executable_path: null,
      config_path: null,
      version: "2026.914.233613",
      binding_mode: null,
      tcp_ports: [],
      udp_ports: [],
      ownership: null,
    },
    desktop_health: "not_running",
    desktop_pid: null,
    desktop_managed_by_nexadesk: false,
    desktop_live_launch_supported: false,
    local_lan_ip: "10.227.248.12",
    network_profile: "Private",
    connection_status: "CONNECTION_READY",
    visible_session_indicator: false,
    gaming_baseline: {
      resolution: "1920x1080",
      fps: 60,
      bitrate_kbps: 10000,
      frame_pacing: "balanced",
      audio_fx_on: true,
      hdr_enabled: false,
    },
    warnings: [],
    ...overrides,
  };
}

test("deriveHostManagerStatus distinguishes NOT_RUNNING, RUNNING, and FAILED", () => {
  const notRunningErr: BridgeError = {
    code: "timeout",
    message: "NOT_RUNNING",
    manager_not_running: true,
  };
  assert.equal(deriveHostManagerStatus(null, notRunningErr, false, false), "NOT_RUNNING");
  assert.equal(
    deriveHostManagerStatus(makeSnapshot(), null, false, false),
    "RUNNING"
  );
  assert.equal(
    deriveHostManagerStatus(
      null,
      { code: "io_error", message: "pipe broken", manager_not_running: false },
      false,
      false
    ),
    "FAILED"
  );
  assert.equal(deriveHostManagerStatus(null, null, true, false), "STARTING");
});

test("deriveGamingStatus surfaces HEALTHY, RUNNING, CONNECTION_NEEDS_ATTENTION, and STOPPED", () => {
  assert.equal(
    deriveGamingStatus(makeSnapshot(), false, null),
    "STOPPED"
  );
  assert.equal(
    deriveGamingStatus(
      makeSnapshot({ gaming_pid: 15180, gaming_health: "healthy" }),
      false,
      null
    ),
    "HEALTHY"
  );
  assert.equal(
    deriveGamingStatus(
      makeSnapshot({ gaming_pid: 15180, gaming_health: "unhealthy" }),
      false,
      null
    ),
    "RUNNING"
  );
  assert.equal(
    deriveGamingStatus(
      makeSnapshot({
        gaming_pid: 15180,
        gaming_health: "healthy",
        network_profile: "Public",
        connection_status: "CONNECTION_NEEDS_ATTENTION",
      }),
      false,
      null
    ),
    "CONNECTION_NEEDS_ATTENTION"
  );
});

test("formatOwnershipLabel protects EXTERNAL_UNMANAGED processes", () => {
  const ext = makeSnapshot({
    gaming_pid: 952,
    gaming_ownership: "EXTERNAL_UNMANAGED",
  });
  assert.match(formatOwnershipLabel(ext), /EXTERNAL_UNMANAGED/);
});

test("redactDisplayText strips pin= and token= values", () => {
  assert.equal(redactDisplayText("pair pin=4829 token=secret"), "pair pin=<REDACTED> token=<REDACTED>");
  const extracted = extractBridgeError(new Error("password=hunter2 failed"));
  assert.equal(extracted.message, "password=<REDACTED> failed");
});

test("validateIncidentNote and normalizeQualityPreset enforce clean IPC bounds", () => {
  assert.equal(validateIncidentNote("  stutter in cut-scene  ").ok, true);
  assert.equal(validateIncidentNote("  stutter  ").sanitized, "stutter");
  assert.equal(validateIncidentNote("x".repeat(281)).ok, false);
  assert.equal(normalizeQualityPreset("smooth_gameplay"), "smooth_gameplay");
  assert.equal(normalizeQualityPreset("UNKNOWN"), null);
});
