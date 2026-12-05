import test from "node:test";
import assert from "node:assert/strict";
import {
  isValidControlPlaneAddr,
  isValidSha256Pin,
  parsePairingUriPreview,
  sanitizeControlPlaneError,
} from "./controlPlaneHelpers.ts";

test("validates Control Plane addresses and rejects wildcard 0.0.0.0", () => {
  assert.equal(isValidControlPlaneAddr("127.0.0.1:47995"), true);
  assert.equal(isValidControlPlaneAddr("192.168.1.40:8443"), true);
  assert.equal(isValidControlPlaneAddr("0.0.0.0:47995"), false);
  assert.equal(isValidControlPlaneAddr("127.0.0.1"), false);
  assert.equal(isValidControlPlaneAddr("127.0.0.1:99999"), false);
});

test("validates exact 64-char SHA-256 hex certificate pins", () => {
  assert.equal(isValidSha256Pin("a".repeat(64)), true);
  assert.equal(isValidSha256Pin("A".repeat(64)), true);
  assert.equal(isValidSha256Pin("a".repeat(63)), false);
  assert.equal(isValidSha256Pin("z".repeat(64)), false);
});

test("parses non-secret pairing URI preview safely", () => {
  const uri =
    "nexadesk-pair://v1?host_id=win-host-1&host_name=ArunPC&lan_ip=192.168.1.10&fp=" +
    "ab".repeat(32) +
    "&challenge_id=chg-123&nonce=001122&exp=1999999999";
  const parsed = parsePairingUriPreview(uri);
  assert.ok(parsed);
  assert.equal(parsed.hostId, "win-host-1");
  assert.equal(parsed.challengeId, "chg-123");
  assert.equal(parsed.fingerprintPrefix, "abababababab...");
  assert.equal(parsePairingUriPreview("https://example.com"), null);
});

test("redacts bearer tokens and PINs from displayed errors", () => {
  const err = sanitizeControlPlaneError(
    "HTTP 401 Bearer secret-token-99 rejected pin=123456 for supersecret",
    ["supersecret"]
  );
  assert.equal(err.includes("secret-token-99"), false);
  assert.equal(err.includes("123456"), false);
  assert.equal(err.includes("supersecret"), false);
});
