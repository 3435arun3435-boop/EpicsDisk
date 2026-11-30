import assert from "node:assert/strict";
import test from "node:test";
import {
  MacFullscreenInputGuard,
  resolveMacDefaultMode,
  validateMacTargetHostIp,
} from "./macClientState.ts";

test("macOS client defaults to Desktop mode unless overridden", () => {
  assert.equal(resolveMacDefaultMode(null, null, false, true), "desktop");
  assert.equal(resolveMacDefaultMode(null, null, true, true), "desktop");
  assert.equal(resolveMacDefaultMode(null, "gaming", false, true), "gaming");
  assert.equal(resolveMacDefaultMode("desktop", "gaming", true, false), "desktop");
});

test("macOS host validator accepts private LAN and Tailscale VPN but rejects wildcard/loopback", () => {
  assert.equal(validateMacTargetHostIp("10.227.248.12").valid, true);
  assert.equal(validateMacTargetHostIp("100.64.0.10").valid, true);
  assert.equal(validateMacTargetHostIp("0.0.0.0").valid, false);
  assert.equal(validateMacTargetHostIp("127.0.0.1").valid, false);
  assert.equal(validateMacTargetHostIp("8.8.4.4").valid, false);
});

test("fullscreen exit and window blur release all held macOS keys and mouse buttons", () => {
  const guard = new MacFullscreenInputGuard();
  guard.pressKey("MetaLeft");
  guard.pressKey("KeyW");
  guard.pressMouse(0);
  assert.equal(guard.activeCount(), 3);

  const released = guard.releaseAllOnBlurOrFullscreenExit();
  assert.deepEqual(released.releasedKeys, ["KeyW", "MetaLeft"]);
  assert.deepEqual(released.releasedButtons, [0]);
  assert.equal(guard.activeCount(), 0);
});
