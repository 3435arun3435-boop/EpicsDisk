package dev.nexadesk.client.desktop

import kotlin.math.hypot
import kotlin.math.truncate

enum class PointerInputMode {
    DIRECT_TOUCH,
    RELATIVE_TRACKPAD
}

interface DesktopInputSink {
    fun moveAbs(normX: Float, normY: Float)
    fun mouseButton(buttonIndex: Int, pressed: Boolean)
    fun scrollNotches(deltaNotches: Int)
    fun releaseAllKeys()
}

data class TouchPointerSample(
    val id: Int,
    val x: Float,
    val y: Float,
    val timestampMs: Long
)

/**
 * Android mirror of `DesktopInputController` (`apps/desktop/src/utils/desktopInputController.ts`),
 * supporting relative trackpad cursor steering, direct touch drag, 2-finger scroll/right-click,
 * View-Only enforcement, and leak-free disconnect/background cleanup.
 */
class DesktopTouchController(
    private val sink: DesktopInputSink,
    initialMode: PointerInputMode = PointerInputMode.RELATIVE_TRACKPAD,
    private val trackpadSensitivity: Float = 1.25f,
    private val moveSlopPx: Float = 10f,
    private val tapTimeoutMs: Long = 260L,
    private val scrollPxPerNotch: Float = 28f
) {
    var mode: PointerInputMode = initialMode
        private set
    var inputAllowed: Boolean = true
        private set
    var cursorNormX: Float = 0.5f
        private set
    var cursorNormY: Float = 0.5f
        private set

    private data class ActivePointer(
        val startX: Float,
        val startY: Float,
        var lastX: Float,
        var lastY: Float
    )

    private val activePointers = linkedMapOf<Int, ActivePointer>()
    private val heldButtons = linkedSetOf<Int>()
    private var singleStartMs = 0L
    private var singleMoved = false
    private var twoFingerStartMs = 0L
    private var twoFingerMoved = false
    private var lastTwoFingerMidY = 0f
    private var scrollRemainderPx = 0f

    fun heldButtonsSnapshot(): Set<Int> = heldButtons.toSet()

    fun setMode(nextMode: PointerInputMode) {
        if (mode == nextMode) return
        releaseAllHeldInputs()
        mode = nextMode
    }

    fun setInputAllowed(allowed: Boolean) {
        if (inputAllowed == allowed) return
        inputAllowed = allowed
        if (!allowed) releaseAllHeldInputs()
    }

    fun onTouchStart(pointers: List<TouchPointerSample>, surfaceWidth: Float, surfaceHeight: Float) {
        if (!inputAllowed || pointers.isEmpty()) return
        for (p in pointers) {
            activePointers[p.id] = ActivePointer(p.x, p.y, p.x, p.y)
        }
        val first = pointers.first()
        if (activePointers.size == 1) {
            singleStartMs = first.timestampMs
            singleMoved = false
            if (mode == PointerInputMode.DIRECT_TOUCH && surfaceWidth > 0f && surfaceHeight > 0f) {
                cursorNormX = (first.x / surfaceWidth).coerceIn(0f, 1f)
                cursorNormY = (first.y / surfaceHeight).coerceIn(0f, 1f)
                sink.moveAbs(cursorNormX, cursorNormY)
            }
        } else if (activePointers.size == 2) {
            releaseAllButtons()
            twoFingerStartMs = first.timestampMs
            twoFingerMoved = false
            lastTwoFingerMidY = activePointers.values.map { it.lastY }.average().toFloat()
            scrollRemainderPx = 0f
        }
    }

    fun onTouchMove(pointers: List<TouchPointerSample>, surfaceWidth: Float, surfaceHeight: Float) {
        if (!inputAllowed || pointers.isEmpty()) return
        if (activePointers.size == 2) {
            for (p in pointers) {
                val entry = activePointers[p.id] ?: continue
                if (hypot(p.x - entry.startX, p.y - entry.startY) > moveSlopPx) {
                    twoFingerMoved = true
                }
                entry.lastX = p.x
                entry.lastY = p.y
            }
            val midY = activePointers.values.map { it.lastY }.average().toFloat()
            scrollRemainderPx += (midY - lastTwoFingerMidY)
            lastTwoFingerMidY = midY
            val whole = truncate(scrollRemainderPx / scrollPxPerNotch).toInt()
            if (whole != 0) {
                scrollRemainderPx -= whole * scrollPxPerNotch
                sink.scrollNotches(whole)
            }
            return
        }

        if (activePointers.size != 1 || surfaceWidth <= 0f || surfaceHeight <= 0f) return
        val sample = pointers.first()
        val entry = activePointers[sample.id] ?: return
        val dist = hypot(sample.x - entry.startX, sample.y - entry.startY)
        if (dist > moveSlopPx) {
            if (!singleMoved && mode == PointerInputMode.DIRECT_TOUCH) {
                pressButton(0)
            }
            singleMoved = true
        }
        if (mode == PointerInputMode.DIRECT_TOUCH) {
            cursorNormX = (sample.x / surfaceWidth).coerceIn(0f, 1f)
            cursorNormY = (sample.y / surfaceHeight).coerceIn(0f, 1f)
        } else {
            val dx = sample.x - entry.lastX
            val dy = sample.y - entry.lastY
            cursorNormX = (cursorNormX + (dx / surfaceWidth) * trackpadSensitivity).coerceIn(0f, 1f)
            cursorNormY = (cursorNormY + (dy / surfaceHeight) * trackpadSensitivity).coerceIn(0f, 1f)
        }
        sink.moveAbs(cursorNormX, cursorNormY)
        entry.lastX = sample.x
        entry.lastY = sample.y
    }

    fun onTouchEnd(endedPointers: List<TouchPointerSample>) {
        if (endedPointers.isEmpty()) return
        val hadTwo = activePointers.size == 2
        val latestTs = endedPointers.maxOf { it.timestampMs }
        for (p in endedPointers) {
            activePointers.remove(p.id)
        }
        if (!inputAllowed) {
            releaseAllHeldInputs()
            return
        }
        if (hadTwo && activePointers.size < 2) {
            if (!twoFingerMoved && latestTs - twoFingerStartMs <= tapTimeoutMs) {
                sink.mouseButton(2, true)
                sink.mouseButton(2, false)
            }
            scrollRemainderPx = 0f
            return
        }
        if (activePointers.isEmpty()) {
            if (heldButtons.contains(0)) {
                releaseButton(0)
            } else if (!singleMoved && latestTs - singleStartMs <= tapTimeoutMs) {
                sink.mouseButton(0, true)
                sink.mouseButton(0, false)
            }
        }
    }

    fun releaseAllHeldInputs() {
        releaseAllButtons()
        sink.releaseAllKeys()
        activePointers.clear()
        singleMoved = false
        twoFingerMoved = false
        scrollRemainderPx = 0f
    }

    private fun pressButton(idx: Int) {
        if (heldButtons.add(idx)) sink.mouseButton(idx, true)
    }

    private fun releaseButton(idx: Int) {
        if (heldButtons.remove(idx)) sink.mouseButton(idx, false)
    }

    private fun releaseAllButtons() {
        for (btn in heldButtons.toList()) {
            heldButtons.remove(btn)
            sink.mouseButton(btn, false)
        }
    }
}
