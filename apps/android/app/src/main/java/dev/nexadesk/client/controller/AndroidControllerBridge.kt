package dev.nexadesk.client.controller

import android.content.Context
import android.hardware.input.InputManager
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import kotlin.math.hypot

enum class AndroidControllerTransport {
    USB_OTG,
    BLUETOOTH,
    BUILT_IN,
    UNKNOWN
}

enum class AndroidControllerFamily {
    XBOX_XINPUT,
    PLAYSTATION,
    GENERIC_HID
}

data class AndroidControllerInfo(
    val deviceId: Int = -1,
    val sessionScopedId: String,
    val displayName: String,
    val vendorId: Int,
    val productId: Int,
    val transport: AndroidControllerTransport,
    val family: AndroidControllerFamily = AndroidControllerFamily.GENERIC_HID,
    val hasHardwareRumble: Boolean,
    val hasTriggerRumble: Boolean = false,
    val isDualSenseOrPlayStation: Boolean
)

data class NormalizedPadFrame(
    val lx: Float = 0f,
    val ly: Float = 0f,
    val rx: Float = 0f,
    val ry: Float = 0f,
    val lt: Float = 0f,
    val rt: Float = 0f,
    val pressedKeyCodes: Set<Int> = emptySet()
)

sealed class HapticDispatchResult {
    data class ControllerHardwareRumble(val sessionScopedId: String) : HapticDispatchResult()
    data object PhoneFallbackVibrated : HapticDispatchResult()
    data class Unsupported(val reason: String) : HapticDispatchResult()
}

/**
 * Pure Kotlin controller normalization, device classification, dead-zone calibration,
 * haptic separation, and anti-stuck zero-state tracker (`Phase 5.2`).
 */
object AndroidControllerMath {
    fun classifyFamily(vendorId: Int, displayName: String): AndroidControllerFamily = when {
        vendorId == 0x054c || displayName.contains("DualSense", ignoreCase = true) ||
            displayName.contains("DualShock", ignoreCase = true) ||
            displayName.contains("Wireless Controller", ignoreCase = true) -> AndroidControllerFamily.PLAYSTATION
        vendorId == 0x045e || displayName.contains("Xbox", ignoreCase = true) ||
            displayName.contains("X-Box", ignoreCase = true) -> AndroidControllerFamily.XBOX_XINPUT
        else -> AndroidControllerFamily.GENERIC_HID
    }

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

    fun normalizeTrigger(raw: Float, deadzone: Float = 0.03f): Float {
        val v = raw.takeIf { it.isFinite() }?.coerceIn(0f, 1f) ?: 0f
        if (v <= deadzone) return 0f
        val span = (1f - deadzone).coerceAtLeast(0.05f)
        return ((v - deadzone) / span).coerceIn(0f, 1f)
    }

    fun canUseHardwareRumble(info: AndroidControllerInfo?): Boolean = info?.hasHardwareRumble == true

    /**
     * Separates physical controller actuator routing from phone fallback vibration.
     * Never claims hardware rumble when driving only the phone motor.
     */
    fun planHapticDispatch(
        controller: AndroidControllerInfo?,
        allowPhoneFallback: Boolean,
        hasPhoneVibrator: Boolean
    ): HapticDispatchResult = when {
        controller != null && controller.hasHardwareRumble ->
            HapticDispatchResult.ControllerHardwareRumble(controller.sessionScopedId)
        controller != null && !controller.hasHardwareRumble && allowPhoneFallback && hasPhoneVibrator ->
            HapticDispatchResult.PhoneFallbackVibrated
        controller == null && allowPhoneFallback && hasPhoneVibrator ->
            HapticDispatchResult.PhoneFallbackVibrated
        controller != null ->
            HapticDispatchResult.Unsupported("${controller.displayName} lacks hardware rumble and phone fallback is disabled.")
        else ->
            HapticDispatchResult.Unsupported("No controller hardware rumble or enabled phone vibrator available.")
    }
}

/**
 * Pure Kotlin per-device controller state tracker ensuring disconnect/teardown always emits
 * an all-zero neutral frame with zero stuck buttons/axes.
 */
class ControllerInputStateTracker(
    initialDeadzone: Float = 0.08f
) {
    var deadzone: Float = initialDeadzone.coerceIn(0f, 0.45f)
        private set
    var inputAllowed: Boolean = true
        private set

    private val frames = linkedMapOf<Int, NormalizedPadFrame>()

    fun setDeadzone(fraction: Float) {
        deadzone = fraction.coerceIn(0f, 0.45f)
    }

    fun setInputAllowed(allowed: Boolean): List<Pair<Int, NormalizedPadFrame>> {
        inputAllowed = allowed
        return if (!allowed) resetAllDevices() else emptyList()
    }

    fun updateAxes(
        deviceId: Int,
        rawLx: Float,
        rawLy: Float,
        rawRx: Float,
        rawRy: Float,
        rawLt: Float,
        rawRt: Float
    ): NormalizedPadFrame {
        if (!inputAllowed) {
            val zero = NormalizedPadFrame()
            frames[deviceId] = zero
            return zero
        }
        val (lx, ly) = AndroidControllerMath.applyRadialDeadzone(rawLx, rawLy, deadzone)
        val (rx, ry) = AndroidControllerMath.applyRadialDeadzone(rawRx, rawRy, deadzone)
        val lt = AndroidControllerMath.normalizeTrigger(rawLt)
        val rt = AndroidControllerMath.normalizeTrigger(rawRt)
        val updated = (frames[deviceId] ?: NormalizedPadFrame()).copy(
            lx = lx, ly = ly, rx = rx, ry = ry, lt = lt, rt = rt
        )
        frames[deviceId] = updated
        return updated
    }

    fun updateKey(deviceId: Int, keyCode: Int, pressed: Boolean): NormalizedPadFrame {
        if (!inputAllowed) {
            val zero = NormalizedPadFrame()
            frames[deviceId] = zero
            return zero
        }
        val current = frames[deviceId] ?: NormalizedPadFrame()
        val nextKeys = if (pressed) current.pressedKeyCodes + keyCode else current.pressedKeyCodes - keyCode
        val updated = current.copy(pressedKeyCodes = nextKeys)
        frames[deviceId] = updated
        return updated
    }

    fun onDeviceRemoved(deviceId: Int): NormalizedPadFrame {
        frames.remove(deviceId)
        return NormalizedPadFrame()
    }

    fun resetAllDevices(): List<Pair<Int, NormalizedPadFrame>> {
        val ids = frames.keys.toList()
        frames.clear()
        return ids.map { it to NormalizedPadFrame() }
    }

    fun snapshot(deviceId: Int): NormalizedPadFrame = frames[deviceId] ?: NormalizedPadFrame()
}

class AndroidControllerBridge(
    private val context: Context,
    private val onControllersChanged: (List<AndroidControllerInfo>) -> Unit,
    private val onControllerResetZero: (Int, NormalizedPadFrame) -> Unit,
    private val onPadFrameUpdated: (Int, NormalizedPadFrame) -> Unit = { _, _ -> }
) {
    private val inputManager = context.getSystemService(Context.INPUT_SERVICE) as? InputManager
    private val tracker = ControllerInputStateTracker()
    private var deviceListener: InputManager.InputDeviceListener? = null
    private var knownIds: Set<Int> = emptySet()

    fun setDeadzone(fraction: Float) {
        tracker.setDeadzone(fraction)
    }

    fun setInputAllowed(allowed: Boolean) {
        for ((id, zeroFrame) in tracker.setInputAllowed(allowed)) {
            onControllerResetZero(id, zeroFrame)
        }
    }

    fun scanConnectedControllers(): List<AndroidControllerInfo> {
        val mgr = inputManager ?: return emptyList()
        val found = mutableListOf<AndroidControllerInfo>()
        for (id in mgr.inputDeviceIds) {
            val dev = mgr.getInputDevice(id) ?: continue
            val isGamepad = (dev.sources and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD ||
                (dev.sources and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
            if (!isGamepad || dev.isVirtual) continue

            val family = AndroidControllerMath.classifyFamily(dev.vendorId, dev.name)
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
                    deviceId = id,
                    sessionScopedId = "android-pad-$id",
                    displayName = dev.name,
                    vendorId = dev.vendorId,
                    productId = dev.productId,
                    transport = transport,
                    family = family,
                    hasHardwareRumble = rumbleCap,
                    hasTriggerRumble = false,
                    isDualSenseOrPlayStation = family == AndroidControllerFamily.PLAYSTATION
                )
            )
        }
        knownIds = found.map { it.deviceId }.toSet()
        return found
    }

    fun handleGenericMotionEvent(event: MotionEvent): Boolean {
        val src = event.source
        if ((src and InputDevice.SOURCE_JOYSTICK) != InputDevice.SOURCE_JOYSTICK &&
            (src and InputDevice.SOURCE_GAMEPAD) != InputDevice.SOURCE_GAMEPAD
        ) {
            return false
        }
        val frame = tracker.updateAxes(
            deviceId = event.deviceId,
            rawLx = event.getAxisValue(MotionEvent.AXIS_X),
            rawLy = event.getAxisValue(MotionEvent.AXIS_Y),
            rawRx = event.getAxisValue(MotionEvent.AXIS_Z),
            rawRy = event.getAxisValue(MotionEvent.AXIS_RZ),
            rawLt = event.getAxisValue(MotionEvent.AXIS_LTRIGGER).coerceAtLeast(event.getAxisValue(MotionEvent.AXIS_BRAKE)),
            rawRt = event.getAxisValue(MotionEvent.AXIS_RTRIGGER).coerceAtLeast(event.getAxisValue(MotionEvent.AXIS_GAS))
        )
        onPadFrameUpdated(event.deviceId, frame)
        return true
    }

    fun handleKeyEvent(event: KeyEvent): Boolean {
        val isGamepadKey = KeyEvent.isGamepadButton(event.keyCode) ||
            (event.source and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD
        if (!isGamepadKey) return false
        val pressed = event.action == KeyEvent.ACTION_DOWN
        val frame = tracker.updateKey(event.deviceId, event.keyCode, pressed)
        onPadFrameUpdated(event.deviceId, frame)
        return true
    }

    /**
     * Triggers an honest test pulse respecting separation between controller motors and phone fallback.
     */
    fun triggerTestHaptic(controller: AndroidControllerInfo?, allowPhoneFallback: Boolean): HapticDispatchResult {
        val phoneVibrator = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val vm = context.getSystemService(Context.VIBRATOR_MANAGER_SERVICE) as? VibratorManager
            vm?.defaultVibrator
        } else {
            @Suppress("DEPRECATION")
            context.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator
        }
        val hasPhoneVibrator = phoneVibrator?.hasVibrator() == true
        val plan = AndroidControllerMath.planHapticDispatch(controller, allowPhoneFallback, hasPhoneVibrator)

        when (plan) {
            is HapticDispatchResult.ControllerHardwareRumble -> {
                val dev = inputManager?.getInputDevice(controller!!.deviceId)
                val effect = VibrationEffect.createOneShot(120L, 140)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && dev != null) {
                    dev.vibratorManager.defaultVibrator.vibrate(effect)
                } else {
                    @Suppress("DEPRECATION")
                    dev?.vibrator?.vibrate(effect)
                }
            }
            HapticDispatchResult.PhoneFallbackVibrated -> {
                phoneVibrator?.vibrate(VibrationEffect.createOneShot(80L, 110))
            }
            is HapticDispatchResult.Unsupported -> Unit
        }
        return plan
    }

    fun releaseAllControllersZero() {
        for ((id, zeroFrame) in tracker.resetAllDevices()) {
            onControllerResetZero(id, zeroFrame)
        }
        stopAllRumble()
    }

    fun stopAllRumble() {
        val mgr = inputManager ?: return
        for (id in knownIds) {
            val dev = mgr.getInputDevice(id) ?: continue
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                dev.vibratorManager.cancel()
            } else {
                @Suppress("DEPRECATION")
                dev.vibrator.cancel()
            }
        }
    }

    fun startListening() {
        val mgr = inputManager ?: return
        stopListening()
        val listener = object : InputManager.InputDeviceListener {
            override fun onInputDeviceAdded(deviceId: Int) = onControllersChanged(scanConnectedControllers())
            override fun onInputDeviceChanged(deviceId: Int) = onControllersChanged(scanConnectedControllers())
            override fun onInputDeviceRemoved(deviceId: Int) {
                val zeroFrame = tracker.onDeviceRemoved(deviceId)
                onControllerResetZero(deviceId, zeroFrame)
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
