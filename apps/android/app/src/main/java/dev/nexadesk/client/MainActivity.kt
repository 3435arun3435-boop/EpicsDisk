package dev.nexadesk.client

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.nexadesk.client.controller.AndroidControllerBridge
import dev.nexadesk.client.controller.AndroidControllerInfo
import dev.nexadesk.client.desktop.DesktopInputSink
import dev.nexadesk.client.desktop.DesktopTouchController
import dev.nexadesk.client.discovery.AndroidNsdHostBrowser
import dev.nexadesk.client.discovery.DiscoveredHost
import dev.nexadesk.client.discovery.DiscoverySource
import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.model.SessionEvent
import dev.nexadesk.client.model.SessionPermissions
import dev.nexadesk.client.model.SessionStateMachine
import dev.nexadesk.client.security.InMemoryCredentialStorage
import dev.nexadesk.client.security.PairingAuthManager
import dev.nexadesk.client.ui.NexaDeskClientApp
import dev.nexadesk.client.ui.NexaDeskTheme

class MainActivity : ComponentActivity() {
    private val stateMachine = SessionStateMachine()
    private val credentialStore = InMemoryCredentialStorage()
    private val discovered = mutableStateListOf<DiscoveredHost>()
    private var controllers by mutableStateOf<List<AndroidControllerInfo>>(emptyList())
    private var sessionState by mutableStateOf(ClientSessionState.DISCONNECTED)
    private var diagnostic by mutableStateOf("Ready for LAN discovery or manual IP entry.")
    private var permissions by mutableStateOf(SessionPermissions())
    private var darkTheme by mutableStateOf(true)
    private var inputTrace by mutableStateOf("")

    private lateinit var touchController: DesktopTouchController
    private lateinit var controllerBridge: AndroidControllerBridge
    private lateinit var nsdBrowser: AndroidNsdHostBrowser

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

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
            onControllersChanged = { controllers = it },
            onControllerResetZero = { id -> diagnostic = "Controller $id removed; neutral reset emitted." }
        )

        nsdBrowser = AndroidNsdHostBrowser(
            context = this,
            onHostResolved = { host ->
                if (discovered.none { it.ipAddress == host.ipAddress }) {
                    discovered.add(host)
                }
            },
            onDiscoveryDiagnostic = { msg -> diagnostic = msg }
        )

        setContent {
            NexaDeskTheme(darkTheme = darkTheme) {
                NexaDeskClientApp(
                    sessionState = sessionState,
                    discoveredHosts = discovered,
                    discoveryDiagnostic = diagnostic,
                    controllers = controllers,
                    permissions = permissions,
                    darkTheme = darkTheme,
                    onToggleTheme = { darkTheme = it },
                    onStartNsdScan = {
                        stateMachine.apply(SessionEvent.BeginDiscovery)
                        sessionState = stateMachine.state
                        nsdBrowser.startDiscovery()
                    },
                    onAddManualHost = { ip ->
                        if (discovered.none { it.ipAddress == ip }) {
                            discovered.add(
                                DiscoveredHost(
                                    hostId = "manual-$ip",
                                    displayName = "Windows Host ($ip)",
                                    ipAddress = ip,
                                    port = 47989,
                                    source = DiscoverySource.MANUAL_IP,
                                    hostFingerprintSha256 = "pending-tls-pair"
                                )
                            )
                        }
                        diagnostic = "Validated LAN endpoint $ip (pair/connect via live Sunshine or Host Manager)."
                    },
                    onPairHost = { host, pin ->
                        diagnostic = if (pin.length >= 4) {
                            "Pairing request prepared for ${host.ipAddress} (live host handshake occurs over LAN RTSP/IPC)."
                        } else {
                            "Enter the pairing code displayed by your Windows Host."
                        }
                    },
                    onUnpairHost = { hostId ->
                        PairingAuthManager.unpair(hostId, credentialStore)
                        diagnostic = "Revoked local credential for $hostId."
                    },
                    onRequestMode = { mode ->
                        if (mode == EngineMode.DESKTOP) {
                            diagnostic = "Desktop live launch stays conditional pending HDR/audio host readiness."
                        } else {
                            stateMachine.apply(SessionEvent.RequestStartMode(mode))
                            sessionState = stateMachine.state
                        }
                    },
                    onStopMode = {
                        touchController.releaseAllHeldInputs()
                        stateMachine.apply(SessionEvent.RequestStopMode)
                        stateMachine.apply(SessionEvent.ModeStopped)
                        sessionState = stateMachine.state
                    },
                    onToggleViewOnly = { viewOnly ->
                        permissions = permissions.copy(input = !viewOnly)
                        touchController.setInputAllowed(!viewOnly)
                    },
                    onDisconnectHost = {
                        touchController.releaseAllHeldInputs()
                        stateMachine.apply(SessionEvent.Disconnect)
                        sessionState = stateMachine.state
                    },
                    touchController = touchController,
                    lastInputTrace = inputTrace
                )
            }
        }
    }

    override fun onStart() {
        super.onStart()
        controllerBridge.startListening()
    }

    override fun onPause() {
        super.onPause()
        // Prevent held touch drag or keyboard keys staying active when app backgrounds.
        touchController.releaseAllHeldInputs()
    }

    override fun onStop() {
        super.onStop()
        nsdBrowser.stopDiscovery()
        controllerBridge.stopListening()
        touchController.releaseAllHeldInputs()
    }
}
