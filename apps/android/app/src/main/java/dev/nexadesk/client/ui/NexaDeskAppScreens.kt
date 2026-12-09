package dev.nexadesk.client.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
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
import dev.nexadesk.client.wan.StreamingTransportMode
import dev.nexadesk.client.wan.WanProfilePreset
import dev.nexadesk.client.wan.WanRemoteManager
import dev.nexadesk.client.wan.WanRouteType

enum class ClientTab(val label: String) {
    HOSTS("Hosts"),
    DASHBOARD("Dashboard"),
    DESKTOP("Desktop"),
    GAMING("Gaming"),
    CONTROLLERS("Gamepad")
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalComposeUiApi::class)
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
    lastHapticStatus: String,
    onPairControlPlaneQr: (String, String, Int) -> Unit = { _, _, _ -> },
    onVerifyControlPlaneSession: () -> Unit = {},
    onDisconnectControlPlaneSession: () -> Unit = {},
    onSelectTransportMode: (StreamingTransportMode) -> Unit = {},
    onSelectWanProfile: (WanProfilePreset) -> Unit = {},
    onRefreshWanStatus: () -> Unit = {},
    onAuthorizeWanDesktop: (String) -> Unit = {},
    onAuthorizeWanDesktopWithKey: (String, String?) -> Unit = { ip, _ -> onAuthorizeWanDesktop(ip) },
    onReconnectWanRemote: () -> Unit = {},
    onUpdateWanLimits: (Int, Double) -> Unit = { _, _ -> },
    onDisconnectWanRemote: () -> Unit = {}
) {
    var selectedTab by remember { mutableIntStateOf(0) }
    var manualIp by remember { mutableStateOf("") }
    var manualError by remember { mutableStateOf<String?>(null) }
    var wanOverlayIp by remember(snapshot.wanSession.hostOverlayIp) {
        mutableStateOf(snapshot.wanSession.hostOverlayIp)
    }
    var wanPeerKey by remember(snapshot.wanSession.peerPublicKey) {
        mutableStateOf(snapshot.wanSession.peerPublicKey)
    }
    var wanOverlayError by remember { mutableStateOf<String?>(null) }
    var cpQrUri by remember { mutableStateOf("") }
    var cpPin by remember { mutableStateOf("") }
    var cpPortText by remember { mutableStateOf("47995") }
    var pointerMode by remember { mutableStateOf(touchController.mode) }
    val deadzone = snapshot.controllerDeadzone

    Scaffold(
        modifier = Modifier.semantics { testTagsAsResourceId = true },
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text("NexaDesk Client", fontWeight = FontWeight.SemiBold, modifier = Modifier.testTag("topbar_title"))
                        Text(
                            "State: ${snapshot.sessionState.name}" +
                                (snapshot.lastMeasuredRttMs?.let { " | ${it} ms" } ?: ""),
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.testTag("topbar_session_state")
                        )
                    }
                },
                actions = {
                    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(end = 12.dp)) {
                        Text("Dark", style = MaterialTheme.typography.labelSmall)
                        Switch(checked = darkTheme, onCheckedChange = onToggleTheme, modifier = Modifier.testTag("topbar_theme_switch"))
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
                        label = { Text(tab.label) },
                        modifier = Modifier.testTag("nav_tab_${tab.name.lowercase()}")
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
                .verticalScroll(rememberScrollState())
                .testTag("main_content_scroll"),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            snapshot.activePinChallenge?.let { activePin ->
                Card(
                    modifier = Modifier.fillMaxWidth().testTag("pairing_pin_banner"),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer)
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(
                            "Sunshine Host Pairing PIN: $activePin",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold,
                            modifier = Modifier.testTag("pairing_pin_value")
                        )
                        Text(
                            "Enter this 4-digit PIN inside Sunshine Web UI (https://localhost:47990/pin) on your Windows host to approve pairing.",
                            style = MaterialTheme.typography.bodySmall
                        )
                    }
                }
            }

            when (ClientTab.entries[selectedTab]) {
                ClientTab.HOSTS -> {
                    Card(modifier = Modifier.fillMaxWidth().testTag("streaming_mode_card")) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Streaming Connectivity Mode", style = MaterialTheme.typography.titleMedium)
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp)
                            ) {
                                FilterChip(
                                    selected = snapshot.wanSession.transportMode == StreamingTransportMode.USB_WIRED,
                                    onClick = { onSelectTransportMode(StreamingTransportMode.USB_WIRED) },
                                    label = { Text("Local USB") },
                                    modifier = Modifier.testTag("mode_usb_chip")
                                )
                                FilterChip(
                                    selected = snapshot.wanSession.transportMode == StreamingTransportMode.LOCAL_WIFI,
                                    onClick = { onSelectTransportMode(StreamingTransportMode.LOCAL_WIFI) },
                                    label = { Text("Local Wi-Fi") },
                                    modifier = Modifier.testTag("mode_wifi_chip")
                                )
                                FilterChip(
                                    selected = snapshot.wanSession.transportMode == StreamingTransportMode.SECURE_WAN_INTERNET,
                                    onClick = { onSelectTransportMode(StreamingTransportMode.SECURE_WAN_INTERNET) },
                                    label = { Text("Remote WAN") },
                                    modifier = Modifier.testTag("mode_wan_chip")
                                )
                            }
                            Text(
                                if (snapshot.wanSession.transportMode.worksOfflineWithoutInternet()) {
                                    "${snapshot.wanSession.transportMode.label}: works offline without Internet."
                                } else {
                                    "Remote Internet mode requires encrypted WireGuard/Tailscale overlay & paired Control Plane."
                                },
                                style = MaterialTheme.typography.bodySmall,
                                modifier = Modifier.testTag("mode_description_text")
                            )
                        }
                    }

                    if (snapshot.wanSession.transportMode == StreamingTransportMode.SECURE_WAN_INTERNET) {
                        val wan = snapshot.wanSession
                        val estGbHr = WanRemoteManager.estimatedGbPerHour(wan.currentBitrateKbps)
                        Card(modifier = Modifier.fillMaxWidth().testTag("wan_remote_card")) {
                            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Remote Internet Access (Secure WAN)", style = MaterialTheme.typography.titleMedium)
                                Text(
                                    "Tunnel: ${wan.tunnelState.name} | Route: ${
                                        when (wan.routeType) {
                                            WanRouteType.DIRECT_PEER_TO_PEER -> "Direct P2P"
                                            WanRouteType.PEER_RELAY -> "Peer Relay"
                                            WanRouteType.ENCRYPTED_RELAY -> "Encrypted Relay"
                                            WanRouteType.UNREACHABLE -> "Unreachable"
                                        }
                                    } | Host: ${if (wan.hostOnline) "Online" else "Offline"}",
                                    style = MaterialTheme.typography.bodySmall,
                                    modifier = Modifier.testTag("wan_status_summary")
                                )
                                Text(wan.statusMessage, style = MaterialTheme.typography.bodySmall)
                                Text(
                                    wan.overlayReadiness.providerNote,
                                    style = MaterialTheme.typography.labelSmall
                                )
                                Text(
                                    "VPN Consent: ${if (wan.overlayReadiness.vpnPermissionGranted) "Granted" else "Not granted"} | Tunnel Active: ${if (wan.overlayReadiness.overlayInterfaceActive) "Yes" else "No (External Tailscale/WireGuard required)"} | Metered Mobile Data: ${if (wan.overlayReadiness.isMeteredMobileData) "Yes (Cap ${wan.maxMobileBitrateKbps / 1000} Mbps)" else "No"}",
                                    style = MaterialTheme.typography.labelSmall
                                )
                                Text(
                                    "Bitrate: ${wan.currentBitrateKbps / 1000.0} Mbps | Est: $estGbHr GB/hr | Session: ${wan.estimatedSessionGb} / ${wan.mobileDataCapGb} GB (${wan.sessionDurationSecs}s)",
                                    style = MaterialTheme.typography.labelSmall
                                )
                                Text(
                                    "RTT: ${wan.lastRttMs?.let { "${it.toInt()} ms" } ?: "N/A"} | Jitter: ${wan.jitterMs?.let { "$it ms" } ?: "N/A"} | Loss: ${wan.packetLossPct?.let { "$it%" } ?: "N/A"} | Peer Auth: ${if (wan.peerIdentityVerified) "Verified" else "Unverified"}",
                                    style = MaterialTheme.typography.labelSmall
                                )
                                wan.dataCapWarning?.let { warn ->
                                    Text(warn, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                                }
                                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    listOf(
                                        WanProfilePreset.MOBILE_SAVER to "720p30 3M",
                                        WanProfilePreset.BALANCED to "720p60 5M",
                                        WanProfilePreset.HIGH_QUALITY to "1080p60 10M"
                                    ).forEach { (preset, tag) ->
                                        FilterChip(
                                            selected = wan.profilePreset == preset,
                                            onClick = { onSelectWanProfile(preset) },
                                            label = { Text("${preset.label} ($tag)") }
                                        )
                                    }
                                }
                                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                    listOf(
                                        1.5 to "1.5 GB Cap",
                                        2.5 to "2.5 GB Cap",
                                        5.0 to "5.0 GB Cap"
                                    ).forEach { (capGb, label) ->
                                        FilterChip(
                                            selected = wan.mobileDataCapGb == capGb,
                                            onClick = { onUpdateWanLimits(wan.maxMobileBitrateKbps, capGb) },
                                            label = { Text(label) }
                                        )
                                    }
                                }
                                OutlinedTextField(
                                    value = wanOverlayIp,
                                    onValueChange = {
                                        wanOverlayIp = it
                                        wanOverlayError = null
                                    },
                                    label = { Text("Host Overlay IPv4 (100.64.0.0/10) or IPv6 ULA (fd7a:...)") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth().testTag("wan_overlay_ip_input")
                                )
                                OutlinedTextField(
                                    value = wanPeerKey,
                                    onValueChange = {
                                        wanPeerKey = it
                                        wanOverlayError = null
                                    },
                                    label = { Text("Expected Peer PublicKey (e.g. nodekey:...)") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth().testTag("wan_peer_key_input")
                                )
                                wanOverlayError?.let { err ->
                                    Text(err, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                                }
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    OutlinedButton(onClick = onRefreshWanStatus) { Text("Refresh WAN") }
                                    Button(
                                        enabled = wanOverlayIp.isNotBlank(),
                                        onClick = {
                                            when (val v = WanRemoteManager.validateOverlayIp(wanOverlayIp)) {
                                                is HostAddressValidation.Valid -> {
                                                    if (wanPeerKey.isNotBlank() && !WanRemoteManager.isValidPeerPublicKey(wanPeerKey)) {
                                                        wanOverlayError = "Invalid peer PublicKey format."
                                                    } else {
                                                        onAuthorizeWanDesktopWithKey(v.normalizedIp, wanPeerKey.trim().ifBlank { null })
                                                    }
                                                }
                                                is HostAddressValidation.Invalid -> wanOverlayError = v.reason
                                            }
                                        },
                                        modifier = Modifier.testTag("wan_launch_desktop_button")
                                    ) { Text("Connect Desktop") }
                                }
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    OutlinedButton(onClick = onReconnectWanRemote) { Text("Reconnect WAN") }
                                    OutlinedButton(onClick = onDisconnectWanRemote) { Text("Disconnect WAN") }
                                }
                            }
                        }
                    }

                    Card(modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("LAN & Trusted VPN Host Discovery", style = MaterialTheme.typography.titleMedium)
                            Text(
                                "Client ID: ${snapshot.clientUniqueIdHex} | Storage: AndroidKeyStore AES-GCM",
                                style = MaterialTheme.typography.labelSmall,
                                modifier = Modifier.testTag("hosts_client_id")
                            )
                            Button(
                                enabled = !snapshot.scanningLan,
                                onClick = onStartNsdScan,
                                modifier = Modifier.fillMaxWidth().testTag("hosts_scan_lan_button")
                            ) {
                                Text(if (snapshot.scanningLan) "Scanning LAN (_nvstream._tcp)..." else "Scan LAN Hosts (_nvstream._tcp)")
                            }
                            Text(snapshot.diagnostic, style = MaterialTheme.typography.bodySmall, modifier = Modifier.testTag("hosts_diagnostic_text"))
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
                                modifier = Modifier.fillMaxWidth().testTag("manual_ip_input")
                            )
                            manualError?.let {
                                Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall, modifier = Modifier.testTag("manual_ip_error"))
                            }
                            OutlinedButton(
                                onClick = {
                                    when (val v = HostAddressValidator.validate(manualIp)) {
                                        is HostAddressValidation.Valid -> onAddManualHost(v.normalizedIp)
                                        is HostAddressValidation.Invalid -> manualError = v.reason
                                    }
                                },
                                modifier = Modifier.fillMaxWidth().testTag("manual_ip_probe_button")
                            ) {
                                Text("Validate & Probe /serverinfo")
                            }
                        }
                    }

                    Card(modifier = Modifier.fillMaxWidth().testTag("control_plane_card")) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text("Control Plane TLS (Pinned Phase 6/7)", style = MaterialTheme.typography.titleMedium)
                            Text(
                                "CP State: ${snapshot.controlPlaneState.name}" +
                                    (snapshot.controlPlaneServerAddr?.let { " | $it" } ?: ""),
                                style = MaterialTheme.typography.bodySmall,
                                modifier = Modifier.testTag("cp_status_text")
                            )
                            Text(snapshot.controlPlaneDiagnostic, style = MaterialTheme.typography.bodySmall)
                            OutlinedTextField(
                                value = cpQrUri,
                                onValueChange = { cpQrUri = it },
                                label = { Text("nexadesk-pair://v1 URI") },
                                singleLine = true,
                                modifier = Modifier.fillMaxWidth()
                            )
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                OutlinedTextField(
                                    value = cpPin,
                                    onValueChange = { cpPin = it },
                                    label = { Text("Pairing PIN") },
                                    singleLine = true,
                                    modifier = Modifier.weight(1f)
                                )
                                OutlinedTextField(
                                    value = cpPortText,
                                    onValueChange = { cpPortText = it },
                                    label = { Text("TLS Port") },
                                    singleLine = true,
                                    modifier = Modifier.weight(0.6f)
                                )
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    enabled = cpQrUri.isNotBlank() && cpPin.isNotBlank(),
                                    onClick = {
                                        val parsedPort = cpPortText.trim().toIntOrNull() ?: 47995
                                        onPairControlPlaneQr(cpQrUri.trim(), cpPin.trim(), parsedPort)
                                        cpPin = ""
                                    }
                                ) { Text("Pair CP") }
                                OutlinedButton(
                                    enabled = snapshot.controlPlaneHasToken,
                                    onClick = onVerifyControlPlaneSession
                                ) { Text("Verify") }
                                OutlinedButton(
                                    enabled = snapshot.controlPlaneHasToken,
                                    onClick = onDisconnectControlPlaneSession
                                ) { Text("Disconnect CP") }
                            }
                        }
                    }

                    if (snapshot.hosts.isEmpty()) {
                        Text(
                            "No hosts discovered or saved yet. Scan LAN or enter your Windows Host IP above.",
                            style = MaterialTheme.typography.bodySmall,
                            modifier = Modifier.testTag("hosts_empty_state")
                        )
                    } else {
                        snapshot.hosts.forEach { host ->
                            val isSelected = host.hostId == snapshot.selectedHostId
                            Card(modifier = Modifier.fillMaxWidth().testTag("host_card_${host.ipAddress}")) {
                                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    Text(
                                        "${host.displayName} (${host.ipAddress}:${host.port})" + if (isSelected) " [Selected]" else "",
                                        fontWeight = FontWeight.Medium,
                                        modifier = Modifier.testTag("host_title_${host.ipAddress}")
                                    )
                                    Text(
                                        "Status: ${host.onlineState.name}" +
                                            (host.lastLatencyMs?.let { " ($it ms)" } ?: "") +
                                            " | Paired: ${host.isPaired}",
                                        style = MaterialTheme.typography.bodySmall,
                                        modifier = Modifier.testTag("host_status_${host.ipAddress}")
                                    )
                                    Text("TLS SHA-256: ${host.hostFingerprintSha256}", style = MaterialTheme.typography.labelSmall)
                                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        OutlinedButton(
                                            onClick = { onSelectHost(host.hostId); onProbeHost(host) },
                                            modifier = Modifier.testTag("host_probe_button_${host.ipAddress}")
                                        ) {
                                            Text("Probe")
                                        }
                                        if (host.isPaired) {
                                            Button(
                                                onClick = { onSelectHost(host.hostId); onConnectTrustedHost(host.hostId) },
                                                modifier = Modifier.testTag("host_connect_button_${host.ipAddress}")
                                            ) {
                                                Text("Connect")
                                            }
                                            OutlinedButton(
                                                onClick = { onUnpairHost(host.hostId) },
                                                modifier = Modifier.testTag("host_revoke_button_${host.ipAddress}")
                                            ) {
                                                Text("Revoke")
                                            }
                                        } else {
                                            Button(
                                                enabled = !snapshot.pairingInProgress && host.onlineState != HostOnlineState.OFFLINE,
                                                onClick = { onSelectHost(host.hostId); onPairHost(host) },
                                                modifier = Modifier.testTag("host_pair_button_${host.ipAddress}")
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
                            Text("Session State: ${snapshot.sessionState.name}", modifier = Modifier.testTag("dashboard_session_state"))
                            Text(
                                "Host State: ${snapshot.liveHostState.ifBlank { "Unknown (connect to sync)" }} | Current App ID: ${snapshot.liveCurrentGameId}",
                                modifier = Modifier.testTag("dashboard_host_state")
                            )
                            Text(
                                "Native Moonlight Engine: " + if (snapshot.moonlightEngine.installed) {
                                    "${snapshot.moonlightEngine.packageName} (${snapshot.moonlightEngine.versionName ?: "installed"})"
                                } else {
                                    "NOT INSTALLED (install GPL-3.0 Moonlight Android APK for native stream playback)"
                                },
                                style = MaterialTheme.typography.bodySmall,
                                modifier = Modifier.testTag("dashboard_moonlight_status")
                            )
                            Text(
                                "Permissions: view=${snapshot.permissions.view}, input=${snapshot.permissions.input}, audio=${snapshot.permissions.audio}",
                                modifier = Modifier.testTag("dashboard_permissions")
                            )
                            Text(snapshot.diagnostic, style = MaterialTheme.typography.bodySmall, modifier = Modifier.testTag("dashboard_diagnostic_text"))

                            if (snapshot.apps.isNotEmpty()) {
                                Text("Host Sunshine Apps (/applist):", style = MaterialTheme.typography.titleSmall)
                                snapshot.apps.forEach { app ->
                                    FilterChip(
                                        selected = snapshot.selectedAppId == app.id,
                                        onClick = { onSelectApp(app.id) },
                                        label = { Text("${app.title} (#${app.id})") },
                                        modifier = Modifier.testTag("dashboard_app_chip_${app.id}")
                                    )
                                }
                            }

                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Button(
                                    enabled = snapshot.sessionState == ClientSessionState.READY,
                                    onClick = { onRequestMode(EngineMode.GAMING) },
                                    modifier = Modifier.testTag("dashboard_start_gaming_button")
                                ) { Text("Start Gaming") }
                                OutlinedButton(
                                    enabled = false,
                                    onClick = { onRequestMode(EngineMode.DESKTOP) },
                                    modifier = Modifier.testTag("dashboard_start_desktop_button")
                                ) { Text("Desktop (Gated)") }
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                if (snapshot.selectedHostId != null &&
                                    (snapshot.sessionState == ClientSessionState.STARTING_GAMING || snapshot.sessionState == ClientSessionState.RECONNECTING)
                                ) {
                                    OutlinedButton(
                                        onClick = { onPollStreamStatus(snapshot.selectedHostId) },
                                        modifier = Modifier.testTag("dashboard_sync_status_button")
                                    ) {
                                        Text("Sync Host Status")
                                    }
                                }
                                OutlinedButton(
                                    enabled = snapshot.sessionState == ClientSessionState.GAMING_ACTIVE ||
                                        snapshot.sessionState == ClientSessionState.STARTING_GAMING,
                                    onClick = onStopMode,
                                    modifier = Modifier.testTag("dashboard_stop_stream_button")
                                ) { Text("Stop Stream") }
                                OutlinedButton(
                                    onClick = onDisconnectHost,
                                    modifier = Modifier.testTag("dashboard_disconnect_button")
                                ) {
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
                        modifier = Modifier.fillMaxWidth().testTag("desktop_session_card"),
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
                                    modifier = Modifier.weight(1f).testTag("desktop_start_nexadesk_button")
                                ) {
                                    Text("▶  Start NexaDesk", fontWeight = FontWeight.SemiBold)
                                }
                                OutlinedButton(
                                    enabled = canStop,
                                    onClick = onStopNexaDesk,
                                    modifier = Modifier.weight(1f).testTag("desktop_stop_nexadesk_button")
                                ) {
                                    Text("■  Stop NexaDesk", fontWeight = FontWeight.SemiBold)
                                }
                            }
                            if (!snapshot.diagnostic.isBlank()) {
                                Text(
                                    snapshot.diagnostic,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.testTag("desktop_diagnostic_text")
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
                                Switch(
                                    checked = !snapshot.permissions.input,
                                    onCheckedChange = onToggleViewOnly,
                                    modifier = Modifier.testTag("desktop_view_only_switch")
                                )
                            }
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(180.dp)
                                    .testTag("desktop_trackpad_surface")
                                    .background(MaterialTheme.colorScheme.surface, RoundedCornerShape(10.dp))
                                    .pointerInput(pointerMode, snapshot.permissions.input) {
                                        awaitEachGesture {
                                            val activePointers = linkedMapOf<Long, Pair<Float, Float>>()
                                            var hadPointers = false
                                            while (true) {
                                                val event = awaitPointerEvent()
                                                val nowMs = System.currentTimeMillis()
                                                val downNow = event.changes.filter { it.pressed }
                                                val w = size.width.toFloat().coerceAtLeast(1f)
                                                val h = size.height.toFloat().coerceAtLeast(1f)

                                                if (!hadPointers && downNow.isNotEmpty()) {
                                                    downNow.forEach { ch ->
                                                        activePointers[ch.id.value] = ch.position.x to ch.position.y
                                                    }
                                                    touchController.onTouchStart(
                                                        downNow.map {
                                                            dev.nexadesk.client.desktop.TouchPointerSample(
                                                                it.id.value.toInt(),
                                                                it.position.x,
                                                                it.position.y,
                                                                nowMs
                                                            )
                                                        },
                                                        w,
                                                        h
                                                    )
                                                    hadPointers = true
                                                } else if (hadPointers) {
                                                    if (downNow.isNotEmpty()) {
                                                        val newlyDown = downNow.filter { !activePointers.containsKey(it.id.value) }
                                                        downNow.forEach { ch ->
                                                            activePointers[ch.id.value] = ch.position.x to ch.position.y
                                                        }
                                                        val allSamples = downNow.map {
                                                            dev.nexadesk.client.desktop.TouchPointerSample(
                                                                it.id.value.toInt(),
                                                                it.position.x,
                                                                it.position.y,
                                                                nowMs
                                                            )
                                                        }
                                                        if (newlyDown.isNotEmpty()) {
                                                            touchController.onTouchStart(allSamples, w, h)
                                                        } else {
                                                            touchController.onTouchMove(allSamples, w, h)
                                                        }
                                                    } else {
                                                        val ended = event.changes.map { ch ->
                                                            val last = activePointers[ch.id.value]
                                                            dev.nexadesk.client.desktop.TouchPointerSample(
                                                                ch.id.value.toInt(),
                                                                if (ch.position.x != 0f || ch.position.y != 0f) ch.position.x else (last?.first ?: 0f),
                                                                if (ch.position.y != 0f || ch.position.x != 0f) ch.position.y else (last?.second ?: 0f),
                                                                nowMs
                                                            )
                                                        }
                                                        touchController.onTouchEnd(ended)
                                                        break
                                                    }
                                                }
                                            }
                                        }
                                    },
                            contentAlignment = Alignment.Center
                            ) {
                                Text(
                                    lastInputTrace.ifBlank { "Trackpad Surface (Tap = Left Click, Drag = Steer)" },
                                    style = MaterialTheme.typography.bodySmall,
                                    modifier = Modifier.testTag("desktop_input_trace")
                                )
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
                                valueRange = 4000f..20000f,
                                modifier = Modifier.testTag("gaming_bitrate_slider")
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
                                onValueChange = { onDeadzoneChanged(it) },
                                valueRange = 0f..0.35f
                            )
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text("Opt-In Phone Vibration Fallback (Separate from Controller Rumble)", modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                                Switch(
                                    checked = snapshot.allowPhoneVibrationFallback,
                                    onCheckedChange = onTogglePhoneVibration,
                                    modifier = Modifier.testTag("controllers_phone_vibration_switch")
                                )
                            }
                            if (lastHapticStatus.isNotBlank()) {
                                Text(lastHapticStatus, style = MaterialTheme.typography.labelSmall)
                            }
                            if (snapshot.controllers.isEmpty()) {
                                Text("No external USB OTG or Bluetooth gamepad detected on Android InputManager.", style = MaterialTheme.typography.bodySmall)
                                OutlinedButton(
                                    onClick = { onTestControllerHaptic(null) },
                                    modifier = Modifier.testTag("controllers_test_haptic_button")
                                ) {
                                    Text("Test Phone Fallback Haptic Honesty")
                                }
                            } else {
                                snapshot.controllers.forEach { pad ->
                                    Card(modifier = Modifier.fillMaxWidth()) {
                                        Column(Modifier.padding(10.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                            Text("${pad.displayName} [${pad.family} / ${pad.transport}]", fontWeight = FontWeight.Medium)
                                            Text("VID: 0x%04x PID: 0x%04x | HW Rumble: ${pad.hasHardwareRumble} | Trigger Rumble: ${pad.hasTriggerRumble}".format(pad.vendorId, pad.productId), style = MaterialTheme.typography.labelSmall)
                                            OutlinedButton(
                                                onClick = { onTestControllerHaptic(pad) },
                                                modifier = Modifier.testTag("controllers_test_haptic_button")
                                            ) {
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
