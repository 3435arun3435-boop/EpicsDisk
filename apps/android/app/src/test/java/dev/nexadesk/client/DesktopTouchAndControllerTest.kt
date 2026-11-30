package dev.nexadesk.client

import dev.nexadesk.client.controller.AndroidControllerInfo
import dev.nexadesk.client.controller.AndroidControllerMath
import dev.nexadesk.client.controller.AndroidControllerTransport
import dev.nexadesk.client.desktop.DesktopInputSink
import dev.nexadesk.client.desktop.DesktopTouchController
import dev.nexadesk.client.desktop.PointerInputMode
import dev.nexadesk.client.desktop.TouchPointerSample
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DesktopTouchAndControllerTest {
    @Test
    fun relativeTrackpadAndViewOnlySafetyPreventStuckButtons() {
        val buttons = mutableListOf<Pair<Int, Boolean>>()
        val scrolls = mutableListOf<Int>()
        var releasedAll = 0
        val ctrl = DesktopTouchController(
            sink = object : DesktopInputSink {
                override fun moveAbs(normX: Float, normY: Float) {}
                override fun mouseButton(buttonIndex: Int, pressed: Boolean) {
                    buttons.add(buttonIndex to pressed)
                }

                override fun scrollNotches(deltaNotches: Int) {
                    scrolls.add(deltaNotches)
                }

                override fun releaseAllKeys() {
                    releasedAll += 1
                }
            },
            initialMode = PointerInputMode.RELATIVE_TRACKPAD,
            moveSlopPx = 8f,
            scrollPxPerNotch = 25f
        )

        // Trackpad drag moves without holding left mouse button.
        ctrl.onTouchStart(listOf(TouchPointerSample(1, 200f, 200f, 100L)), 1000f, 500f)
        ctrl.onTouchMove(listOf(TouchPointerSample(1, 320f, 250f, 140L)), 1000f, 500f)
        ctrl.onTouchEnd(listOf(TouchPointerSample(1, 320f, 250f, 180L)))
        assertTrue(buttons.isEmpty())

        // Direct touch drag holds button 0, then View-Only toggle immediately releases it.
        ctrl.setMode(PointerInputMode.DIRECT_TOUCH)
        ctrl.onTouchStart(listOf(TouchPointerSample(2, 100f, 100f, 200L)), 1000f, 500f)
        ctrl.onTouchMove(listOf(TouchPointerSample(2, 240f, 140f, 240L)), 1000f, 500f)
        assertTrue(ctrl.heldButtonsSnapshot().contains(0))

        ctrl.setInputAllowed(false)
        assertTrue(ctrl.heldButtonsSnapshot().isEmpty())
        assertEquals(0 to false, buttons.last())
        assertTrue(releasedAll >= 1)
    }

    @Test
    fun androidControllerDeadzoneAndHardwareRumbleGating() {
        assertEquals(0f to 0f, AndroidControllerMath.applyRadialDeadzone(0.05f, 0.05f, 0.12f))
        val (nx, ny) = AndroidControllerMath.applyRadialDeadzone(1f, 0f, 0.1f)
        assertEquals(1f, nx, 0.01f)
        assertEquals(0f, ny, 0.01f)

        val noRumblePad = AndroidControllerInfo(
            sessionScopedId = "pad-1",
            displayName = "Generic BT",
            vendorId = 1,
            productId = 2,
            transport = AndroidControllerTransport.BLUETOOTH,
            hasHardwareRumble = false,
            isDualSenseOrPlayStation = false
        )
        assertFalse(AndroidControllerMath.canUseHardwareRumble(noRumblePad))
    }
}
