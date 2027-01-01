package dev.factkeep.mobile.mvp.ui.tree

import android.util.Log
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkCountChip
import dev.factkeep.mobile.mvp.ui.components.FkDangerButton
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkIconButton
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkQuietButton
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSecondaryButton
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkSmallDangerButton
import dev.factkeep.mobile.mvp.ui.components.FkToolPill
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.components.fkSelectable
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

private const val TAG = "FactkeepUiTree"

/**
 * Renders a Rust UiTree (Today and Devices in phase 2a) with the real design-system kit so it
 * visually matches the legacy screens. The renderer is stateless: every visible string, chip,
 * tile, chevron, label and action comes from the tree; a tap calls [onAction] with the tree's
 * action. Overlays (dialog/toast) are ignored here: native dialogs and the shell toast remain
 * shell-owned. The tree banner is rendered above the top bar (closest look to the legacy banner).
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun UiTreeScreen(
    tree: UiTree,
    busy: Boolean,
    onAction: (UiAction) -> Unit,
    modifier: Modifier = Modifier,
) {
    LaunchedEffect(tree.topbar.actions) {
        if (tree.topbar.actions.isNotEmpty()) {
            Log.w(TAG, "topbar actions not rendered in P2a: " + tree.topbar.actions.joinToString(",") { it.id })
        }
    }
    Column(modifier = modifier.fillMaxSize()) {
        tree.banner?.let { TreeBanner(banner = it, busy = busy, onAction = onAction) }
        val back = tree.topbar.back
        FkTopBar(
            title = tree.topbar.title,
            onBack = back?.let { b ->
                {
                    val action = b.action
                    if (action != null) onAction(action) else onAction(UiAction("back"))
                }
            },
            markHeading = back != null,
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState()),
        ) {
            if (tree.tools.isNotEmpty()) {
                Spacer(Modifier.height(6.dp))
                TreeTools(tools = tree.tools, onAction = onAction)
                Spacer(Modifier.height(FkSpace.header))
            } else if (back == null) {
                Spacer(Modifier.height(FkSpace.xs))
            }
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = 26.dp),
            ) {
                TreeBodyNodes(nodes = tree.body, busy = busy, onAction = onAction)
            }
        }
    }
}

/** Tree banner: the shell's banner look driven by the tree banner (kind, text, optional retry action). */
@Composable
private fun TreeBanner(banner: UiBannerData, busy: Boolean, onAction: (UiAction) -> Unit) {
    val background = when (banner.kind) {
        "warn" -> FkTheme.colors.yellow
        "error" -> FkTheme.colors.red
        else -> FkTheme.colors.side
    }
    val icon = if (banner.kind == "error") FkIcon.Warning else FkIcon.Info
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = FkSpace.screen, end = FkSpace.screen, top = 6.dp, bottom = 6.dp)
            .clip(RoundedCornerShape(FkRadius.card))
            .background(background)
            .padding(horizontal = 14.dp, vertical = 10.dp)
            .semantics { liveRegion = LiveRegionMode.Polite },
    ) {
        Row(verticalAlignment = Alignment.Top) {
            FkIconDraw(icon = icon, tint = FkTheme.colors.ink, size = 15.dp)
            Spacer(Modifier.width(8.dp))
            Text(text = banner.text, style = FkType.meta, color = FkTheme.colors.ink, modifier = Modifier.weight(1f))
        }
        val action = banner.action
        if (action != null) {
            Spacer(Modifier.height(6.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Spacer(Modifier.weight(1f))
                FkSecondaryButton(
                    text = if (busy) "Retrying\u2026" else "Retry",
                    onClick = { onAction(action) },
                    enabled = !busy,
                )
            }
        }
    }
}

/** Tool pills from the tree, using the legacy Today pill look (36 high in a 44 target, side fill, line). */
@Composable
private fun TreeTools(tools: List<UiToolData>, onAction: (UiAction) -> Unit) {
    LazyRow(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(horizontal = FkSpace.screen),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(tools, key = { it.id.ifBlank { it.label } }) { tool ->
            FkToolPill(
                label = tool.label,
                icon = treeIcon(tool.icon),
                enabled = tool.enabled && tool.action != null,
                onClick = { tool.action?.let { onAction(it) } },
            )
        }
    }
}

/** Outer body: nodes in order with the same rhythm as the legacy Today/Devices columns. */
@Composable
private fun TreeBodyNodes(nodes: List<UiNode>, busy: Boolean, onAction: (UiAction) -> Unit) {
    nodes.forEachIndexed { index, node ->
        val spacing = topSpacing(nodes.getOrNull(index - 1), node, index)
        if (spacing != null) Spacer(Modifier.height(spacing))
        TreeBodyNode(node = node, busy = busy, onAction = onAction)
    }
}

/** Spacing before an outer body node, derived from the node kinds/roles (keeps legacy geometry). */
private fun topSpacing(prev: UiNode?, node: UiNode, index: Int): Dp? {
    if (index == 0) {
        return when {
            node.kind == "text" && node.role == "caption" -> FkSpace.xs
            node.kind == "text" -> FkSpace.xs
            else -> null
        }
    }
    return when {
        node.kind == "section" -> if (prev?.kind == "text" && prev.role == "caption") FkSpace.sm else FkSpace.section
        node.kind == "dayStrip" -> 24.dp
        node.kind == "text" && prev?.kind == "heading" -> FkSpace.xxs
        node.kind == "row" && prev?.kind == "section" -> FkSpace.sm
        node.kind == "row" -> 6.dp
        node.kind == "heading" -> FkSpace.section
        node.kind == "text" -> FkSpace.xxs
        node.kind == "card" -> FkSpace.sm
        node.kind == "divider" -> null
        else -> FkSpace.xs
    }
}

@Composable
private fun TreeBodyNode(node: UiNode, busy: Boolean, onAction: (UiAction) -> Unit) {
    when (node.kind) {
        "section" -> TreeSection(node, busy, onAction)
        "card" -> TreeCard(node, busy, onAction)
        "heading" -> TreeHeading(node)
        "text" -> TreeText(node)
        "dayStrip" -> TreeDayStrip(node, onAction)
        "row" -> TreeRow(node, onAction)
        "divider" -> FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        "keyPill" -> TreeKeyPill(node)
        "chip" -> FkChip(
            text = node.text ?: node.label ?: "",
            tint = toneColor(node.tone),
            icon = node.icon?.let { treeIcon(it) },
        )
        "button" -> TreeButton(node, onAction)
        "iconButton" -> TreeIconButton(node, onAction)
        "emptyState" -> TreeEmptyState(node, onAction)
        "propertyList" -> TreePropertyList(node)
        "statGrid" -> TreeStatGrid(node)
        else -> Log.w(TAG, "ignored node kind: " + node.kind + " (" + node.id + ")")
    }
}

@Composable
private fun TreeSection(node: UiNode, busy: Boolean, onAction: (UiAction) -> Unit) {
    node.action?.let { Log.w(TAG, "section action not rendered in P2a: " + it.id) }
    FkSectionHeading(
        text = node.title ?: "",
        trailing = node.count?.let { count -> { FkCountChip(text = count.toString()) } },
    )
    if (node.body.isNotEmpty()) {
        Spacer(Modifier.height(FkSpace.header))
        node.body.forEachIndexed { index, child ->
            if (index > 0) Spacer(Modifier.height(FkSpace.card))
            TreeBodyNode(node = child, busy = busy, onAction = onAction)
        }
    }
}

/** Card: device cards and key cards compose their children like the legacy Devices cards. */
@Composable
private fun TreeCard(node: UiNode, busy: Boolean, onAction: (UiAction) -> Unit) {
    val first = node.body.firstOrNull()
    when {
        first != null && first.kind == "row" && first.rowKind == "device" -> DeviceCard(node, busy, onAction)
        first != null && first.kind == "row" && first.rowKind == "key" -> KeyCard(node, onAction)
        node.body.isNotEmpty() && node.body.all { it.kind == "text" } -> FkCard {
            node.body.forEachIndexed { index, child ->
                if (index > 0) Spacer(Modifier.height(6.dp))
                TreeText(child)
            }
        }
        else -> FkCard(contentPadding = PaddingValues(0.dp)) {
            node.body.forEach { child ->
                if (child.kind == "text") {
                    // Legacy parity: empty-state copy inside a full-bleed card (e.g. the live "Your day"
                    // card that also holds the All tasks row) carries 16 dp padding, like TodayScreen.
                    Column(modifier = Modifier.fillMaxWidth().padding(16.dp)) { TreeText(child) }
                } else {
                    TreeBodyNode(node = child, busy = busy, onAction = onAction)
                }
            }
        }
    }
}

/**
 * This-device card: row (lock tile 40, name + chip + role) -> Key pill + meta inline -> helper with
 * a lock icon -> hairline -> quiet sign-out row. Mirrors the legacy ThisDeviceCard order.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DeviceCard(node: UiNode, busy: Boolean, onAction: (UiAction) -> Unit) {
    val first = node.body.firstOrNull() ?: return
    val rest = node.body.drop(1)
    val keyPill = rest.firstOrNull { it.kind == "keyPill" }
    val meta = rest.firstOrNull { it.kind == "text" && it.role == "meta" }
    val helper = rest.firstOrNull { it.kind == "text" && it.role == "helper" }
    val wide = LocalDensity.current.fontScale > 1.3f
    FkCard(contentPadding = PaddingValues(0.dp)) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = FkSpace.md, vertical = 14.dp)
                .semantics(mergeDescendants = true) { contentDescription = first.a11y?.label ?: first.title.orEmpty() },
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                TreeTile(
                    icon = first.icon,
                    tint = toneColor(first.tone ?: "teal"),
                    size = FkSize.deviceTile,
                    iconSize = FkSize.deviceTileIcon,
                    shapeRadius = FkRadius.deviceTile,
                )
                Spacer(Modifier.width(FkSpace.sm))
                Column(modifier = Modifier.weight(1f)) {
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(0.dp),
                        itemVerticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(text = first.title.orEmpty(), style = FkType.deviceName, color = FkTheme.colors.ink)
                        // Legacy parity: the "This device" chip is drawn in the selection tint (sel) by
                        // the legacy card, while the golden chip tone says teal; keep the legacy look.
                        first.chips.forEach { chip ->
                            if (chip.text == "This device") {
                                FkChip(text = chip.text, tint = FkTheme.colors.sel, icon = chip.icon?.let { treeIcon(it) })
                            } else {
                                TreeChip(chip)
                            }
                        }
                        if (!first.summary.isNullOrBlank()) {
                            Text(text = first.summary.orEmpty(), style = FkType.caption, color = FkTheme.colors.soft)
                        }
                    }
                }
            }
            Spacer(Modifier.height(FkSpace.header))
            val metaText = meta?.text
            if (wide) {
                Column {
                    keyPill?.let { TreeKeyPill(it) }
                    if (!metaText.isNullOrBlank()) {
                        if (keyPill != null) Spacer(Modifier.height(FkSpace.xxs))
                        Text(text = metaText, style = FkType.meta, color = FkTheme.colors.soft)
                    }
                }
            } else {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    keyPill?.let { TreeKeyPill(it) }
                    if (keyPill != null && !metaText.isNullOrBlank()) Spacer(Modifier.width(FkSpace.xs))
                    if (!metaText.isNullOrBlank()) Text(text = metaText, style = FkType.meta, color = FkTheme.colors.soft)
                }
            }
        }
        if (!helper?.text.isNullOrBlank()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = FkSpace.md),
                verticalAlignment = Alignment.Top,
            ) {
                FkIconDraw(icon = FkIcon.Lock, tint = FkTheme.colors.soft, size = 14.dp)
                Spacer(Modifier.width(6.dp))
                Text(
                    text = helper?.text.orEmpty(),
                    style = FkType.helper,
                    color = FkTheme.colors.soft,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        Spacer(Modifier.height(FkSpace.sm))
        rest.filter { it.kind == "divider" || it.kind == "row" || it.kind == "button" }.forEach { child ->
            TreeBodyNode(node = child, busy = busy, onAction = onAction)
        }
    }
}

/**
 * Other-key card: key tile 36, name + chips + role on one line (wraps at 200%), Key pill + meta,
 * and the tree's trailing End small-danger button (label from its a11y) when the tree carries one.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun KeyCard(node: UiNode, onAction: (UiAction) -> Unit) {
    val first = node.body.firstOrNull() ?: return
    val rest = node.body.drop(1)
    val keyPill = rest.firstOrNull { it.kind == "keyPill" }
    val meta = rest.firstOrNull { it.kind == "text" && it.role == "meta" }
    val wide = LocalDensity.current.fontScale > 1.3f
    val enabled = first.enabled
    FkCard {
        Row(verticalAlignment = Alignment.CenterVertically) {
            // Legacy parity: the other-key tile draws its key icon in the soft ink, not full ink.
            TreeTile(icon = first.icon, tint = toneColor(first.tone ?: "grey"), iconTint = FkTheme.colors.soft)
            Spacer(Modifier.width(FkSpace.header))
            Column(
                modifier = Modifier
                    .weight(1f)
                    .semantics(mergeDescendants = true) { contentDescription = first.a11y?.label ?: first.title.orEmpty() },
            ) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(0.dp),
                    itemVerticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = first.title.orEmpty(),
                        style = FkType.rowTitle,
                        color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft,
                    )
                    first.chips.forEach { chip -> TreeChip(chip) }
                    if (!first.summary.isNullOrBlank()) {
                        Text(text = first.summary.orEmpty(), style = FkType.caption, color = FkTheme.colors.soft)
                    }
                }
                Spacer(Modifier.height(6.dp))
                val metaText = meta?.text
                if (wide) {
                    Column {
                        keyPill?.let { TreeKeyPill(it) }
                        if (!metaText.isNullOrBlank()) {
                            if (keyPill != null) Spacer(Modifier.height(FkSpace.xxs))
                            Text(text = metaText, style = FkType.meta, color = FkTheme.colors.soft)
                        }
                    }
                } else {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        keyPill?.let { TreeKeyPill(it) }
                        if (keyPill != null && !metaText.isNullOrBlank()) Spacer(Modifier.width(FkSpace.xs))
                        if (!metaText.isNullOrBlank()) Text(text = metaText, style = FkType.meta, color = FkTheme.colors.soft)
                    }
                }
            }
            val button = first.trailing?.takeIf { it.kind == "button" }?.button
            if (button != null) {
                Spacer(Modifier.width(FkSpace.xs))
                FkSmallDangerButton(
                    text = button.title,
                    onClick = { button.action?.let { onAction(it) } },
                    enabled = button.enabled,
                    description = button.a11y?.label ?: button.title,
                    icon = button.icon?.let { treeIcon(it) },
                )
            }
        }
    }
}

@Composable
private fun TreeHeading(node: UiNode) {
    if (!node.icon.isNullOrBlank()) {
        val tint = if (node.icon == "sun") FkTheme.colors.yellow else FkTheme.colors.grey
        Box(
            modifier = Modifier
                .size(FkSize.heroTile)
                .clip(RoundedCornerShape(FkRadius.hero))
                .background(tint),
            contentAlignment = Alignment.Center,
        ) {
            FkIconDraw(icon = treeIcon(node.icon), tint = FkTheme.colors.ink, size = FkSize.heroIcon)
        }
        Spacer(Modifier.height(FkSpace.md))
    }
    Text(
        text = node.text ?: node.title.orEmpty(),
        style = if (node.role == "title") FkType.detailTitle else FkType.greeting,
        color = FkTheme.colors.ink,
        modifier = Modifier.semantics { heading() },
    )
}

/** Text roles mapped to the legacy typography and tones; footnote stays soft like the legacy footnote. */
@Composable
private fun TreeText(node: UiNode) {
    val role = node.role ?: ""
    val style = when (role) {
        "date" -> FkType.date
        "caption" -> FkType.caption
        "meta" -> FkType.meta
        "helper" -> FkType.helper
        "summary" -> FkType.body
        "body" -> FkType.body
        "footnote" -> FkType.meta
        "error" -> FkType.body
        "notice" -> FkType.body
        "value" -> FkType.value
        "label" -> FkType.label
        "title" -> FkType.rowTitle
        else -> FkType.body
    }
    val tone = node.tone
    val color = when {
        role == "footnote" -> FkTheme.colors.soft
        tone == null || tone == "ink" -> FkTheme.colors.ink
        tone == "soft" -> FkTheme.colors.soft
        tone == "act" -> FkTheme.colors.act
        else -> toneColor(tone)
    }
    Text(text = node.text.orEmpty(), style = style, color = color)
}

/** Day strip: scrollable single-select group of 44x50 cells; selection colours and semantics match legacy. */
@Composable
private fun TreeDayStrip(node: UiNode, onAction: (UiAction) -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState())
            .selectableGroup()
            .semantics { contentDescription = node.label ?: "Days" },
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        node.days.forEach { day ->
            val isSelected = day.selected
            val fill = if (isSelected) FkTheme.colors.sel else Color.Transparent
            val numberColor = if (isSelected) FkTheme.colors.act else FkTheme.colors.ink
            val weekdayColor = if (isSelected) FkTheme.colors.ink else FkTheme.colors.soft
            Column(
                modifier = Modifier
                    .widthIn(min = FkSize.dayCellWidth)
                    .heightIn(min = FkSize.dayCellHeight)
                    .fkSelectable(
                        selected = isSelected,
                        onClick = { day.action?.let { onAction(it) } },
                        role = Role.Button,
                        shape = RoundedCornerShape(FkRadius.hero),
                        pressedScale = 0.96f,
                    )
                    .background(fill)
                    .clearAndSetSemantics {
                        contentDescription = day.a11y?.label ?: day.label
                        selected = isSelected
                        role = Role.Button
                        if (day.a11y?.disabled == true) disabled()
                    }
                    .padding(vertical = 7.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(text = day.weekday, style = FkType.weekday, color = weekdayColor)
                Spacer(Modifier.height(2.dp))
                Text(text = day.day, style = FkType.dayNumber, color = numberColor)
            }
        }
    }
}

@Composable
private fun TreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    when (node.rowKind) {
        "waiting" -> WaitingTreeRow(node, onAction)
        "task" -> TaskTreeRow(node, onAction)
        "news" -> NewsTreeRow(node, onAction)
        "info" -> InfoTreeRow(node, onAction)
        "settings" -> SettingsTreeRow(node, onAction)
        else -> GenericTreeRow(node, onAction)
    }
}

/** Waiting row: tile 36, title/summary, kind chip + who/when, then the yellow Waits chip + chevron. */
@Composable
private fun WaitingTreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    val status = node.chips.firstOrNull { it.text == "Waits" || it.tone == "yellow" }
    val inline = node.chips.filter { it !== status }
    val clickable = node.enabled && node.action != null
    val label = node.a11y?.label ?: node.title.orEmpty()
    val base = Modifier
        .fillMaxWidth()
        .heightIn(min = 56.dp)
        .then(
            if (clickable) {
                Modifier.fkClickable(
                    onClick = { node.action?.let { onAction(it) } },
                    onClickLabel = node.a11y?.hint ?: "Opens review",
                    shape = RoundedCornerShape(FkRadius.input),
                    pressedScale = 0.985f,
                )
            } else {
                Modifier
            },
        )
        .clearAndSetSemantics {
            contentDescription = label
            role = Role.Button
            if (!clickable) disabled()
        }
        .padding(horizontal = FkSpace.md, vertical = 14.dp)
    // Parity rule: the legacy WaitingRow tints an Agent-kind row teal (waitingTileTone(kind)); the
    // tree's row tone is icon-based (icon_tone), so a pencil-icon Agent row arrives as grey. The
    // tree's own "Agent" chip (teal) carries the kind, so use it to keep the legacy tile tint.
    val agentRow = node.chips.any { it.text == "Agent" && it.tone == "teal" }
    val tileTint = if (agentRow) FkTheme.colors.teal else toneColor(node.tone ?: "grey")
    Row(modifier = base, verticalAlignment = Alignment.CenterVertically) {
        TreeTile(icon = node.icon, tint = tileTint)
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = node.title.orEmpty(), style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (!node.summary.isNullOrBlank()) {
                Spacer(Modifier.height(3.dp))
                Text(text = node.summary.orEmpty(), style = FkType.summary, color = FkTheme.colors.soft)
            }
            Spacer(Modifier.height(6.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                inline.forEachIndexed { index, chip ->
                    if (index > 0) Spacer(Modifier.width(FkSpace.xs))
                    TreeChip(chip)
                }
                if (inline.isNotEmpty() && !node.meta.isNullOrBlank()) Spacer(Modifier.width(FkSpace.xs))
                if (!node.meta.isNullOrBlank()) {
                    Text(text = node.meta.orEmpty(), style = FkType.meta, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
                }
            }
        }
        Spacer(Modifier.width(FkSpace.xs))
        Row(verticalAlignment = Alignment.CenterVertically) {
            if (status != null) {
                TreeChip(status)
                Spacer(Modifier.width(FkSpace.xs))
            }
            if (node.trailing?.kind == "chevron") FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
        }
    }
}

/** Task row: tile, title + summary, the when label from the tree chips at the right, then the chevron. */
@Composable
private fun TaskTreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    val whenLabel = node.chips.joinToString(" ") { it.text }
    val clickable = node.enabled && node.action != null
    val label = node.a11y?.label ?: node.title.orEmpty()
    val base = Modifier
        .fillMaxWidth()
        .heightIn(min = 56.dp)
        .then(
            if (clickable) {
                Modifier.fkClickable(
                    onClick = { node.action?.let { onAction(it) } },
                    onClickLabel = node.a11y?.hint ?: "Opens page",
                    shape = RoundedCornerShape(FkRadius.input),
                    pressedScale = 0.985f,
                )
            } else {
                Modifier
            },
        )
        .clearAndSetSemantics {
            contentDescription = label
            if (clickable) role = Role.Button
            if (!clickable) disabled()
        }
        .padding(horizontal = FkSpace.md, vertical = 14.dp)
    Row(modifier = base, verticalAlignment = Alignment.CenterVertically) {
        TreeTile(icon = node.icon, tint = toneColor(node.tone ?: "grey"))
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = node.title.orEmpty(), style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (!node.summary.isNullOrBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(text = node.summary.orEmpty(), style = FkType.summary, color = FkTheme.colors.soft)
            }
        }
        if (whenLabel.isNotBlank()) {
            Spacer(Modifier.width(FkSpace.xs))
            Text(text = whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
        }
        if (node.trailing?.kind == "chevron") {
            Spacer(Modifier.width(FkSpace.xs))
            FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
        }
    }
}

/** News row: top-aligned tile/title/summary/meta with the 14 pt chevron centred on the first line. */
@Composable
private fun NewsTreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    val clickable = node.enabled && node.action != null
    val label = node.a11y?.label ?: node.title.orEmpty()
    val base = Modifier
        .fillMaxWidth()
        .heightIn(min = 56.dp)
        .then(
            if (clickable) {
                Modifier.fkClickable(
                    onClick = { node.action?.let { onAction(it) } },
                    onClickLabel = node.a11y?.hint ?: "Opens page",
                    shape = RoundedCornerShape(FkRadius.input),
                    pressedScale = 0.985f,
                )
            } else {
                Modifier
            },
        )
        .clearAndSetSemantics {
            contentDescription = label
            if (clickable) role = Role.Button
            if (!clickable) disabled()
        }
        .padding(horizontal = FkSpace.md, vertical = 14.dp)
    Row(modifier = base, verticalAlignment = Alignment.Top) {
        TreeTile(icon = node.icon, tint = toneColor(node.tone ?: "grey"))
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = node.title.orEmpty(), style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (!node.summary.isNullOrBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(text = node.summary.orEmpty(), style = FkType.summary, color = FkTheme.colors.soft)
            }
            if (!node.meta.isNullOrBlank()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = node.meta.orEmpty(), style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
        if (node.trailing?.kind == "chevron") {
            Spacer(Modifier.width(FkSpace.xs))
            Column(modifier = Modifier.padding(top = 4.dp)) {
                FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
            }
        }
    }
}

/** Info rows: the All-tasks action row when the tree gives an action, else the quiet footnote line. */
@Composable
private fun InfoTreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    val hasAction = node.enabled && node.action != null
    val isActionRow = hasAction || node.trailing != null
    if (!isActionRow) {
        Text(
            text = node.title ?: node.text.orEmpty(),
            style = FkType.meta,
            color = FkTheme.colors.soft,
        )
        return
    }
    val label = node.a11y?.label ?: node.title.orEmpty()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .then(
                if (hasAction) {
                    Modifier.fkClickable(
                        onClick = { node.action?.let { onAction(it) } },
                        onClickLabel = node.a11y?.hint ?: "Opens tasks",
                        shape = RoundedCornerShape(FkRadius.input),
                        pressedScale = 0.985f,
                    )
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = label
                role = Role.Button
                if (!hasAction) disabled()
            }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = node.title.orEmpty(), style = FkType.rowTitle, color = FkTheme.colors.ink, modifier = Modifier.weight(1f))
        if (node.trailing?.kind == "chevron") FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}

/** Settings row (the quiet sign-out row inside This device): icon 18, quiet label, chevron, 46 high. */
@Composable
private fun SettingsTreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    val clickable = node.enabled && node.action != null
    val shape = RoundedCornerShape(FkRadius.input)
    val label = node.a11y?.label ?: node.title.orEmpty()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 46.dp)
            .then(
                if (clickable) {
                    Modifier.fkClickable(
                        onClick = { node.action?.let { onAction(it) } },
                        onClickLabel = node.a11y?.hint ?: label,
                        shape = shape,
                        pressedScale = 0.985f,
                    )
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = label
                role = Role.Button
                if (!clickable) disabled()
            }
            .padding(horizontal = FkSpace.md, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        FkIconDraw(icon = treeIcon(node.icon ?: "signOut"), tint = if (clickable) FkTheme.colors.ink else FkTheme.colors.soft, size = 18.dp)
        Spacer(Modifier.width(FkSpace.header))
        Text(
            text = node.title.orEmpty(),
            style = FkType.quiet,
            color = if (clickable) FkTheme.colors.ink else FkTheme.colors.soft,
            modifier = Modifier.weight(1f),
        )
        if (node.trailing?.kind == "chevron") FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}

/** Fallback for a row kind the P2a renderer does not specialise (device/key rows outside their card). */
@Composable
private fun GenericTreeRow(node: UiNode, onAction: (UiAction) -> Unit) {
    val clickable = node.enabled && node.action != null
    val label = node.a11y?.label ?: node.title.orEmpty()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .then(
                if (clickable) {
                    Modifier.fkClickable(
                        onClick = { node.action?.let { onAction(it) } },
                        onClickLabel = node.a11y?.hint,
                        shape = RoundedCornerShape(FkRadius.input),
                        pressedScale = 0.985f,
                    )
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = label
                if (clickable) role = Role.Button
                if (!clickable) disabled()
            }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TreeTile(icon = node.icon, tint = toneColor(node.tone ?: "grey"))
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = node.title.orEmpty(),
                style = if (node.rowKind == "device") FkType.deviceName else FkType.rowTitle,
                color = if (node.enabled) FkTheme.colors.ink else FkTheme.colors.soft,
            )
            if (!node.summary.isNullOrBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(text = node.summary.orEmpty(), style = FkType.caption, color = FkTheme.colors.soft)
            }
            if (!node.meta.isNullOrBlank()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = node.meta.orEmpty(), style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
        if (node.trailing?.kind == "chevron") FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}

/** Monospaced Key pill (ink mono 12.5 on the tile grey, radius 6, 2x6 padding) like legacy Devices. */
@Composable
private fun TreeKeyPill(node: UiNode) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(FkRadius.keyPill))
            .background(toneColor(node.tone ?: "grey"))
            .padding(horizontal = 6.dp, vertical = 2.dp),
    ) {
        Text(
            text = node.text ?: node.value ?: "",
            style = FkType.keyMono,
            color = FkTheme.colors.ink,
        )
    }
}

@Composable
private fun TreeChip(chip: UiChipData) {
    FkChip(
        text = chip.text,
        tint = toneColor(chip.tone),
        icon = chip.icon?.let { treeIcon(it) },
    )
}

@Composable
private fun TreeTile(
    icon: String?,
    tint: Color,
    size: Dp = FkSize.iconTile,
    iconSize: Dp = FkSize.iconTileIcon,
    shapeRadius: Dp = FkRadius.tile,
    iconTint: Color = FkTheme.colors.ink,
) {
    Box(
        modifier = Modifier
            .size(size)
            .clip(RoundedCornerShape(shapeRadius))
            .background(tint),
        contentAlignment = Alignment.Center,
    ) {
        FkIconDraw(icon = treeIcon(icon), tint = iconTint, size = iconSize)
    }
}

@Composable
private fun TreeButton(node: UiNode, onAction: (UiAction) -> Unit) {
    val title = node.title ?: node.text.orEmpty()
    val enabled = node.enabled && !node.busy
    val icon = node.icon?.let { treeIcon(it) }
    val onClick: () -> Unit = { node.action?.let { onAction(it) } }
    when (node.variant ?: "secondary") {
        "primary" -> FkPrimaryButton(text = title, onClick = onClick, enabled = enabled, icon = icon)
        "danger" -> FkDangerButton(text = title, onClick = onClick, enabled = enabled, icon = icon)
        "quiet" -> FkQuietButton(text = title, onClick = onClick, enabled = enabled)
        "smallDanger" -> FkSmallDangerButton(
            text = title,
            onClick = onClick,
            enabled = enabled,
            description = node.a11y?.label ?: title,
            icon = icon,
        )
        "link" -> FkQuietButton(text = title, onClick = onClick, enabled = enabled)
        else -> FkSecondaryButton(text = title, onClick = onClick, enabled = enabled, icon = icon)
    }
}

@Composable
private fun TreeIconButton(node: UiNode, onAction: (UiAction) -> Unit) {
    FkIconButton(
        icon = treeIcon(node.icon),
        label = node.a11y?.label ?: node.label ?: "Button",
        onClick = { node.action?.let { onAction(it) } },
        tint = if (node.enabled) FkTheme.colors.ink else FkTheme.colors.soft,
    )
}

@Composable
private fun TreeEmptyState(node: UiNode, onAction: (UiAction) -> Unit) {
    FkEmptyState(
        icon = treeIcon(node.icon ?: "agents"),
        title = node.title ?: node.text.orEmpty(),
        body = node.message.orEmpty(),
        tint = toneColor(node.tone ?: "grey"),
    )
    val button = node.button
    if (button != null) {
        Spacer(Modifier.height(FkSpace.md))
        FkPrimaryButton(
            text = button.title,
            onClick = { button.action?.let { onAction(it) } },
            enabled = button.enabled,
            icon = button.icon?.let { treeIcon(it) },
        )
    }
}

/** Property list (used by page/settings trees, not by Today/Devices): label/value rows in a card. */
@Composable
private fun TreePropertyList(node: UiNode) {
    FkCard {
        node.rows.forEachIndexed { index, row ->
            if (index > 0) {
                Spacer(Modifier.height(6.dp))
                FkRowDivider()
                Spacer(Modifier.height(6.dp))
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (row.icon != null) {
                    FkIconDraw(icon = treeIcon(row.icon), tint = FkTheme.colors.soft, size = 16.dp)
                    Spacer(Modifier.width(8.dp))
                }
                Text(text = row.label, style = FkType.meta, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
                Text(text = row.value, style = FkType.value, color = FkTheme.colors.ink)
                row.trailing?.let { chip ->
                    Spacer(Modifier.width(8.dp))
                    TreeChip(chip)
                }
            }
        }
    }
}

/** Stat grid (used by other trees, not by Today/Devices): simple label/value pairs. */
@Composable
private fun TreeStatGrid(node: UiNode) {
    Column {
        node.stats.chunked(node.columns?.takeIf { it > 0 } ?: 2).forEachIndexed { index, row ->
            if (index > 0) Spacer(Modifier.height(FkSpace.sm))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(FkSpace.sm)) {
                row.forEach { stat ->
                    Column(modifier = Modifier.weight(1f)) {
                        Text(text = stat.value, style = FkType.statNumber, color = FkTheme.colors.ink)
                        Text(text = stat.label, style = FkType.statLabel, color = FkTheme.colors.soft)
                    }
                }
                repeat((node.columns?.takeIf { it > 0 } ?: 2) - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

/** Maps a tree icon name to the vector family; unknown names fall back to Page (never crash). */
internal fun treeIcon(name: String?): FkIcon = when ((name ?: "").lowercase()) {
    "sun" -> FkIcon.Sun
    "back" -> FkIcon.Back
    "forward" -> FkIcon.Forward
    "document" -> FkIcon.Document
    "pencil" -> FkIcon.Pencil
    "sprout" -> FkIcon.Sprout
    "leaf" -> FkIcon.Leaf
    "agents" -> FkIcon.Agents
    "page" -> FkIcon.Page
    "folder" -> FkIcon.Folder
    "check" -> FkIcon.Check
    "x", "close", "trash" -> FkIcon.Close
    "plus" -> FkIcon.Plus
    "clock" -> FkIcon.Clock
    "tray", "inbox" -> FkIcon.Tray
    "sliders", "settings" -> FkIcon.Sliders
    "info" -> FkIcon.Info
    "warning" -> FkIcon.Warning
    "chevron", "chevronright" -> FkIcon.ChevronRight
    "restore", "reset", "reload" -> FkIcon.Restore
    "signout", "logout" -> FkIcon.Logout
    "search" -> FkIcon.Search
    "journal" -> FkIcon.Journal
    "graph" -> FkIcon.Graph
    "members", "person", "user" -> FkIcon.Members
    "trust" -> FkIcon.Trust
    "lock" -> FkIcon.Lock
    "key" -> FkIcon.Key
    "globe", "server", "web" -> FkIcon.Globe
    else -> FkIcon.Page
}

/** Colour for a tree chip/tile/tone name; tokens only (never raw colours). */
@Composable
internal fun toneColor(tone: String?): Color = when ((tone ?: "grey").lowercase()) {
    "grey" -> FkTheme.colors.grey
    "yellow" -> FkTheme.colors.yellow
    "green" -> FkTheme.colors.green
    "teal" -> FkTheme.colors.teal
    "red", "danger" -> FkTheme.colors.red
    "orange" -> FkTheme.colors.orange
    "blue" -> FkTheme.colors.blue
    "ink" -> FkTheme.colors.ink
    "soft" -> FkTheme.colors.soft
    "act" -> FkTheme.colors.act
    "sel" -> FkTheme.colors.sel
    "quiet", "none" -> FkTheme.colors.side
    else -> FkTheme.colors.grey
}
