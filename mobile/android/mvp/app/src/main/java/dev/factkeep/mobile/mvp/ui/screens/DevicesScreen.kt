package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.DeviceKeyItem
import dev.factkeep.mobile.mvp.model.DevicesState
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkConfirmDialog
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkSmallDangerButton
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/** The note under This device: signing out is local; the server refuses ending the session key itself. */
const val DEVICE_YOURS_NOTE: String =
    "Signing out forgets this key on this device. The server does not end the key you are signed in with — end it from another key that may manage."

const val OTHER_KEYS_EMPTY: String = "No other keys."
const val THIS_DEVICE_CHIP: String = "This device"
const val ENDED_CHIP: String = "Ended"
const val END_KEY_BODY: String = "That key will stop working."
const val END_KEY_CONFIRM: String = "End key"
const val SIGN_OUT_DEVICE_TITLE: String = "Sign out on this device?"
const val SIGN_OUT_DEVICE_BODY: String = "This device forgets its key and returns to the demo. The key stays valid on the server."
const val SIGN_OUT_DEVICE_CONFIRM: String = "Sign out"
const val DEVICES_EMPTY_TITLE: String = "No devices here."
const val DEVICES_EMPTY_BODY: String = "Go back to Settings and choose Devices & keys."
const val SIGN_OUT_DEVICE_BUTTON: String = "Sign out on this device"

/** The count caption: "No keys" / "1 key" / "N keys". */
internal fun devicesCountText(count: Int): String = when (count) {
    0 -> "No keys"
    1 -> "1 key"
    else -> count.toString() + " keys"
}

/** The other-keys section heading with its count. */
internal fun otherKeysHeading(count: Int): String = "Other keys (" + count.toString() + ")"

/** The confirm title for ending another key: End "writer"'s key? (curly quotes as elsewhere). */
internal fun endKeyConfirmTitle(name: String): String = "End “" + name + "”'s key?"

/** The per-key accessible name of the End button (round-18 addendum §5/§6): End writer's key. */
internal fun endKeyButtonLabel(name: String): String = "End " + name + "'s key"

/** The key this session uses: the row flagged you, else the one whose id is yours. */
internal fun youDeviceKey(devices: DevicesState): DeviceKeyItem? =
    devices.keys.firstOrNull { it.you } ?: devices.keys.firstOrNull { it.id == devices.yours }

/** Every key that is not this session's (so End is only ever offered on other keys). */
internal fun otherDeviceKeys(devices: DevicesState): List<DeviceKeyItem> =
    devices.keys.filterNot { it.you || it.id == devices.yours }

/** Meta line for a key: made ... / ends ... / ended ... (empty parts omitted). */
internal fun deviceMeta(key: DeviceKeyItem): String {
    val parts = ArrayList<String>(3)
    if (key.made.isNotBlank()) parts.add("made " + key.made)
    if (key.ends.isNotBlank()) parts.add("ends " + key.ends)
    if (key.ended.isNotBlank()) parts.add("ended " + key.ended)
    return parts.joinToString(" · ")
}

/** Screen-reader label for a key row, e.g. Ana. manage. This device. Key c484cccd. made 5 min ago. */
internal fun deviceRowLabel(key: DeviceKeyItem): String {
    val parts = ArrayList<String>(5)
    if (key.name.isNotBlank()) parts.add(key.name)
    if (key.role.isNotBlank()) parts.add(key.role)
    if (key.you) {
        parts.add(THIS_DEVICE_CHIP)
        if (key.id.isNotBlank()) parts.add("Key " + key.id)
    }
    val meta = deviceMeta(key)
    if (meta.isNotBlank()) parts.add(meta)
    return if (parts.isEmpty()) "Key." else parts.joinToString(". ") + "."
}

/**
 * Devices (screen "devices", live only) per round-18 addendum §5: top bar Back + Devices + Reload
 * (no Live chip), a quiet "N keys" caption, a This device card (teal lock tile 40, name 17/600,
 * This device chip in sel, role, monospaced Key pill + made meta, the helper sentence with a small
 * lock icon, hairline, quiet Sign out on this device row with icon + chevron), then Other keys (N)
 * as individual cards (grey tile 36 with key/lock icon, name, role, Key pill + made/ended meta;
 * active → small red-tint End button 38 high radius 10 inside a 44 touch target exposing the
 * per-key label End {name}'s key and Button role on the clickable button itself; ended → Ended chip,
 * no button, soft name/meta). No other keys. sits in a quiet card. The row accessibility label stays
 * the merged deviceRowLabel; the End button is a separate labelled node. The server refuses ending
 * the key you are signed in with, so no Revoke button is offered for This device.
 */
@Composable
fun DevicesScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val devices = state.devices
    var confirmSignOut by remember { mutableStateOf(false) }
    var endTarget by remember { mutableStateOf<DeviceKeyItem?>(null) }
    var busyVerb by remember { mutableStateOf("Opening…") }
    LaunchedEffect(busy) {
        if (!busy) busyVerb = "Opening…"
    }
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Devices",
            onBack = { onEvent(AppEvent.Back) },
            onReload = {
                busyVerb = "Opening…"
                onEvent(AppEvent.OpenDevices)
            },
        )
        if (devices == null) {
            FkEmptyState(
                icon = FkIcon.Agents,
                title = DEVICES_EMPTY_TITLE,
                body = DEVICES_EMPTY_BODY,
            )
        } else {
            val you = youDeviceKey(devices)
            val others = otherDeviceKeys(devices)
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = 26.dp),
            ) {
                Spacer(Modifier.height(FkSpace.xs))
                Text(text = devicesCountText(devices.keys.size), style = FkType.caption, color = FkTheme.colors.soft)
                if (busy) {
                    Spacer(Modifier.height(FkSpace.xxs))
                    Text(
                        text = busyVerb,
                        style = FkType.meta,
                        color = FkTheme.colors.soft,
                        modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                    )
                }

                // 1) This device
                Spacer(Modifier.height(FkSpace.sm))
                FkSectionHeading(text = "This device")
                Spacer(Modifier.height(FkSpace.header))
                if (you == null) {
                    FkCard {
                        Text(text = "This device's key isn't listed.", style = FkType.body, color = FkTheme.colors.soft)
                    }
                } else {
                    ThisDeviceCard(
                        key = you,
                        busy = busy,
                        onSignOut = { if (!busy) confirmSignOut = true },
                    )
                }

                // 2) Other keys
                Spacer(Modifier.height(FkSpace.section))
                FkSectionHeading(text = otherKeysHeading(others.size))
                Spacer(Modifier.height(FkSpace.header))
                if (others.isEmpty()) {
                    FkCard {
                        Text(text = OTHER_KEYS_EMPTY, style = FkType.body, color = FkTheme.colors.soft)
                    }
                } else {
                    others.forEachIndexed { index, key ->
                        if (index > 0) Spacer(Modifier.height(FkSpace.card))
                        OtherKeyCard(
                            key = key,
                            ending = busy && busyVerb == "Ending…",
                            busy = busy,
                            onEnd = { if (!busy) endTarget = key },
                        )
                    }
                }
            }

            if (confirmSignOut) {
                FkConfirmDialog(
                    title = SIGN_OUT_DEVICE_TITLE,
                    body = SIGN_OUT_DEVICE_BODY,
                    confirmLabel = SIGN_OUT_DEVICE_CONFIRM,
                    confirmIcon = FkIcon.Logout,
                    onConfirm = {
                        confirmSignOut = false
                        busyVerb = "Signing out…"
                        onEvent(AppEvent.SignOut)
                    },
                    onDismiss = { confirmSignOut = false },
                )
            }
            endTarget?.let { key ->
                FkConfirmDialog(
                    title = endKeyConfirmTitle(key.name),
                    body = END_KEY_BODY,
                    confirmLabel = END_KEY_CONFIRM,
                    confirmIcon = FkIcon.Close,
                    onConfirm = {
                        endTarget = null
                        busyVerb = "Ending…"
                        onEvent(AppEvent.EndKey(key.id))
                    },
                    onDismiss = { endTarget = null },
                )
            }
        }
    }
}

/** Monospaced Key pill: ink mono 12.5 on grey, radius 6, 2x6 padding (addendum §5). */
@Composable
private fun KeyPill(text: String, modifier: Modifier = Modifier) {
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(FkRadius.keyPill))
            .background(FkTheme.colors.grey)
            .padding(horizontal = 6.dp, vertical = 2.dp),
    ) {
        Text(text = text, style = FkType.keyMono, color = FkTheme.colors.ink)
    }
}

/**
 * This device card: teal lock tile 40 radius 12, name 17/600 + This device chip (sel) + role 13.5,
 * Key pill + made meta, the helper sentence with a small lock icon, hairline, and a full-width quiet
 * Sign out on this device row (46 high, icon + 15/600 label + chevron; one labelled button).
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ThisDeviceCard(key: DeviceKeyItem, busy: Boolean, onSignOut: () -> Unit) {
    val wide = LocalDensity.current.fontScale > 1.3f
    FkCard(contentPadding = PaddingValues(0.dp)) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = FkSpace.md, vertical = 14.dp)
                .semantics(mergeDescendants = true) { contentDescription = deviceRowLabel(key) },
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(FkSize.deviceTile)
                        .clip(RoundedCornerShape(FkRadius.deviceTile))
                        .background(FkTheme.colors.teal),
                    contentAlignment = Alignment.Center,
                ) {
                    FkIconDraw(icon = FkIcon.Lock, tint = FkTheme.colors.ink, size = FkSize.deviceTileIcon)
                }
                Spacer(Modifier.width(FkSpace.sm))
                Column(modifier = Modifier.weight(1f)) {
                    // Name + This device chip + role on one line while it fits (Swift parity); at 200%
                    // the FlowRow wraps the role/chip onto the next line instead of clipping.
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(0.dp),
                        itemVerticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(text = key.name, style = FkType.deviceName, color = FkTheme.colors.ink)
                        FkChip(text = THIS_DEVICE_CHIP, tint = FkTheme.colors.sel)
                        if (key.role.isNotBlank()) {
                            Text(text = key.role, style = FkType.caption, color = FkTheme.colors.soft)
                        }
                    }
                }
            }
            Spacer(Modifier.height(FkSpace.header))
            val meta = deviceMeta(key)
            if (wide) {
                Column {
                    if (key.id.isNotBlank()) KeyPill(text = "Key " + key.id)
                    if (meta.isNotBlank()) {
                        Spacer(Modifier.height(FkSpace.xxs))
                        Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
                    }
                }
            } else {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (key.id.isNotBlank()) KeyPill(text = "Key " + key.id)
                    if (key.id.isNotBlank() && meta.isNotBlank()) Spacer(Modifier.width(FkSpace.xs))
                    if (meta.isNotBlank()) Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
                }
            }
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = FkSpace.md),
            verticalAlignment = Alignment.Top,
        ) {
            FkIconDraw(icon = FkIcon.Lock, tint = FkTheme.colors.soft, size = 14.dp)
            Spacer(Modifier.width(6.dp))
            Text(text = DEVICE_YOURS_NOTE, style = FkType.helper, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
        }
        Spacer(Modifier.height(FkSpace.sm))
        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        SignOutOnDeviceRow(onClick = onSignOut, enabled = !busy)
    }
}

/** Quiet full-width row button (46 high, icon + 15/600 label + chevron, pressed wash, no border box). */
@Composable
private fun SignOutOnDeviceRow(onClick: () -> Unit, enabled: Boolean, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(FkRadius.input)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 46.dp)
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = SIGN_OUT_DEVICE_BUTTON, shape = shape, pressedScale = 0.985f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = SIGN_OUT_DEVICE_BUTTON
                role = Role.Button
                if (!enabled) disabled()
            }
            .padding(horizontal = FkSpace.md, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        FkIconDraw(icon = FkIcon.Logout, tint = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft, size = 18.dp)
        Spacer(Modifier.width(FkSpace.header))
        Text(
            text = SIGN_OUT_DEVICE_BUTTON,
            style = FkType.quiet,
            color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft,
            modifier = Modifier.weight(1f),
        )
        FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}

/**
 * Another key as its own card: grey tile 36 with a key/lock icon, name, role, Key pill + made/ended
 * meta; active → small danger End button (per-key label End {name}'s key, Button role) in the
 * trailing slot; ended → Ended chip, no button, soft name/meta (addendum §5).
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun OtherKeyCard(key: DeviceKeyItem, ending: Boolean, busy: Boolean, onEnd: () -> Unit) {
    val ended = key.ended.isNotBlank()
    val wide = LocalDensity.current.fontScale > 1.3f
    FkCard {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier
                    .size(FkSize.iconTile)
                    .clip(RoundedCornerShape(FkRadius.tile))
                    .background(FkTheme.colors.grey),
                contentAlignment = Alignment.Center,
            ) {
                FkIconDraw(icon = FkIcon.Key, tint = FkTheme.colors.soft, size = FkSize.iconTileIcon)
            }
            Spacer(Modifier.width(FkSpace.header))
            Column(
                modifier = Modifier
                    .weight(1f)
                    .semantics(mergeDescendants = true) { contentDescription = deviceRowLabel(key) },
            ) {
                // Name + Ended chip + role on one line while it fits (Swift parity); wraps naturally
                // at 200% font scale.
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(0.dp),
                    itemVerticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = key.name,
                        style = FkType.rowTitle,
                        color = if (ended) FkTheme.colors.soft else FkTheme.colors.ink,
                    )
                    if (ended) FkChip(text = ENDED_CHIP, tint = FkTheme.colors.grey)
                    if (key.role.isNotBlank()) {
                        Text(text = key.role, style = FkType.caption, color = FkTheme.colors.soft)
                    }
                }
                Spacer(Modifier.height(6.dp))
                val meta = deviceMeta(key)
                if (wide) {
                    Column {
                        if (key.id.isNotBlank()) KeyPill(text = "Key " + key.id)
                        if (meta.isNotBlank()) {
                            Spacer(Modifier.height(FkSpace.xxs))
                            Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
                        }
                    }
                } else {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        if (key.id.isNotBlank()) KeyPill(text = "Key " + key.id)
                        if (key.id.isNotBlank() && meta.isNotBlank()) Spacer(Modifier.width(FkSpace.xs))
                        if (meta.isNotBlank()) Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
                    }
                }
            }
            if (key.active) {
                Spacer(Modifier.width(FkSpace.xs))
                FkSmallDangerButton(
                    text = if (ending) "Ending…" else "End",
                    onClick = onEnd,
                    enabled = !busy,
                    description = endKeyButtonLabel(key.name),
                )
            }
        }
    }
}
