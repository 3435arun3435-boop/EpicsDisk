package dev.nexadesk.client.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.nexadesk.client.controller.AndroidControllerInfo
import dev.nexadesk.client.desktop.DesktopTouchController
import dev.nexadesk.client.desktop.PointerInputMode
import dev.nexadesk.client.discovery.DiscoveredHost
import dev.nexadesk.client.discovery.HostAddressValidation
import dev.nexadesk.client.discovery.HostAddressValidator
import dev.nexadesk.client.discovery.HostOnlineState
import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.model.StreamQualityConfig
import dev.nexadesk.client.session.GamingUiSnapshot
import dev.nexadesk.client.streaming.AndroidMoonlightLauncher

enum class ClientTab(val label: String) {
    HOSTS("Hosts"),
    DASHBOARD("Dashboard"),
    DESKTOP("Desktop"),
    GAMING("Gaming"),
    CONTROLLERS("Gamepad")
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun NexaDeskClientApp(
    snapshot: GamingUiSnapshot,
    darkTheme: Boolean,
    onToggleTheme: (Boolean) -> Unit,
    onStartNsdScan: () -> Unit,
    onAddManualHost: (String) -> Unit,
    onSelectHost: (String) -> Unit,
    onProbeHost: (DiscoveredHost) -> Unit,
    onPairHost: (DiscoveredHost) -> Unit,
    onConnectTrustedHost: (String) -> Unit,
    onUnpairHost: (String) -> Unit,
    onSelectApp: (String) -> Unit,
    onRequestMode: (EngineMode) -> Unit,
    onPollStreamStatus: (String) -> Unit,
    onStartNexaDesk: () -> Unit,
    onStopNexaDesk: () -> Unit,
    onStopMode: () -> Unit,
    onToggleViewOnly: (Boolean) -> Unit,
    onDisconnectHost: () -> Unit,
    onUpdateQuality: (StreamQualityConfig) -> Unit,
    onDeadzoneChanged: (Float) -> Unit,
    onTogglePhoneVibration: (Boolean) -> Unit,
    onTestControllerHaptic: (AndroidControllerInfo?) -> Unit,
    touchController: DesktopTouchController,
    lastInputTrace: String,
    lastHapticStatus: String
) {
    var selectedTab by remember { mutableIntStateOf(0) }
    var manualIp by remember { mutableStateOf("") }
    var manualError by remember { mutableStateOf<String?>(null) }
    var pointerMode by remember { mutableStateOf(touchController.mode) }
    var deadzone by remember { mutableFloatStateOf(0.08f) }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text("NexaDesk Client", fontWeight = FontWeight.SemiBold)
                        Text(
                            "State: ${snapshot.sessionState.name}" +
                                (snapshot.lastMeasuredRttMs?.let { " | ${it} ms" } ?: ""),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.primary
                        )
                    }
                },
                actions = {
                    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(end = 12.dp)) {
                        Text("Dark", style = MaterialTheme.typography.labelSmall)
                        Switch(checked = darkTheme, onCheckedChange = onToggleTheme)
                    }
                }
            )
        },
        bottomBar = {
            NavigationBar {
                ClientTab.entries.forEachIndexed { index, tab ->
                    NavigationBarItem(
                        selected = selectedTab == index,
                        onClick = { selectedTab = index },
                        icon = {},
                        label = { Text(tab.label) }
                    )
                }
            }
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(16.dp)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            snapshot.activePinChallenge?.let { activePin ->
                Card(
                    modifier = Modifier.fillMaxWidth(),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer)
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("Sunshine Host Pairing PIN: $activePin", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                        Text(
                            "Enter this 4-digit PIN inside Sunshine Web UI (https://localhost:47990/pin) on your Windows host to approve pairing.",
                            style = MaterialTheme.typography.bodySmall
                        )
                    }
                }
            }

            when (ClientTab.entries[selectedTab]) {
                ClientTab.HOSTS -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("LAN & Trusted VPN Host Discovery", style = MaterialTheme.typography.titleMedium)
                            Text(
                                "Client ID: ${snapshot.clientUniqueIdHex} | Storage: AndroidKeyStore AES-GCM",
                                style = MaterialTheme.typography.labelSmall
                            )
                            Button(
                                enabled = !snapshot.scanningLan,
                                onClick = onStartNsdScan,
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Text(if (snapshot.scanningLan) "Scanning LAN (_nvstream._tcp)..." else "Scan LAN Hosts (_nvstream._tcp)")
                            }
                            Text(snapshot.diagnostic, style = MaterialTheme.typography.bodySmall)
                        }
                    }

                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Manual Host Address", style = MaterialTheme.typography.titleSmall)
                            OutlinedTextField(
                                value = manualIp,
                                onValueChange = {
                                    manualIp = it
                                    manualError = null
                                },
                                label = { Text("Private LAN / Tailscale IP (e.g. 10.227.248.12)") },
                                singleLine = true,
                                modifier = Modifier.fillMaxWidth()
                            )
                            manualError?.let {
                                Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                            }
                            OutlinedButton(
                                onClick = {
                                    when (val v = HostAddressValidator.validate(manualIp)) {
                                        is HostAddressValidation.Valid -> onAddManualHost(v.normalizedIp)
                                        is HostAddressValidation.Invalid -> manualError = v.reason
                                    }
                                },
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Text("Validate & Probe /serverinfo")
                            }
                        }
                    }

                    if (snapshot.hosts.isEmpty()) {
                        Text(
                            "No hosts discovered or saved yet. Scan LAN or enter your Windows Host IP above.",
                            style = MaterialTheme.typography.bodySmall
                        )
                    } else {
                        snapshot.hosts.forEach { host ->
                            val isSelected = host.hostId == snapshot.selectedHostId
                            Card(modifier = Modifier.fillMaxWidth()) {
                                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Text(
                                        "${host.displayName} (${host.ipAddress}:${host.port})" + if (isSelected) " [Selected]" else "",
                                        fontWeight = FontWeight.Medium
                                    )
                                    Text(
                                        "Status: ${host.onlineState.name}" +
                                            (host.lastLatencyMs?.let { " ($it ms)" } ?: "") +
                                            " | Paired: ${host.isPaired}",
                                        style = MaterialTheme.typography.bodySmall
                                    )
                                    Text("TLS SHA-256: ${host.hostFingerprintSha256}", style = MaterialTheme.typography.labelSmall)
                                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        OutlinedButton(onClick = { onSelectHost(host.hostId); onProbeHost(host) }) {
                                            Text("Probe")
                                        }
                                        if (host.isPaired) {
                                            Button(onClick = { onSelectHost(host.hostId); onConnectTrustedHost(host.hostId) }) {
                                                Text("Connect")
                                            }
                                            OutlinedButton(onClick = { onUnpairHost(host.hostId) }) {
                                                Text("Revoke")
                                            }
                                        } else {
                                            Button(
                                                enabled = !snapshot.pairingInProgress && host.onlineState != HostOnlineState.OFFLINE,
                                                onClick = { onSelectHost(host.hostId); onPairHost(host) }
                                            ) {
                                                Text("Generate PIN & Pair")
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                ClientTab.DASHBOARD -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Session & Host Dashboard", style = MaterialTheme.typography.titleMedium)
                            Text("Session State: ${snapshot.sessionState.name}")
                            Text("Host State: ${snapshot.liveHostState.ifBlank { "Unknown (connect to sync)" }} | Current App ID: ${snapshot.liveCurrentGameId}")
                            Text(
                                "Native Moonlight Engine: " + if (snapshot.moonlightEngine.installed) {
                                    "${snapshot.moonlightEngine.packageName} (${snapshot.moonlightEngine.versionName ?: "installed"})"
                                } else {
                                    "NOT INSTALLED (install GPL-3.0 Moonlight Android APK for native stream playback)"
                                },
                                style = MaterialTheme.typography.bodySmall
                            )
                            Text("Permissions: view=${snapshot.permissions.view}, input=${snapshot.permissions.input}, audio=${snapshot.permissions.audio}")
                            Text(snapshot.diagnostic, style = MaterialTheme.typography.bodySmall)

                            if (snapshot.apps.isNotEmpty()) {
                                Text("Host Sunshine Apps (/applist):", style = MaterialTheme.typography.titleSmall)
                                snapshot.apps.forEach { app ->
                                    FilterChip(
                                        selected = snapshot.selectedAppId == app.id,
                                        onClick = { onSelectApp(app.id) },
                                        label = { Text("${app.title} (#${app.id})") }
                                    )
                                }
                            }

                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    enabled = snapshot.sessionState == ClientSessionState.READY,
                                    onClick = { onRequestMode(EngineMode.GAMING) }
                                ) { Text("Start Gaming") }
                                OutlinedButton(
                                    enabled = false,
                                    onClick = { onRequestMode(EngineMode.DESKTOP) }
                                ) { Text("Desktop (Gated)") }
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                if (snapshot.selectedHostId != null &&
                                    (snapshot.sessionState == ClientSessionState.STARTING_GAMING || snapshot.sessionState == ClientSessionState.RECONNECTING)
                                ) {
                                    OutlinedButton(onClick = { onPollStreamStatus(snapshot.selectedHostId) }) {
                                        Text("Sync Host Status")
                                    }
                                }
                                OutlinedButton(
                                    enabled = snapshot.sessionState == ClientSessionState.GAMING_ACTIVE ||
                                        snapshot.sessionState == ClientSessionState.STARTING_GAMING,
                                    onClick = onStopMode
                                ) { Text("Stop Stream") }
                                OutlinedButton(onClick = onDisconnectHost) {
                                    Text("Disconnect & Clear")
                                }
                            }
                        }
                    }
                }

                ClientTab.DESKTOP -> {
                    // ── NexaDesk Start / Stop control ──────────────────────────────────
                    val isDesktopRunning = snapshot.sessionState == ClientSessionState.DESKTOP_ACTIVE
                    val isDesktopStarting = snapshot.sessionState == ClientSessionState.STARTING_DESKTOP
                    val canStart = snapshot.sessionState == ClientSessionState.READY
                    val canStop  = isDesktopRunning || isDesktopStarting

                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(
                            containerColor = when {
                                isDesktopRunning  -> MaterialTheme.colorScheme.primaryContainer
                                isDesktopStarting -> MaterialTheme.colorScheme.secondaryContainer
                                else              -> MaterialTheme.colorScheme.surface
                            }
                        )
                    ) {
                        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Text(
                                "NexaDesk Desktop Session",
                                style = MaterialTheme.typography.titleLarge,
                                fontWeight = FontWeight.Bold
                            )
                            Text(
                                when {
                                    isDesktopRunning  -> "● NexaDesk is RUNNING — Desktop session active."
                                    isDesktopStarting -> "◎ NexaDesk is STARTING — waiting for host confirmation..."
                                    canStart          -> "NexaDesk is ready to start. Tap the button below."
                                    else              -> "Connect and pair a host first (Hosts tab), then start NexaDesk."
                                },
                                style = MaterialTheme.typography.bodyMedium
                            )
                            Row(
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Button(
                                    enabled = canStart,
                                    onClick = onStartNexaDesk,
                                    modifier = Modifier.weight(1f)
                                ) {
                                    Text("▶  Start NexaDesk", fontWeight = FontWeight.SemiBold)
                                }
                                OutlinedButton(
                                    enabled = canStop,
                                    onClick = onStopNexaDesk,
                                    modifier = Modifier.weight(1f)
                                ) {
                                    Text("■  Stop NexaDesk", fontWeight = FontWeight.SemiBold)
                                }
                            }
                            if (!snapshot.diagnostic.isBlank()) {
                                Text(
                                    snapshot.diagnostic,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                    // ── Desktop touchpad controls ──────────────────────────────────────
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Touch & Trackpad Controls", style = MaterialTheme.typography.titleMedium)
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                FilterChip(
                                    selected = pointerMode == PointerInputMode.RELATIVE_TRACKPAD,
                                    onClick = {
                                        pointerMode = PointerInputMode.RELATIVE_TRACKPAD
                                        touchController.setMode(PointerInputMode.RELATIVE_TRACKPAD)
                                    },
                                    label = { Text("Relative Trackpad") }
                                )
                                FilterChip(
                                    selected = pointerMode == PointerInputMode.DIRECT_TOUCH,
                                    onClick = {
                                        pointerMode = PointerInputMode.DIRECT_TOUCH
                                        touchController.setMode(PointerInputMode.DIRECT_TOUCH)
                                    },
                                    label = { Text("Direct Touch") }
                                )
                            }
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text("View-Only Lockdown", modifier = Modifier.weight(1f))
                                Switch(checked = !snapshot.permissions.input, onCheckedChange = onToggleViewOnly)
                            }
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(180.dp)
                                    .background(MaterialTheme.colorScheme.surface, RoundedCornerShape(10.dp))
                                    .pointerInput(pointerMode, snapshot.permissions.input) {
                                        detectTapGestures(onTap = {
                                            touchController.onTouchStart(
                                                listOf(dev.nexadesk.client.desktop.TouchPointerSample(1, it.x, it.y, 100L)),
                                                size.width.toFloat(),
                                                size.height.toFloat()
                                            )
                                            touchController.onTouchEnd(
                                                listOf(dev.nexadesk.client.desktop.TouchPointerSample(1, it.x, it.y, 140L))
                                            )
                                        })
                                    }
                                    .pointerInput(pointerMode, snapshot.permissions.input) {
                                        detectDragGestures(
                                            onDragStart = { start ->
                                                touchController.onTouchStart(
                                                    listOf(dev.nexadesk.client.desktop.TouchPointerSample(1, start.x, start.y, 100L)),
                                                    size.width.toFloat(),
                                                    size.height.toFloat()
                                                )
                                            },
                                            onDrag = { change, _ ->
                                                touchController.onTouchMove(
                                                    listOf(dev.nexadesk.client.desktop.TouchPointerSample(1, change.position.x, change.position.y, 140L)),
                                                    size.width.toFloat(),
                                                    size.height.toFloat()
                                                )
                                            },
                                            onDragEnd = {
                                                touchController.onTouchEnd(
                                                    listOf(dev.nexadesk.client.desktop.TouchPointerSample(1, 0f, 0f, 180L))
                                                )
                                            }
                                        )
                                    },
                                contentAlignment = Alignment.Center
                            ) {
                                Text(lastInputTrace.ifBlank { "Trackpad Surface (Tap = Left Click, Drag = Steer)" }, style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    }
                }

                ClientTab.GAMING -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Gaming Mode Profile (${snapshot.quality.resolution} @ ${snapshot.quality.fps}fps)", style = MaterialTheme.typography.titleMedium)
                            Text("Bitrate Cap: ${snapshot.quality.bitrateKbps / 1000} Mbps | Codec: ${snapshot.quality.codec} | Audio FX: ${snapshot.quality.audioFxOn}")
                            Text(
                                "Measured Probe RTT: ${snapshot.lastMeasuredRttMs?.let { "$it ms" } ?: "Not measured yet"} | " +
                                    "Controllers Connected: ${snapshot.controllers.size}",
                                style = MaterialTheme.typography.bodySmall
                            )
                            Text(
                                "Recommended for 2.4 GHz Wi-Fi & GTX 1650: 6-8 Mbps HEVC, single client only, Audio FX ON.",
                                style = MaterialTheme.typography.bodySmall
                            )
                            Slider(
                                value = snapshot.quality.bitrateKbps.toFloat(),
                                onValueChange = { onUpdateQuality(snapshot.quality.copy(bitrateKbps = it.toInt())) },
                                valueRange = 4000f..20000f
                            )
                            Text("Open-Source Notices:", style = MaterialTheme.typography.titleSmall)
                            Text(AndroidMoonlightLauncher.UPSTREAM_LICENSES_NOTICE, style = MaterialTheme.typography.labelSmall)
                        }
                    }
                }

                ClientTab.CONTROLLERS -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Android Controllers & Dead-Zone Calibration", style = MaterialTheme.typography.titleMedium)
                            Text("Radial Stick Dead-Zone: ${(deadzone * 100).toInt()}%")
                            Slider(
                                value = deadzone,
                                onValueChange = {
                                    deadzone = it
                                    onDeadzoneChanged(it)
                                },
                                valueRange = 0f..0.35f
                            )
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text("Opt-In Phone Vibration Fallback (Separate from Controller Rumble)", modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                                Switch(checked = snapshot.allowPhoneVibrationFallback, onCheckedChange = onTogglePhoneVibration)
                            }
                            if (lastHapticStatus.isNotBlank()) {
                                Text(lastHapticStatus, style = MaterialTheme.typography.labelSmall)
                            }
                            if (snapshot.controllers.isEmpty()) {
                                Text("No external USB OTG or Bluetooth gamepad detected on Android InputManager.", style = MaterialTheme.typography.bodySmall)
                                OutlinedButton(onClick = { onTestControllerHaptic(null) }) {
                                    Text("Test Phone Fallback Haptic Honesty")
                                }
                            } else {
                                snapshot.controllers.forEach { pad ->
                                    Card(modifier = Modifier.fillMaxWidth()) {
                                        Column(Modifier.padding(10.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                            Text("${pad.displayName} [${pad.family} / ${pad.transport}]", fontWeight = FontWeight.Medium)
                                            Text("VID: 0x%04x PID: 0x%04x | HW Rumble: ${pad.hasHardwareRumble} | Trigger Rumble: ${pad.hasTriggerRumble}".format(pad.vendorId, pad.productId), style = MaterialTheme.typography.labelSmall)
                                            OutlinedButton(onClick = { onTestControllerHaptic(pad) }) {
                                                Text("Test Haptic Pulse")
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
