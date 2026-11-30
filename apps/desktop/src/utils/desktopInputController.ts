/**
 * Pure-TypeScript Desktop Mode mobile/browser pointer, touch, scroll, and
 * disconnect safety controller (`Task E` — Phase 3 completion).
 *
 * Addresses verified upstream `touch.js` / `app.js` defects:
 * 1. Upstream `touch.js` forces direct drag to hold Left Click (`button 0`) on
 *    every move, making small phone screens awkward for fine desktop control.
 *    `DesktopInputController` adds `relative_trackpad` mode alongside
 *    `direct_touch`, plus tap-to-click, double-tap-drag, 2-finger right-click,
 *    and smooth notched 2-finger vertical scrolling.
 * 2. Prevents held mouse buttons or keyboard keys from getting stuck across
 *    WebRTC disconnects, WebView fullscreen transitions, pointer-capture loss,
 *    or dynamic View-Only permission downgrades (`setInputAllowed(false)`).
 */

export type PointerInputMode = "direct_touch" | "relative_trackpad";

export interface DesktopSurfaceRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface TouchSample {
  id: number;
  clientX: number;
  clientY: number;
  timestampMs: number;
}

export interface DesktopInputSink {
  moveAbs(normX: number, normY: number): void;
  button(buttonIndex: number, pressed: boolean): void;
  scrollNotches(notches: number): void;
  releaseKey?(code: string): void;
  releaseAllKeys?(): void;
}

export interface DesktopInputControllerOptions {
  initialMode?: PointerInputMode;
  allowInput?: boolean;
  trackpadSensitivity?: number;
  moveSlopPx?: number;
  tapTimeoutMs?: number;
  scrollPxPerNotch?: number;
}

export interface DesktopInputStateSnapshot {
  mode: PointerInputMode;
  inputAllowed: boolean;
  cursorNormX: number;
  cursorNormY: number;
  heldButtons: number[];
  heldKeys: string[];
  activeTouches: number;
  doubleTapDragActive: boolean;
}

interface ActiveTouch {
  startX: number;
  startY: number;
  lastX: number;
  lastY: number;
  lastMoveMs: number;
}

function clamp01(v: number): number {
  if (!Number.isFinite(v)) return 0.5;
  if (v < 0) return 0;
  if (v > 1) return 1;
  return v;
}

/**
 * Coordinates desktop touch/trackpad pointer translation, scroll accumulation,
 * permission enforcement, and leak-free input cleanup.
 */
export class DesktopInputController {
  private readonly sink: DesktopInputSink;
  private mode: PointerInputMode;
  private inputAllowed: boolean;
  private readonly trackpadSensitivity: number;
  private readonly moveSlopPx: number;
  private readonly tapTimeoutMs: number;
  private readonly scrollPxPerNotch: number;

  private cursorNormX = 0.5;
  private cursorNormY = 0.5;
  private readonly heldButtons = new Set<number>();
  private readonly heldKeys = new Set<string>();
  private readonly activeTouches = new Map<number, ActiveTouch>();

  private singleGestureStartMs = 0;
  private singleMoved = false;
  private doubleTapDragActive = false;
  private lastTapUpMs = -10_000;
  private lastTapX = 0;
  private lastTapY = 0;

  private twoFingerStartMs = 0;
  private twoFingerMoved = false;
  private twoFingerLastMidY = 0;
  private scrollRemainderPx = 0;

  constructor(sink: DesktopInputSink, options: DesktopInputControllerOptions = {}) {
    this.sink = sink;
    this.mode = options.initialMode ?? "relative_trackpad";
    this.inputAllowed = options.allowInput ?? true;
    this.trackpadSensitivity = Math.max(0.2, options.trackpadSensitivity ?? 1.25);
    this.moveSlopPx = Math.max(2, options.moveSlopPx ?? 8);
    this.tapTimeoutMs = Math.max(80, options.tapTimeoutMs ?? 280);
    this.scrollPxPerNotch = Math.max(8, options.scrollPxPerNotch ?? 28);
  }

  public snapshot(): DesktopInputStateSnapshot {
    return {
      mode: this.mode,
      inputAllowed: this.inputAllowed,
      cursorNormX: this.cursorNormX,
      cursorNormY: this.cursorNormY,
      heldButtons: [...this.heldButtons].sort((a, b) => a - b),
      heldKeys: [...this.heldKeys].sort(),
      activeTouches: this.activeTouches.size,
      doubleTapDragActive: this.doubleTapDragActive,
    };
  }

  public setMode(nextMode: PointerInputMode): void {
    if (this.mode === nextMode) return;
    this.releaseAllButtons();
    this.resetGestureState();
    this.mode = nextMode;
  }

  public setInputAllowed(allowed: boolean): void {
    if (this.inputAllowed === allowed) return;
    this.inputAllowed = allowed;
    if (!allowed) {
      this.releaseAllActiveInputs();
    }
  }

  public normalizePoint(
    clientX: number,
    clientY: number,
    rect: DesktopSurfaceRect
  ): [number, number] {
    if (rect.width <= 0 || rect.height <= 0) {
      return [this.cursorNormX, this.cursorNormY];
    }
    return [
      clamp01((clientX - rect.left) / rect.width),
      clamp01((clientY - rect.top) / rect.height),
    ];
  }

  public onTouchStart(touches: TouchSample[], rect: DesktopSurfaceRect): void {
    if (!this.inputAllowed || touches.length === 0) return;

    const first = touches[0];
    for (const sample of touches) {
      this.activeTouches.set(sample.id, {
        startX: sample.clientX,
        startY: sample.clientY,
        lastX: sample.clientX,
        lastY: sample.clientY,
        lastMoveMs: sample.timestampMs,
      });
    }

    if (this.activeTouches.size === 1) {
      this.singleGestureStartMs = first.timestampMs;
      this.singleMoved = false;

      if (this.mode === "direct_touch") {
        const [nx, ny] = this.normalizePoint(first.clientX, first.clientY, rect);
        this.cursorNormX = nx;
        this.cursorNormY = ny;
        this.sink.moveAbs(nx, ny);
      } else {
        const nearLastTap =
          first.timestampMs - this.lastTapUpMs <= this.tapTimeoutMs &&
          Math.hypot(first.clientX - this.lastTapX, first.clientY - this.lastTapY) <=
            this.moveSlopPx * 2.5;
        if (nearLastTap) {
          this.doubleTapDragActive = true;
          this.pressButton(0);
        }
      }
      return;
    }

    if (this.activeTouches.size === 2) {
      this.releaseAllButtons();
      this.doubleTapDragActive = false;
      this.twoFingerStartMs = first.timestampMs;
      this.twoFingerMoved = false;
      this.twoFingerLastMidY = this.computeTouchMidY();
    }
  }

  public onTouchMove(touches: TouchSample[], rect: DesktopSurfaceRect): void {
    if (!this.inputAllowed || touches.length === 0) return;

    if (this.activeTouches.size === 2) {
      for (const sample of touches) {
        const entry = this.activeTouches.get(sample.id);
        if (entry) {
          if (
            Math.hypot(sample.clientX - entry.startX, sample.clientY - entry.startY) >
            this.moveSlopPx
          ) {
            this.twoFingerMoved = true;
          }
          entry.lastX = sample.clientX;
          entry.lastY = sample.clientY;
          entry.lastMoveMs = sample.timestampMs;
        }
      }

      const midY = this.computeTouchMidY();
      const deltaY = midY - this.twoFingerLastMidY;
      this.twoFingerLastMidY = midY;
      this.scrollRemainderPx += deltaY;

      const wholeNotches = Math.trunc(this.scrollRemainderPx / this.scrollPxPerNotch);
      if (wholeNotches !== 0) {
        this.scrollRemainderPx -= wholeNotches * this.scrollPxPerNotch;
        // Positive downward drag scrolls up (standard trackpad inertia vs wheel sign).
        this.sink.scrollNotches(wholeNotches);
      }
      return;
    }

    if (this.activeTouches.size !== 1) return;

    const sample = touches[0];
    const entry = this.activeTouches.get(sample.id);
    if (!entry) return;

    const totalDist = Math.hypot(sample.clientX - entry.startX, sample.clientY - entry.startY);
    if (totalDist > this.moveSlopPx) {
      if (!this.singleMoved && this.mode === "direct_touch") {
        this.pressButton(0);
      }
      this.singleMoved = true;
    }

    if (this.mode === "direct_touch") {
      const [nx, ny] = this.normalizePoint(sample.clientX, sample.clientY, rect);
      this.cursorNormX = nx;
      this.cursorNormY = ny;
      this.sink.moveAbs(nx, ny);
    } else if (rect.width > 0 && rect.height > 0) {
      const dx = sample.clientX - entry.lastX;
      const dy = sample.clientY - entry.lastY;
      this.cursorNormX = clamp01(
        this.cursorNormX + (dx / rect.width) * this.trackpadSensitivity
      );
      this.cursorNormY = clamp01(
        this.cursorNormY + (dy / rect.height) * this.trackpadSensitivity
      );
      this.sink.moveAbs(this.cursorNormX, this.cursorNormY);
    }

    entry.lastX = sample.clientX;
    entry.lastY = sample.clientY;
    entry.lastMoveMs = sample.timestampMs;
  }

  public onTouchEnd(endedTouches: TouchSample[]): void {
    if (endedTouches.length === 0) return;

    const hadTwoFingers = this.activeTouches.size === 2;
    const latestTs = Math.max(...endedTouches.map((t) => t.timestampMs));
    const firstEnded = endedTouches[0];

    for (const sample of endedTouches) {
      this.activeTouches.delete(sample.id);
    }

    if (!this.inputAllowed) {
      this.releaseAllActiveInputs();
      return;
    }

    if (hadTwoFingers && this.activeTouches.size < 2) {
      if (!this.twoFingerMoved && latestTs - this.twoFingerStartMs <= this.tapTimeoutMs) {
        this.clickButton(2);
      }
      this.scrollRemainderPx = 0;
      return;
    }

    if (this.activeTouches.size === 0) {
      if (this.doubleTapDragActive) {
        this.releaseButton(0);
        this.doubleTapDragActive = false;
        return;
      }

      if (this.heldButtons.has(0)) {
        this.releaseButton(0);
      } else if (
        !this.singleMoved &&
        latestTs - this.singleGestureStartMs <= this.tapTimeoutMs
      ) {
        this.clickButton(0);
        this.lastTapUpMs = latestTs;
        this.lastTapX = firstEnded.clientX;
        this.lastTapY = firstEnded.clientY;
      }
    }
  }

  public recordKeyDown(code: string): boolean {
    if (!this.inputAllowed || !code) return false;
    this.heldKeys.add(code);
    return true;
  }

  public recordKeyUp(code: string): void {
    if (!code) return;
    this.heldKeys.delete(code);
    this.sink.releaseKey?.(code);
  }

  /** Must be called on pointercancel, pointer capture loss, blur, or fullscreen exit. */
  public handlePointerOrFocusInterruption(): void {
    this.releaseAllActiveInputs();
  }

  /** Must be called on WebRTC/signaling disconnect or user-initiated session end. */
  public resetOnDisconnect(): void {
    this.releaseAllActiveInputs();
    this.lastTapUpMs = -10_000;
  }

  private pressButton(buttonIndex: number): void {
    if (!this.heldButtons.has(buttonIndex)) {
      this.heldButtons.add(buttonIndex);
      this.sink.button(buttonIndex, true);
    }
  }

  private releaseButton(buttonIndex: number): void {
    if (this.heldButtons.delete(buttonIndex)) {
      this.sink.button(buttonIndex, false);
    }
  }

  private clickButton(buttonIndex: number): void {
    this.sink.button(buttonIndex, true);
    this.sink.button(buttonIndex, false);
  }

  private computeTouchMidY(): number {
    let sum = 0;
    let count = 0;
    for (const entry of this.activeTouches.values()) {
      sum += entry.lastY;
      count += 1;
    }
    return count > 0 ? sum / count : 0;
  }

  private releaseAllButtons(): void {
    for (const btn of [...this.heldButtons]) {
      this.heldButtons.delete(btn);
      this.sink.button(btn, false);
    }
  }

  private releaseAllActiveInputs(): void {
    this.releaseAllButtons();
    for (const key of [...this.heldKeys]) {
      this.heldKeys.delete(key);
      this.sink.releaseKey?.(key);
    }
    this.sink.releaseAllKeys?.();
    this.resetGestureState();
  }

  private resetGestureState(): void {
    this.activeTouches.clear();
    this.singleMoved = false;
    this.doubleTapDragActive = false;
    this.twoFingerMoved = false;
    this.scrollRemainderPx = 0;
  }
}
