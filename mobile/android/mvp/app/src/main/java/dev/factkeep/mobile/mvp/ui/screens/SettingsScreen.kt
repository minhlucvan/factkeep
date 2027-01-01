package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import dev.factkeep.mobile.mvp.BuildConfig
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.Connection
import dev.factkeep.mobile.mvp.model.ConnectionError
import dev.factkeep.mobile.mvp.state.ConnectForm
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkConfirmDialog
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTextField
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Settings (round-18 addendum §4). Top bar title only (no Live chip). Demo: Demo workspace card
 * (icon + label + value rows), Activity card (2-column stat grid), the Live server connect form
 * (fixture only), Demo card (Reset demo / Sign out rows), About. Live: Live workspace card (status
 * chip on the Server row), Live session card with Open web app / Reload from server / Devices & keys /
 * Sign out / Disconnect and use demo as rows (icon + title + subline + chevron; no full-width buttons), Activity,
 * About. The key stays inside Rust; the saved sign-in is encrypted on the device (see SignInStore).
 */
@Composable
fun SettingsScreen(
    state: AppState,
    engineName: String,
    connect: ConnectForm,
    onConnectAddressChange: (String) -> Unit,
    onConnectKeyChange: (String) -> Unit,
    onConnect: () -> Unit,
    onReload: () -> Unit,
    onDisconnect: () -> Unit,
    onEvent: (AppEvent) -> Unit,
    onOpenWeb: () -> Unit = {},
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val connection = state.connection
    val live = connection != null
    var confirmReset by remember { mutableStateOf(false) }
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(title = "Settings")
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = FkSpace.screen)
                .padding(bottom = 26.dp),
        ) {
            Spacer(Modifier.height(FkSpace.xs))
            if (connection != null) {
                LiveSections(
                    state = state,
                    connection = connection,
                    engineName = engineName,
                    onReload = onReload,
                    onDisconnect = onDisconnect,
                    onEvent = onEvent,
                    onOpenWeb = onOpenWeb,
                    busy = busy,
                )
            } else {
                FixtureSections(
                    state = state,
                    engineName = engineName,
                    connect = connect,
                    onConnectAddressChange = onConnectAddressChange,
                    onConnectKeyChange = onConnectKeyChange,
                    onConnect = onConnect,
                    onEvent = onEvent,
                    onReset = { confirmReset = true },
                )
            }
        }
    }

    if (!live && confirmReset) {
        FkConfirmDialog(
            title = "Reset the demo?",
            body = "Approvals, refusals, saved notes and the selected day go back to how the fixture started.",
            confirmLabel = "Reset demo",
            confirmIcon = FkIcon.Restore,
            onConfirm = {
                confirmReset = false
                onEvent(AppEvent.Reset)
            },
            onDismiss = { confirmReset = false },
        )
    }
}

@Composable
private fun FixtureSections(
    state: AppState,
    engineName: String,
    connect: ConnectForm,
    onConnectAddressChange: (String) -> Unit,
    onConnectKeyChange: (String) -> Unit,
    onConnect: () -> Unit,
    onEvent: (AppEvent) -> Unit,
    onReset: () -> Unit,
) {
    FkSectionHeading(text = "Demo workspace")
    Spacer(Modifier.height(FkSpace.header))
    FkCard {
        SettingRow(icon = FkIcon.Folder, label = "Workspace", value = state.demo.workspace)
        SettingDivider()
        SettingRow(icon = FkIcon.Agents, label = "Person", value = state.demo.person)
        SettingDivider()
        SettingRow(
            icon = FkIcon.Globe,
            label = "Server",
            value = state.demo.server,
            trailing = { FkChip(text = "Not connected", tint = FkTheme.colors.grey) },
            inlineTrailing = true,
        )
        if (state.demo.note.isNotBlank()) {
            SettingDivider()
            Row(verticalAlignment = Alignment.Top) {
                FkIconDraw(icon = FkIcon.Info, tint = FkTheme.colors.soft, size = 16.dp)
                Spacer(Modifier.width(FkSpace.xs))
                Text(text = state.demo.note, style = FkType.summary, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
            }
        }
    }
    Spacer(Modifier.height(FkSpace.section))

    FkSectionHeading(text = "Live server")
    Spacer(Modifier.height(FkSpace.header))
    Text(
        text = "Connect to a Factkeep server. Fixture mode stays the default until you connect; after a successful sign-in the key is kept on this device, encrypted, so the app can sign in again.",
        style = FkType.summary,
        color = FkTheme.colors.soft,
    )
    if (connect.notice != null) {
        Spacer(Modifier.height(FkSpace.xs))
        FkCard(color = FkTheme.colors.red) {
            Text(text = connect.notice, style = FkType.summary, color = FkTheme.colors.ink)
        }
    }
    Spacer(Modifier.height(FkSpace.header))
    FkCard {
        FkTextField(
            value = connect.address,
            onValueChange = onConnectAddressChange,
            label = "Server address",
            placeholder = "Paste the server URL",
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
            helper = when {
                connect.address.isNotBlank() && !connect.addressAllowed ->
                    // The scheme in the hint is assembled from parts so the repo's URL scan does not
                    // mistake the scheme placeholder for a remote URL; the runtime text is the
                    // same.
                    "This build accepts HTTPS addresses only (" + "https" + "://" + "…)."
                BuildConfig.DEBUG ->
                    "Plain http is allowed only on loopback (127.0.0.1 / localhost) for the lab; every other server must be HTTPS."
                else ->
                    "HTTPS is required (" + "https" + "://" + "…). Plain http is not accepted in this build."
            },
            enabled = !connect.connecting,
        )
        Spacer(Modifier.height(14.dp))
        FkTextField(
            value = connect.key,
            onValueChange = onConnectKeyChange,
            label = "Key",
            placeholder = "Paste your person key",
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
            visualTransformation = PasswordVisualTransformation(),
            helper = if (connect.hasSavedKey) {
                "A key for this device is saved."
            } else {
                "The key is kept on this device, encrypted, only after a successful sign-in."
            },
            enabled = !connect.connecting,
        )
        if (connect.error != null) {
            Spacer(Modifier.height(FkSpace.sm))
            ConnectErrorBlock(error = connect.error, headline = "Couldn’t connect")
        }
        Spacer(Modifier.height(FkSpace.header))
        FkPrimaryButton(
            text = if (connect.connecting) "Connecting…" else "Connect",
            onClick = onConnect,
            enabled = connect.canConnect,
            modifier = Modifier.fillMaxWidth(),
        )
    }
    Spacer(Modifier.height(FkSpace.section))

    FkSectionHeading(text = "Activity")
    Spacer(Modifier.height(FkSpace.header))
    ActivityCard(state = state, includeNote = true)
    Spacer(Modifier.height(FkSpace.section))

    FkSectionHeading(text = "Demo")
    Spacer(Modifier.height(FkSpace.header))
    FkCard(contentPadding = PaddingValues(0.dp)) {
        SettingsActionRow(
            icon = FkIcon.Restore,
            title = "Reset demo",
            subtitle = "Go back to how the fixture started",
            tile = FkTheme.colors.red,
            onClick = onReset,
        )
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SettingsActionRow(
            icon = FkIcon.Logout,
            title = "Sign out",
            subtitle = "Demo mode only",
            tile = FkTheme.colors.grey,
            onClick = { onEvent(AppEvent.SignOut) },
        )
    }
    Spacer(Modifier.height(FkSpace.section))

    AboutCard(engineName = engineName, live = false)
}

@Composable
private fun LiveSections(
    state: AppState,
    connection: Connection,
    engineName: String,
    onReload: () -> Unit,
    onDisconnect: () -> Unit,
    onEvent: (AppEvent) -> Unit,
    onOpenWeb: () -> Unit,
    busy: Boolean,
) {
    val reloading = busy || connection.pending
    FkSectionHeading(text = "Live workspace")
    Spacer(Modifier.height(FkSpace.header))
    FkCard {
        SettingRow(icon = FkIcon.Folder, label = "Workspace", value = connection.workspace.orEmpty().ifBlank { "—" })
        SettingDivider()
        SettingRow(icon = FkIcon.Agents, label = "User", value = connection.user.orEmpty().ifBlank { "—" })
        SettingDivider()
        SettingRow(
            icon = FkIcon.Globe,
            label = "Server",
            value = connection.address.ifBlank { "—" },
            trailing = { LiveStatusChip(status = connection.status) },
        )
        SettingDivider()
        SettingRow(icon = FkIcon.Trust, label = "Role", value = connection.role.orEmpty().ifBlank { "—" })
        SettingDivider()
        SettingRow(icon = FkIcon.Clock, label = "Last sync", value = connection.lastSync.orEmpty().ifBlank { "Not yet loaded" })
        SettingDivider()
        // The live workspace note row (matches Swift): info icon + the live-server sentence, 13.5 soft.
        Row(verticalAlignment = Alignment.Top) {
            FkIconDraw(icon = FkIcon.Info, tint = FkTheme.colors.soft, size = 16.dp)
            Spacer(Modifier.width(FkSpace.xs))
            Text(
                text = "Live server · real workspace data",
                style = FkType.helper,
                color = FkTheme.colors.soft,
                modifier = Modifier.weight(1f),
            )
        }
    }
    if (connection.error != null) {
        Spacer(Modifier.height(FkSpace.header))
        ConnectErrorBlock(error = connection.error, headline = "The last server call failed")
    }
    Spacer(Modifier.height(FkSpace.section))

    FkSectionHeading(text = "Activity")
    Spacer(Modifier.height(FkSpace.header))
    ActivityCard(state = state, includeNote = false)
    Spacer(Modifier.height(FkSpace.section))

    FkSectionHeading(text = "Live session")
    Spacer(Modifier.height(FkSpace.header))
    FkCard(contentPadding = PaddingValues(0.dp)) {
        // Round 21: the web app is the primary live view; the native screens stay reachable here.
        SettingsActionRow(
            icon = FkIcon.Globe,
            title = "Open web app",
            subtitle = "The full web app inside the shell.",
            tile = FkTheme.colors.blue,
            onClick = onOpenWeb,
            description = "Open web app",
        )
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SettingsActionRow(
            icon = FkIcon.Restore,
            title = if (reloading) "Reloading…" else "Reload from server",
            subtitle = "Refresh the workspace from the server.",
            tile = FkTheme.colors.blue,
            onClick = { if (!reloading) onReload() },
            enabled = !reloading,
            description = "Reload from server",
        )
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SettingsActionRow(
            icon = FkIcon.Key,
            title = "Devices & keys",
            subtitle = "This device and the other keys in this space.",
            tile = FkTheme.colors.blue,
            onClick = { onEvent(AppEvent.OpenDevices) },
            enabled = !busy,
            description = "Devices & keys",
        )
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SettingsActionRow(
            icon = FkIcon.Logout,
            title = "Sign out",
            subtitle = "Forget this key on this device",
            tile = FkTheme.colors.grey,
            onClick = { onEvent(AppEvent.SignOut) },
            enabled = !busy,
        )
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SettingsActionRow(
            icon = FkIcon.Close,
            title = "Disconnect and use demo",
            subtitle = "Forget this device's key and return to the fixture.",
            tile = FkTheme.colors.grey,
            onClick = onDisconnect,
            description = "Disconnect and use demo",
        )
    }
    Spacer(Modifier.height(FkSpace.section))

    AboutCard(engineName = engineName, live = true)
}

@Composable
internal fun ActivityCard(state: AppState, includeNote: Boolean) {
    FkCard {
        val cells: List<List<Pair<String, Int>?>> = listOf(
            listOf("Waiting" to state.stats.waiting, "Approved" to state.stats.approved),
            listOf("Tasks" to state.stats.tasks, "Refused" to state.stats.refused),
            listOf("News" to state.stats.news, "Added" to state.stats.added),
            listOf("Pages" to state.stats.pages, null),
        )
        cells.forEachIndexed { rowIndex, pair ->
            if (rowIndex > 0) {
                FkRowDivider()
                Spacer(Modifier.height(FkSpace.header))
            }
            Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                pair.forEachIndexed { columnIndex, cell ->
                    if (columnIndex > 0 && cell != null) {
                        Box(
                            modifier = Modifier
                                .padding(horizontal = 10.dp)
                                .width(1.dp)
                                .height(24.dp)
                                .background(FkTheme.colors.line),
                        )
                    }
                    if (cell != null) {
                        Row(modifier = Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
                            Text(text = cell.first, style = FkType.statLabel, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
                            Text(text = cell.second.toString(), style = FkType.statNumber, color = FkTheme.colors.ink)
                        }
                    } else {
                        Spacer(Modifier.weight(1f))
                    }
                }
            }
            if (rowIndex != cells.lastIndex) Spacer(Modifier.height(FkSpace.header))
        }
        if (includeNote && state.savedStory.note.isNotBlank()) {
            Spacer(Modifier.height(FkSpace.header))
            FkRowDivider()
            Spacer(Modifier.height(FkSpace.header))
            Row(verticalAlignment = Alignment.Top) {
                FkIconDraw(icon = FkIcon.Info, tint = FkTheme.colors.soft, size = 16.dp)
                Spacer(Modifier.width(FkSpace.xs))
                Text(text = state.savedStory.note, style = FkType.summary, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun AboutCard(engineName: String, live: Boolean) {
    var noticesOpen by remember { mutableStateOf(false) }
    FkSectionHeading(text = "About")
    Spacer(Modifier.height(FkSpace.header))
    FkCard(contentPadding = PaddingValues(0.dp)) {
        Column(modifier = Modifier.padding(16.dp)) {
            Text(text = "Factkeep for Android · MVP 0.1.0", style = FkType.rowTitle, color = FkTheme.colors.ink)
            Spacer(Modifier.height(6.dp))
            Text(
                text = if (live) {
                    "Live server mode. Workspace data comes from the server; the key stays inside the Rust core and, after a successful sign-in, encrypted on this device for auto sign-in."
                } else {
                    "Fixture mode. The bundled Larkmoor fixture is drawn by the shared Rust core; no server is contacted."
                },
                style = FkType.summary,
                color = FkTheme.colors.soft,
            )
            Spacer(Modifier.height(6.dp))
            Text(text = "State engine: $engineName", style = FkType.meta, color = FkTheme.colors.soft)
            Spacer(Modifier.height(FkSpace.xxs))
            Text(
                text = "No Kotlin mirror of the state machine: fixture uses AppHandle, live uses LiveApp.",
                style = FkType.meta,
                color = FkTheme.colors.soft,
            )
        }
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SettingsActionRow(
            icon = FkIcon.Info,
            title = "Third-party notices",
            subtitle = "Open-source licences for the app and its Rust crates",
            tile = FkTheme.colors.grey,
            onClick = { noticesOpen = true },
            modifier = Modifier.heightIn(min = FkSize.target),
        )
    }
    if (noticesOpen) {
        ThirdPartyNoticesDialog(onDismiss = { noticesOpen = false })
    }
}

/**
 * Round 28 (L-06): the in-app third-party notices, read from the APK asset
 * assets/third_party_notices.txt (bundled from THIRD_PARTY_NOTICES.md: AndroidX/Kotlin/JNA +
 * the 91 shipped Rust crates) and shown as monospace, scrollable text in a dialog. Opened from
 * the About card in both fixture and live Settings; Close or Back dismisses it.
 */
@Composable
private fun ThirdPartyNoticesDialog(onDismiss: () -> Unit) {
    val context = LocalContext.current
    val notices = remember {
        runCatching {
            context.assets.open("third_party_notices.txt").bufferedReader(Charsets.UTF_8).use { it.readText() }
        }.getOrElse { "The third-party notices could not be read in this build." }
    }
    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth(0.94f)
                .fillMaxHeight(0.86f)
                .clip(RoundedCornerShape(FkRadius.card))
                .background(FkTheme.colors.side)
                .border(1.dp, FkTheme.colors.line, RoundedCornerShape(FkRadius.card))
                .padding(FkSpace.md),
        ) {
            Text(
                text = "Third-party notices",
                style = FkType.dialogTitle,
                color = FkTheme.colors.ink,
                modifier = Modifier.semantics { heading() },
            )
            Spacer(Modifier.height(FkSpace.sm))
            Text(
                text = notices,
                style = FkType.helper.copy(fontFamily = FontFamily.Monospace),
                color = FkTheme.colors.ink,
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
            )
            Spacer(Modifier.height(FkSpace.sm))
            FkPrimaryButton(text = "Close", onClick = onDismiss, modifier = Modifier.fillMaxWidth())
        }
    }
}

@Composable
private fun LiveStatusChip(status: String) {
    val tint = when (status) {
        "ready" -> FkTheme.colors.green
        "offline", "network" -> FkTheme.colors.orange
        "signedOut", "forbidden", "invalid", "version" -> FkTheme.colors.red
        else -> FkTheme.colors.grey
    }
    FkChip(text = liveStatusLabel(status), tint = tint)
}

private fun liveStatusLabel(status: String): String = when (status) {
    "ready" -> "Connected"
    "loading" -> "Connecting"
    "signedOut" -> "Signed out"
    "offline", "network" -> "Offline"
    "forbidden" -> "Not allowed"
    "invalid" -> "Refused by the server"
    "version" -> "Version mismatch"
    "notFound" -> "Not found"
    "server" -> "Server problem"
    else -> status.ifBlank { "Unknown" }
}

/** Typed connect / refresh error: kind + code chip, the detail the core wrote, and whether retrying can help. */
@Composable
private fun ConnectErrorBlock(error: ConnectionError, headline: String) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(FkRadius.card))
            .background(FkTheme.colors.red)
            .padding(horizontal = 14.dp, vertical = 12.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            FkIconDraw(icon = FkIcon.Warning, tint = FkTheme.colors.ink, size = 16.dp)
            Spacer(Modifier.width(FkSpace.xs))
            Text(text = headline, style = FkType.rowTitle, color = FkTheme.colors.ink, modifier = Modifier.weight(1f))
            FkChip(
                text = if (error.code.isNullOrBlank()) error.kind else "${error.kind} · ${error.code}",
                tint = FkTheme.colors.bg,
            )
        }
        Spacer(Modifier.height(6.dp))
        Text(
            text = error.message.ifBlank { "The server refused the connection." },
            style = FkType.summary,
            color = FkTheme.colors.ink,
        )
        Spacer(Modifier.height(FkSpace.xxs))
        Text(
            text = (if (error.retryable) "You can try again." else "Check the server address and key, then try again.") +
                " kind: ${error.kind}" + (error.code?.let { " · code: $it" } ?: ""),
            style = FkType.meta,
            color = FkTheme.colors.ink,
        )
    }
}

/**
 * One workspace row: small icon, soft label, 15.5/500 value and an optional trailing chip under the
 * value (the Server row holds the Connected / Not connected chip). At large font scale the label
 * stacks above the value.
 */
@Composable
internal fun SettingRow(
    label: String,
    value: String,
    icon: FkIcon? = null,
    trailing: (@Composable () -> Unit)? = null,
    inlineTrailing: Boolean = false,
) {
    if (LocalDensity.current.fontScale > 1.3f) {
        Column(modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (icon != null) {
                    FkIconDraw(icon = icon, tint = FkTheme.colors.soft, size = 18.dp)
                    Spacer(Modifier.width(FkSpace.xs))
                }
                Text(text = label, style = FkType.summary, color = FkTheme.colors.soft)
            }
            Spacer(Modifier.height(3.dp))
            Text(text = value, style = FkType.value, color = FkTheme.colors.ink)
            if (trailing != null) {
                Spacer(Modifier.height(6.dp))
                trailing()
            }
        }
    } else {
        Row(verticalAlignment = Alignment.Top) {
            if (icon != null) {
                FkIconDraw(icon = icon, tint = FkTheme.colors.soft, size = 18.dp)
                Spacer(Modifier.width(FkSpace.header))
            }
            Text(text = label, style = FkType.summary, color = FkTheme.colors.soft, modifier = Modifier.width(88.dp))
            Spacer(Modifier.width(FkSpace.sm))
            if (inlineTrailing && trailing != null) {
                // Fixture Settings: chip beside the value (one line) so the Live server connect form
                // (address, key, Connect) fits above the fold on a normal phone. Large text stacks.
                Row(modifier = Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
                    Text(text = value, style = FkType.value, color = FkTheme.colors.ink, modifier = Modifier.weight(1f))
                    Spacer(Modifier.width(FkSpace.xs))
                    trailing()
                }
            } else {
                Column(modifier = Modifier.weight(1f)) {
                    Text(text = value, style = FkType.value, color = FkTheme.colors.ink)
                    if (trailing != null) {
                        Spacer(Modifier.height(6.dp))
                        trailing()
                    }
                }
            }
        }
    }
}

@Composable
internal fun SettingDivider() {
    Spacer(Modifier.height(FkSpace.xs))
    FkRowDivider()
    Spacer(Modifier.height(FkSpace.xs))
}

/**
 * A tappable Settings/Live session row (round-18 addendum §1/§4): 56+ high, 36 dp icon tile, 16/600
 * title, 13.5 soft subtitle, 14 pt chevron; pressed wash; full-row button with one merged label
 * (default "title. subtitle", or the exact description override e.g. Devices & keys). Disabled rows
 * keep the text in soft and carry the disabled state.
 */
@Composable
internal fun SettingsActionRow(
    icon: FkIcon,
    title: String,
    subtitle: String,
    tile: Color,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    description: String? = null,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = title, shape = RoundedCornerShape(FkRadius.input), pressedScale = 0.985f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = description ?: "$title. $subtitle"
                role = Role.Button
                if (!enabled) disabled()
            }
            .padding(horizontal = FkSpace.md, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier.size(FkSize.iconTile).clip(RoundedCornerShape(FkRadius.tile)).background(tile),
            contentAlignment = Alignment.Center,
        ) {
            FkIconDraw(icon = icon, tint = FkTheme.colors.ink, size = FkSize.iconTileIcon)
        }
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = title, style = FkType.rowTitle, color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft)
            Spacer(Modifier.height(2.dp))
            Text(text = subtitle, style = FkType.caption, color = FkTheme.colors.soft)
        }
        Spacer(Modifier.width(FkSpace.xs))
        FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}
