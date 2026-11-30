package dev.nexadesk.client.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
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
import dev.nexadesk.client.model.ClientSessionState
import dev.nexadesk.client.model.EngineMode
import dev.nexadesk.client.model.SessionPermissions
import dev.nexadesk.client.model.StreamQualityConfig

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
    sessionState: ClientSessionState,
    discoveredHosts: List<DiscoveredHost>,
    discoveryDiagnostic: String,
    controllers: List<AndroidControllerInfo>,
    permissions: SessionPermissions,
    darkTheme: Boolean,
    onToggleTheme: (Boolean) -> Unit,
    onStartNsdScan: () -> Unit,
    onAddManualHost: (String) -> Unit,
    onPairHost: (DiscoveredHost, String) -> Unit,
    onUnpairHost: (String) -> Unit,
    onRequestMode: (EngineMode) -> Unit,
    onStopMode: () -> Unit,
    onToggleViewOnly: (Boolean) -> Unit,
    onDisconnectHost: () -> Unit,
    touchController: DesktopTouchController,
    lastInputTrace: String
) {
    var selectedTab by remember { mutableIntStateOf(0) }
    var manualIp by remember { mutableStateOf("") }
    var manualError by remember { mutableStateOf<String?>(null) }
    var pinCode by remember { mutableStateOf("") }
    var quality by remember { mutableStateOf(StreamQualityConfig()) }
    var pointerMode by remember { mutableStateOf(touchController.mode) }
    var deadzone by remember { mutableFloatStateOf(0.08f) }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text("NexaDesk Client", fontWeight = FontWeight.SemiBold)
                        Text(
                            "State: ${sessionState.name}",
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
            when (ClientTab.entries[selectedTab]) {
                ClientTab.HOSTS -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Welcome to NexaDesk", style = MaterialTheme.typography.titleMedium)
                            Text(
                                "Gaming-first on Android phones; manual Desktop switching always available. " +
                                    "LAN discovery uses Android NsdManager and requires Wi-Fi connectivity on the same local subnet or trusted VPN.",
                                style = MaterialTheme.typography.bodySmall
                            )
                            Button(onClick = onStartNsdScan, modifier = Modifier.fillMaxWidth()) {
                                Text("Scan LAN Hosts (_nvstream._tcp)")
                            }
                            Text(discoveryDiagnostic, style = MaterialTheme.typography.labelSmall)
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
                                Text("Validate & Add Host")
                            }
                        }
                    }

                    if (discoveredHosts.isEmpty()) {
                        Text(
                            "No hosts discovered or verified yet. Scan LAN or enter your Windows Host IP above.",
                            style = MaterialTheme.typography.bodySmall
                        )
                    } else {
                        discoveredHosts.forEach { host ->
                            Card(modifier = Modifier.fillMaxWidth()) {
                                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Text("${host.displayName} (${host.ipAddress}:${host.port})", fontWeight = FontWeight.Medium)
                                    Text("Fingerprint: ${host.hostFingerprintSha256}", style = MaterialTheme.typography.labelSmall)
                                    OutlinedTextField(
                                        value = pinCode,
                                        onValueChange = { pinCode = it.take(8) },
                                        label = { Text("Expiring Host PIN") },
                                        singleLine = true,
                                        modifier = Modifier.fillMaxWidth()
                                    )
                                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Button(onClick = { onPairHost(host, pinCode) }) {
                                            Text("Pair & Connect")
                                        }
                                        OutlinedButton(onClick = { onUnpairHost(host.hostId) }) {
                                            Text("Revoke / Unpair")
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
                            Text("Session State: ${sessionState.name}")
                            Text("Permissions: view=${permissions.view}, input=${permissions.input}, audio=${permissions.audio}")
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    enabled = sessionState == ClientSessionState.READY,
                                    onClick = { onRequestMode(EngineMode.GAMING) }
                                ) { Text("Start Gaming") }
                                OutlinedButton(
                                    enabled = sessionState == ClientSessionState.READY,
                                    onClick = { onRequestMode(EngineMode.DESKTOP) }
                                ) { Text("Desktop (Conditional)") }
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                OutlinedButton(
                                    enabled = sessionState == ClientSessionState.GAMING_ACTIVE || sessionState == ClientSessionState.DESKTOP_ACTIVE,
                                    onClick = onStopMode
                                ) { Text("Stop Mode") }
                                OutlinedButton(onClick = onDisconnectHost) {
                                    Text("Disconnect & Clear Inputs")
                                }
                            }
                        }
                    }
                }

                ClientTab.DESKTOP -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Desktop Mode Touch & Trackpad", style = MaterialTheme.typography.titleMedium)
                            Text(
                                "Note: Windows Desktop live launch stays gated (CONDITIONAL_NOT_IMPLEMENTED) until host HDR/WebRTC audio ship.",
                                style = MaterialTheme.typography.bodySmall
                            )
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
                                Switch(checked = !permissions.input, onCheckedChange = onToggleViewOnly)
                            }
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(180.dp)
                                    .background(MaterialTheme.colorScheme.surface, RoundedCornerShape(10.dp))
                                    .pointerInput(pointerMode, permissions.input) {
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
                                    .pointerInput(pointerMode, permissions.input) {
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
                            Text("Gaming Mode Profile (${quality.resolution} @ ${quality.fps}fps)", style = MaterialTheme.typography.titleMedium)
                            Text("Bitrate Cap: ${quality.bitrateKbps / 1000} Mbps | Codec: ${quality.codec} | Audio FX: ${quality.audioFxOn}")
                            Text(
                                "Recommended for 2.4 GHz Wi-Fi & GTX 1650: 6–8 Mbps HEVC, single client only, Audio FX ON.",
                                style = MaterialTheme.typography.bodySmall
                            )
                            Slider(
                                value = quality.bitrateKbps.toFloat(),
                                onValueChange = { quality = quality.copy(bitrateKbps = it.toInt()) },
                                valueRange = 4000f..20000f
                            )
                        }
                    }
                }

                ClientTab.CONTROLLERS -> {
                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Android Controllers & Dead-Zone Calibration", style = MaterialTheme.typography.titleMedium)
                            Text("Radial Stick Dead-Zone: ${(deadzone * 100).toInt()}%")
                            Slider(value = deadzone, onValueChange = { deadzone = it }, valueRange = 0f..0.35f)
                            if (controllers.isEmpty()) {
                                Text("No external USB OTG or Bluetooth gamepad detected on Android InputManager.", style = MaterialTheme.typography.bodySmall)
                            } else {
                                controllers.forEach { pad ->
                                    Text("${pad.displayName} [${pad.transport}] — Hardware Rumble: ${pad.hasHardwareRumble}")
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
