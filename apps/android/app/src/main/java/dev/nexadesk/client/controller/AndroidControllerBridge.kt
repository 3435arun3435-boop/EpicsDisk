package dev.nexadesk.client.controller

import android.content.Context
import android.hardware.input.InputManager
import android.os.Build
import android.view.InputDevice
import kotlin.math.hypot

enum class AndroidControllerTransport {
    USB_OTG,
    BLUETOOTH,
    BUILT_IN,
    UNKNOWN
}

data class AndroidControllerInfo(
    val sessionScopedId: String,
    val displayName: String,
    val vendorId: Int,
    val productId: Int,
    val transport: AndroidControllerTransport,
    val hasHardwareRumble: Boolean,
    val isDualSenseOrPlayStation: Boolean
)

data class NormalizedPadFrame(
    val lx: Float = 0f,
    val ly: Float = 0f,
    val rx: Float = 0f,
    val ry: Float = 0f,
    val lt: Float = 0f,
    val rt: Float = 0f
)

/**
 * Android client-side controller discovery & radial dead-zone bridge (`Phase 5.2`).
 * Strictly separates physical client controllers from host USB pads and never fakes rumble.
 */
object AndroidControllerMath {
    fun applyRadialDeadzone(rawX: Float, rawY: Float, deadzone: Float): Pair<Float, Float> {
        val dz = deadzone.coerceIn(0f, 0.45f)
        val x = rawX.takeIf { it.isFinite() }?.coerceIn(-1f, 1f) ?: 0f
        val y = rawY.takeIf { it.isFinite() }?.coerceIn(-1f, 1f) ?: 0f
        val mag = hypot(x, y)
        if (mag <= dz || mag <= 1e-6f) return 0f to 0f
        val span = (1f - dz).coerceAtLeast(0.05f)
        val scaled = ((mag - dz) / span).coerceIn(0f, 1f)
        val ratio = scaled / mag
        return (x * ratio).coerceIn(-1f, 1f) to (y * ratio).coerceIn(-1f, 1f)
    }

    fun canUseHardwareRumble(info: AndroidControllerInfo?): Boolean = info?.hasHardwareRumble == true
}

class AndroidControllerBridge(
    context: Context,
    private val onControllersChanged: (List<AndroidControllerInfo>) -> Unit,
    private val onControllerResetZero: (Int) -> Unit
) {
    private val inputManager = context.getSystemService(Context.INPUT_SERVICE) as? InputManager
    private var deviceListener: InputManager.InputDeviceListener? = null

    fun scanConnectedControllers(): List<AndroidControllerInfo> {
        val mgr = inputManager ?: return emptyList()
        val found = mutableListOf<AndroidControllerInfo>()
        for (id in mgr.inputDeviceIds) {
            val dev = mgr.getInputDevice(id) ?: continue
            val isGamepad = (dev.sources and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD ||
                (dev.sources and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
            if (!isGamepad || dev.isVirtual) continue
            val isPs = dev.vendorId == 0x054c
            val rumbleCap = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                dev.vibratorManager.vibratorIds.isNotEmpty()
            } else {
                @Suppress("DEPRECATION")
                dev.vibrator.hasVibrator()
            }
            val transport = when {
                dev.name.contains("Bluetooth", ignoreCase = true) -> AndroidControllerTransport.BLUETOOTH
                !dev.isExternal -> AndroidControllerTransport.BUILT_IN
                else -> AndroidControllerTransport.USB_OTG
            }
            found.add(
                AndroidControllerInfo(
                    sessionScopedId = "android-pad-$id",
                    displayName = dev.name,
                    vendorId = dev.vendorId,
                    productId = dev.productId,
                    transport = transport,
                    hasHardwareRumble = rumbleCap,
                    isDualSenseOrPlayStation = isPs
                )
            )
        }
        return found
    }

    fun startListening() {
        val mgr = inputManager ?: return
        stopListening()
        val listener = object : InputManager.InputDeviceListener {
            override fun onInputDeviceAdded(deviceId: Int) = onControllersChanged(scanConnectedControllers())
            override fun onInputDeviceChanged(deviceId: Int) = onControllersChanged(scanConnectedControllers())
            override fun onInputDeviceRemoved(deviceId: Int) {
                onControllerResetZero(deviceId)
                onControllersChanged(scanConnectedControllers())
            }
        }
        deviceListener = listener
        mgr.registerInputDeviceListener(listener, null)
        onControllersChanged(scanConnectedControllers())
    }

    fun stopListening() {
        val active = deviceListener ?: return
        deviceListener = null
        inputManager?.unregisterInputDeviceListener(active)
    }
}
