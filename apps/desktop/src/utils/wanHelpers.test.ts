import test from "node:test";
import assert from "node:assert/strict";
import {
  estimateGbPerHour,
  estimateSessionGb,
  formatWanRouteMessage,
  isValidOverlayEndpoint,
  modeWorksOffline,
  WAN_PROFILES,
} from "./wanHelpers.ts";

test("preserves offline capability for Local USB and Local Wi-Fi independently of WAN", () => {
  assert.equal(modeWorksOffline("usb_wired"), true);
  assert.equal(modeWorksOffline("local_wifi"), true);
  assert.equal(modeWorksOffline("secure_wan"), false);
});

test("computes mobile data estimate using Bitrate_Mbps * 0.45 formula", () => {
  assert.equal(estimateGbPerHour(3), 1.35);
  assert.equal(estimateGbPerHour(5), 2.25);
  assert.equal(estimateGbPerHour(10), 4.5);
  assert.equal(estimateSessionGb(5, 1800), 1.125);
  assert.equal(WAN_PROFILES[1].estimatedGbPerHour, 2.25);
});

test("formats Direct vs Encrypted Relay vs Unreachable messages accurately", () => {
  assert.equal(formatWanRouteMessage("direct_peer_to_peer", true), "Direct connection established.");
  assert.equal(formatWanRouteMessage("encrypted_relay", true), "Relay connection in use.");
  assert.equal(formatWanRouteMessage("unreachable", true), "Encrypted WAN route unreachable.");
  assert.equal(formatWanRouteMessage("direct_peer_to_peer", false), "Host offline or overlay disconnected.");
});

test("validates encrypted IPv4 CGNAT and IPv6 ULA endpoints while blocking public IPs", () => {
  assert.equal(isValidOverlayEndpoint("100.88.10.10").ok, true);
  assert.equal(isValidOverlayEndpoint("fd7a:115c:a1e0::42").ok, true);
  assert.equal(isValidOverlayEndpoint("49.205.12.88").ok, false);
  assert.equal(isValidOverlayEndpoint("2001:4860:4860::8888").ok, false);
  assert.equal(isValidOverlayEndpoint("192.168.1.10").ok, false);
});
