import assert from "node:assert/strict";
import test from "node:test";
import {
  DesktopInputController,
  type DesktopInputSink,
  type DesktopSurfaceRect,
} from "./desktopInputController.ts";

interface RecordedActions {
  moves: Array<[number, number]>;
  buttons: Array<[number, boolean]>;
  scrolls: number[];
  releasedKeys: string[];
  releasedAllCount: number;
}

function createSink(): { sink: DesktopInputSink; log: RecordedActions } {
  const log: RecordedActions = {
    moves: [],
    buttons: [],
    scrolls: [],
    releasedKeys: [],
    releasedAllCount: 0,
  };
  return {
    log,
    sink: {
      moveAbs(normX, normY) {
        log.moves.push([normX, normY]);
      },
      button(buttonIndex, pressed) {
        log.buttons.push([buttonIndex, pressed]);
      },
      scrollNotches(notches) {
        log.scrolls.push(notches);
      },
      releaseKey(code) {
        log.releasedKeys.push(code);
      },
      releaseAllKeys() {
        log.releasedAllCount += 1;
      },
    },
  };
}

const RECT: DesktopSurfaceRect = { left: 0, top: 0, width: 1000, height: 500 };

test("relative trackpad mode steers cursor without holding mouse button 0", () => {
  const { sink, log } = createSink();
  const ctrl = new DesktopInputController(sink, {
    initialMode: "relative_trackpad",
    trackpadSensitivity: 1.0,
    moveSlopPx: 6,
  });

  ctrl.onTouchStart([{ id: 1, clientX: 200, clientY: 100, timestampMs: 100 }], RECT);
  ctrl.onTouchMove([{ id: 1, clientX: 300, clientY: 150, timestampMs: 140 }], RECT);
  ctrl.onTouchEnd([{ id: 1, clientX: 300, clientY: 150, timestampMs: 160 }]);

  assert.equal(log.buttons.length, 0, "dragging in trackpad mode must not hold click");
  assert.ok(log.moves.length >= 1);
  const [nx, ny] = log.moves[log.moves.length - 1];
  assert.ok(Math.abs(nx - 0.6) < 0.001);
  assert.ok(Math.abs(ny - 0.6) < 0.001);
});

test("trackpad tap left-clicks, double-tap-drag holds and releases cleanly", () => {
  const { sink, log } = createSink();
  const ctrl = new DesktopInputController(sink, {
    initialMode: "relative_trackpad",
    moveSlopPx: 8,
    tapTimeoutMs: 250,
  });

  // Short first tap -> left click
  ctrl.onTouchStart([{ id: 1, clientX: 400, clientY: 200, timestampMs: 100 }], RECT);
  ctrl.onTouchEnd([{ id: 1, clientX: 401, clientY: 201, timestampMs: 180 }]);
  assert.deepEqual(log.buttons, [
    [0, true],
    [0, false],
  ]);

  // Second touch within tapTimeout -> intentional drag
  ctrl.onTouchStart([{ id: 2, clientX: 401, clientY: 201, timestampMs: 300 }], RECT);
  assert.equal(ctrl.snapshot().doubleTapDragActive, true);
  assert.deepEqual(ctrl.snapshot().heldButtons, [0]);

  ctrl.onTouchMove([{ id: 2, clientX: 450, clientY: 220, timestampMs: 350 }], RECT);
  ctrl.onTouchEnd([{ id: 2, clientX: 450, clientY: 220, timestampMs: 390 }]);
  assert.deepEqual(ctrl.snapshot().heldButtons, []);
  assert.equal(log.buttons[log.buttons.length - 1][1], false);
});

test("direct touch mode clamps out-of-bounds coordinates and holds drag until lift", () => {
  const { sink, log } = createSink();
  const ctrl = new DesktopInputController(sink, {
    initialMode: "direct_touch",
    moveSlopPx: 6,
  });

  ctrl.onTouchStart([{ id: 1, clientX: 500, clientY: 250, timestampMs: 100 }], RECT);
  ctrl.onTouchMove([{ id: 1, clientX: 1400, clientY: -40, timestampMs: 140 }], RECT);
  assert.deepEqual(ctrl.snapshot().heldButtons, [0]);
  assert.deepEqual(log.moves[log.moves.length - 1], [1, 0]);

  ctrl.onTouchEnd([{ id: 1, clientX: 1400, clientY: -40, timestampMs: 180 }]);
  assert.deepEqual(ctrl.snapshot().heldButtons, []);
});

test("two-finger scroll emits accumulated wheel notches and two-finger tap right-clicks", () => {
  const { sink, log } = createSink();
  const ctrl = new DesktopInputController(sink, {
    initialMode: "relative_trackpad",
    scrollPxPerNotch: 25,
    tapTimeoutMs: 250,
  });

  // Two-finger tap -> button 2 click
  ctrl.onTouchStart(
    [
      { id: 1, clientX: 300, clientY: 200, timestampMs: 100 },
      { id: 2, clientX: 350, clientY: 200, timestampMs: 100 },
    ],
    RECT
  );
  ctrl.onTouchEnd(
    [
      { id: 1, clientX: 300, clientY: 200, timestampMs: 160 },
      { id: 2, clientX: 350, clientY: 200, timestampMs: 160 },
    ]
  );
  assert.deepEqual(log.buttons, [
    [2, true],
    [2, false],
  ]);

  // Two-finger vertical scroll by 60px -> two notches of 25px (with remainder preserved)
  ctrl.onTouchStart(
    [
      { id: 3, clientX: 300, clientY: 200, timestampMs: 300 },
      { id: 4, clientX: 350, clientY: 200, timestampMs: 300 },
    ],
    RECT
  );
  ctrl.onTouchMove(
    [
      { id: 3, clientX: 300, clientY: 260, timestampMs: 340 },
      { id: 4, clientX: 350, clientY: 260, timestampMs: 340 },
    ],
    RECT
  );
  assert.deepEqual(log.scrolls, [2]);
});

test("view-only permission downgrade, fullscreen blur, and disconnect release all stuck buttons and keys", () => {
  const { sink, log } = createSink();
  const ctrl = new DesktopInputController(sink, { initialMode: "direct_touch" });

  assert.equal(ctrl.recordKeyDown("ControlLeft"), true);
  ctrl.onTouchStart([{ id: 1, clientX: 100, clientY: 100, timestampMs: 100 }], RECT);
  ctrl.onTouchMove([{ id: 1, clientX: 250, clientY: 120, timestampMs: 140 }], RECT);
  assert.deepEqual(ctrl.snapshot().heldButtons, [0]);
  assert.deepEqual(ctrl.snapshot().heldKeys, ["ControlLeft"]);

  // Downgrading to view-only clears held mouse + modifier immediately
  ctrl.setInputAllowed(false);
  assert.deepEqual(ctrl.snapshot().heldButtons, []);
  assert.deepEqual(ctrl.snapshot().heldKeys, []);
  assert.equal(ctrl.recordKeyDown("KeyA"), false);
  assert.ok(log.releasedKeys.includes("ControlLeft"));
  assert.equal(log.releasedAllCount, 1);

  // Re-allow input, start another key+drag, then verify fullscreen/disconnect cleanup
  ctrl.setInputAllowed(true);
  assert.equal(ctrl.recordKeyDown("ShiftLeft"), true);
  ctrl.onTouchStart([{ id: 2, clientX: 100, clientY: 100, timestampMs: 300 }], RECT);
  ctrl.onTouchMove([{ id: 2, clientX: 220, clientY: 120, timestampMs: 340 }], RECT);
  ctrl.handlePointerOrFocusInterruption();
  assert.deepEqual(ctrl.snapshot().heldButtons, []);
  assert.deepEqual(ctrl.snapshot().heldKeys, []);

  ctrl.resetOnDisconnect();
  assert.equal(ctrl.snapshot().activeTouches, 0);
  assert.ok(log.releasedAllCount >= 3);
});
