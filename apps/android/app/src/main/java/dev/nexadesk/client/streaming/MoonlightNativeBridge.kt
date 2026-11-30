package dev.nexadesk.client.streaming

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import dev.nexadesk.client.protocol.SunshineAppEntry
import dev.nexadesk.client.security.TrustedHostRecord

data class MoonlightEngineAvailability(
    val installed: Boolean,
    val packageName: String?,
    val versionName: String?,
    val hasShortcutTrampoline: Boolean
)

sealed class StreamLaunchResult {
    data class HandoffDispatched(val targetPackage: String, val appTitle: String) : StreamLaunchResult()
    data class EngineMissing(val reason: String) : StreamLaunchResult()
    data class LaunchError(val reason: String) : StreamLaunchResult()
}

interface GamingStreamLauncher {
    fun probeEngine(): MoonlightEngineAvailability
    fun launchGameStream(host: TrustedHostRecord, app: SunshineAppEntry): StreamLaunchResult
}

/**
 * Separate-process native Moonlight Android handoff (`ADR-0004`).
 * Invokes `com.limelight` or `com.limelight.debug` via Android OS Intent (`ShortcutTrampoline`),
 * preserving native MediaCodec decoding, AudioTrack 48 kHz audio, USB OTG/BT controllers,
 * VibratorManager rumble, and GPL-3.0 process separation.
 */
class AndroidMoonlightLauncher(
    private val context: Context
) : GamingStreamLauncher {
    override fun probeEngine(): MoonlightEngineAvailability {
        val pm = context.packageManager
        for (pkg in CANDIDATE_PACKAGES) {
            val pkgInfo = runCatching {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                    pm.getPackageInfo(pkg, PackageManager.PackageInfoFlags.of(PackageManager.GET_ACTIVITIES.toLong()))
                } else {
                    @Suppress("DEPRECATION")
                    pm.getPackageInfo(pkg, PackageManager.GET_ACTIVITIES)
                }
            }.getOrNull() ?: continue

            val trampolineIntent = Intent().setComponent(ComponentName(pkg, SHORTCUT_TRAMPOLINE_CLASS))
            val resolvedTrampoline = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                pm.resolveActivity(trampolineIntent, PackageManager.ResolveInfoFlags.of(0)) != null
            } else {
                @Suppress("DEPRECATION")
                pm.resolveActivity(trampolineIntent, 0) != null
            }

            return MoonlightEngineAvailability(
                installed = true,
                packageName = pkg,
                versionName = pkgInfo.versionName,
                hasShortcutTrampoline = resolvedTrampoline
            )
        }
        return MoonlightEngineAvailability(
            installed = false,
            packageName = null,
            versionName = null,
            hasShortcutTrampoline = false
        )
    }

    override fun launchGameStream(host: TrustedHostRecord, app: SunshineAppEntry): StreamLaunchResult {
        val availability = probeEngine()
        val pkg = availability.packageName ?: return StreamLaunchResult.EngineMissing(
            "Native Moonlight Android engine (com.limelight / com.limelight.debug) is not installed on this device. " +
                "Install the GPL-3.0 Moonlight Android APK to preserve native MediaCodec video, audio, and controller streaming."
        )

        val intent = if (availability.hasShortcutTrampoline) {
            Intent().apply {
                component = ComponentName(pkg, SHORTCUT_TRAMPOLINE_CLASS)
                putExtra("UUID", host.uniqueId)
                putExtra("Name", host.displayName)
                putExtra("AppId", app.id)
                putExtra("AppName", app.title)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
        } else {
            context.packageManager.getLaunchIntentForPackage(pkg)?.apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
        } ?: return StreamLaunchResult.LaunchError("Unable to resolve launch Activity in $pkg")

        return runCatching {
            context.startActivity(intent)
            StreamLaunchResult.HandoffDispatched(targetPackage = pkg, appTitle = app.title)
        }.getOrElse { err ->
            StreamLaunchResult.LaunchError("Failed to launch $pkg: ${err.message ?: err.javaClass.simpleName}")
        }
    }

    companion object {
        val CANDIDATE_PACKAGES = listOf("com.limelight", "com.limelight.debug")
        const val SHORTCUT_TRAMPOLINE_CLASS = "com.limelight.ShortcutTrampoline"

        const val UPSTREAM_LICENSES_NOTICE =
            "NexaDesk Gaming Mode communicates with Sunshine (GPL-3.0, SunshineStream/Sunshine) " +
                "over documented GameStream HTTP/HTTPS protocols and launches Moonlight Android " +
                "(GPL-3.0, moonlight-stream/moonlight-android) in a separate OS process for native " +
                "MediaCodec video, Opus audio, and gamepad passthrough. Notice & license requirements preserved per GPL-3.0."
    }
}
