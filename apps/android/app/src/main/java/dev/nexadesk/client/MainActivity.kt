package dev.nexadesk.client

import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.KeyEvent
import android.view.MotionEvent
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.nexadesk.client.controller.AndroidControllerBridge
import dev.nexadesk.client.desktop.DesktopInputSink
import dev.nexadesk.client.desktop.DesktopTouchController
import dev.nexadesk.client.discovery.AndroidNsdHostBrowser
import dev.nexadesk.client.protocol.RealSunshineHttpTransport
import dev.nexadesk.client.security.AndroidKeyStoreAesGcmCipher
import dev.nexadesk.client.security.PersistentKeystoreVault
import dev.nexadesk.client.session.AndroidGamingCoordinator
import dev.nexadesk.client.session.GamingUiSnapshot
import dev.nexadesk.client.streaming.AndroidMoonlightLauncher
import dev.nexadesk.client.ui.NexaDeskClientApp
import dev.nexadesk.client.ui.NexaDeskTheme
import dev.nexadesk.client.wan.WanRemoteManager
import java.io.File
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

class MainActivity : ComponentActivity() {
    private val ioExecutor: ExecutorService = Executors.newFixedThreadPool(3)
    private val mainHandler = Handler(Looper.getMainLooper())

    private lateinit var coordinator: AndroidGamingCoordinator
    private lateinit var touchController: DesktopTouchController
    private lateinit var controllerBridge: AndroidControllerBridge
    private lateinit var nsdBrowser: AndroidNsdHostBrowser

    private var uiSnapshot by mutableStateOf(GamingUiSnapshot())
    private var darkTheme by mutableStateOf(true)
    private var inputTrace by mutableStateOf("")
    private var hapticTrace by mutableStateOf("")

    private fun publishOnMain(next: GamingUiSnapshot) {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            uiSnapshot = next
        } else {
            mainHandler.post { uiSnapshot = next }
        }
    }

    private fun runBackground(work: () -> GamingUiSnapshot) {
        ioExecutor.execute {
            try {
                val next = work()
                publishOnMain(next)
            } catch (e: Exception) {
                publishOnMain(coordinator.publishDiagnostic("Background error: ${e.message ?: e.javaClass.simpleName}"))
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val vaultFile = File(filesDir, "nexadesk_trusted_hosts_v1.vault")
        val vault = PersistentKeystoreVault(vaultFile, AndroidKeyStoreAesGcmCipher())
        coordinator = AndroidGamingCoordinator(
            vault = vault,
            transport = RealSunshineHttpTransport(),
            streamLauncher = AndroidMoonlightLauncher(this)
        )
        uiSnapshot = coordinator.currentSnapshot()

        touchController = DesktopTouchController(
            sink = object : DesktopInputSink {
                override fun moveAbs(normX: Float, normY: Float) {
                    inputTrace = "Move (%.2f, %.2f)".format(normX, normY)
                }

                override fun mouseButton(buttonIndex: Int, pressed: Boolean) {
                    inputTrace = "Button $buttonIndex -> $pressed"
                }

                override fun scrollNotches(deltaNotches: Int) {
                    inputTrace = "Scroll $deltaNotches notches"
                }

                override fun releaseAllKeys() {
                    inputTrace = "All held keys/buttons released safely"
                }
            }
        )

        controllerBridge = AndroidControllerBridge(
            context = this,
            onControllersChanged = { pads ->
                publishOnMain(coordinator.updateControllers(pads))
            },
            onControllerResetZero = { id, _ ->
                inputTrace = "Controller $id removed/reset; neutral all-zero state emitted."
            },
            onPadFrameUpdated = { id, frame ->
                inputTrace = "Pad $id: LX=%.2f LY=%.2f RT=%.2f Keys=%d".format(
                    frame.lx,
                    frame.ly,
                    frame.rt,
                    frame.pressedKeyCodes.size
                )
            }
        )
        controllerBridge.setDeadzone(uiSnapshot.controllerDeadzone)

        nsdBrowser = AndroidNsdHostBrowser(
            context = this,
            onHostResolved = { host ->
                runBackground { coordinator.onNsdHostDiscovered(host) }
            },
            onDiscoveryDiagnostic = { msg ->
                publishOnMain(coordinator.publishDiagnostic(msg))
            },
            onDiscoveryTimeout = {
                publishOnMain(coordinator.markDiscoveryFinished())
            }
        )

        // Probe saved trusted hosts online status cleanly on startup.
        if (uiSnapshot.trustedHosts.isNotEmpty()) {
            val initialIds = uiSnapshot.trustedHosts.map { it.ipAddress to it.httpPort }
            ioExecutor.execute {
                for ((ip, port) in initialIds) {
                    publishOnMain(coordinator.probeAndRefreshHost(ip, port))
                }
            }
        }

        setContent {
            NexaDeskTheme(darkTheme = darkTheme) {
                NexaDeskClientApp(
                    snapshot = uiSnapshot,
                    darkTheme = darkTheme,
                    onToggleTheme = { darkTheme = it },
                    onStartNsdScan = {
                        publishOnMain(coordinator.markDiscoveryStarted())
                        nsdBrowser.startDiscovery()
                    },
                    onAddManualHost = { ip ->
                        runBackground { coordinator.addManualHostAndProbe(ip) }
                    },
                    onSelectHost = { hostId ->
                        publishOnMain(coordinator.selectHost(hostId))
                    },
                    onProbeHost = { host ->
                        runBackground { coordinator.probeAndRefreshHost(host.ipAddress, host.port) }
                    },
                    onPairHost = { host ->
                        runBackground {
                            coordinator.pairHost(host) { progressSnapshot ->
                                publishOnMain(progressSnapshot)
                            }
                        }
                    },
                    onConnectTrustedHost = { hostId ->
                        runBackground { coordinator.connectAndSyncTrustedHost(hostId) }
                    },
                    onUnpairHost = { hostId ->
                        runBackground { coordinator.unpairAndRevoke(hostId) }
                    },
                    onSelectApp = { appId ->
                        publishOnMain(coordinator.selectApp(appId))
                    },
                    onRequestMode = { mode ->
                        runBackground { coordinator.requestMode(mode) }
                    },
                    onPollStreamStatus = { hostId ->
                        runBackground { coordinator.pollHostStreamActivation(hostId) }
                    },
                    onStartNexaDesk = {
                        // Desktop Mode: request DESKTOP engine mode (gate lifted in coordinator when ready)
                        runBackground { coordinator.requestMode(dev.nexadesk.client.model.EngineMode.DESKTOP) }
                    },
                    onStopNexaDesk = {
                        touchController.releaseAllHeldInputs()
                        runBackground { coordinator.stopDesktopMode() }
                    },
                    onStopMode = {
                        touchController.releaseAllHeldInputs()
                        controllerBridge.releaseAllControllersZero()
                        runBackground { coordinator.stopGamingStream() }
                    },
                    onToggleViewOnly = { viewOnly ->
                        touchController.setInputAllowed(!viewOnly)
                        controllerBridge.setInputAllowed(!viewOnly)
                        publishOnMain(coordinator.setViewOnly(viewOnly))
                    },
                    onDisconnectHost = {
                        nsdBrowser.stopDiscovery()
                        touchController.releaseAllHeldInputs()
                        controllerBridge.releaseAllControllersZero()
                        publishOnMain(coordinator.disconnectSession())
                    },
                    onUpdateQuality = { q ->
                        publishOnMain(coordinator.updateQuality(q))
                    },
                    onDeadzoneChanged = { dz ->
                        controllerBridge.setDeadzone(dz)
                        publishOnMain(coordinator.setControllerDeadzone(dz))
                    },
                    onTogglePhoneVibration = { enabled ->
                        publishOnMain(coordinator.setPhoneVibrationFallback(enabled))
                    },
                    onTestControllerHaptic = { pad ->
                        val outcome = controllerBridge.triggerTestHaptic(
                            pad,
                            coordinator.currentSnapshot().allowPhoneVibrationFallback
                        )
                        hapticTrace = "Haptic dispatch result: $outcome"
                    },
                    touchController = touchController,
                    lastInputTrace = inputTrace,
                    lastHapticStatus = hapticTrace,
                    onPairControlPlaneQr = { uri, pin, port ->
                        runBackground { coordinator.pairWithControlPlaneQr(uri, pin, port) }
                    },
                    onVerifyControlPlaneSession = {
                        runBackground { coordinator.refreshControlPlaneSession() }
                    },
                    onDisconnectControlPlaneSession = {
                        runBackground { coordinator.disconnectControlPlaneSession() }
                    },
                    onSelectTransportMode = { mode ->
                        publishOnMain(coordinator.selectTransportMode(mode))
                    },
                    onSelectWanProfile = { preset ->
                        publishOnMain(coordinator.selectWanProfile(preset))
                    },
                    onRefreshWanStatus = {
                        runBackground {
                            coordinator.updateOverlayReadiness(
                                WanRemoteManager.probeAndroidOverlayReadiness(this)
                            )
                            coordinator.refreshWanControlPlaneStatus()
                        }
                    },
                    onAuthorizeWanDesktop = { overlayIp ->
                        runBackground { coordinator.authorizeAndLaunchWanDesktop(overlayIp) }
                    },
                    onAuthorizeWanDesktopWithKey = { overlayIp, peerKey ->
                        runBackground { coordinator.authorizeAndLaunchWanDesktop(overlayIp, peerKey) }
                    },
                    onReconnectWanRemote = {
                        runBackground { coordinator.reconnectWanRemote() }
                    },
                    onUpdateWanLimits = { maxBitrateKbps, capGb ->
                        publishOnMain(coordinator.updateWanDataLimits(maxBitrateKbps, capGb))
                    },
                    onDisconnectWanRemote = {
                        touchController.releaseAllHeldInputs()
                        controllerBridge.releaseAllControllersZero()
                        runBackground { coordinator.disconnectWanRemote() }
                    }
                )
            }
        }
    }

    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if (controllerBridge.handleGenericMotionEvent(event)) return true
        return super.onGenericMotionEvent(event)
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (controllerBridge.handleKeyEvent(event)) return true
        return super.dispatchKeyEvent(event)
    }

    override fun onStart() {
        super.onStart()
        controllerBridge.startListening()
    }

    override fun onResume() {
        super.onResume()
        runBackground {
            coordinator.updateOverlayReadiness(WanRemoteManager.probeAndroidOverlayReadiness(this))
            coordinator.onAppResumed()
        }
    }

    override fun onPause() {
        nsdBrowser.stopDiscovery()
        touchController.releaseAllHeldInputs()
        controllerBridge.releaseAllControllersZero()
        publishOnMain(coordinator.onAppBackgrounded())
        super.onPause()
    }

    override fun onStop() {
        controllerBridge.stopListening()
        controllerBridge.releaseAllControllersZero()
        super.onStop()
    }

    override fun onDestroy() {
        nsdBrowser.stopDiscovery()
        controllerBridge.releaseAllControllersZero()
        ioExecutor.shutdownNow()
        super.onDestroy()
    }
}
