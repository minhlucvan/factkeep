package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkConfirmDialog
import dev.factkeep.mobile.mvp.ui.components.FkDangerButton
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkQuietButton
import dev.factkeep.mobile.mvp.ui.components.FkReasonDialog
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.kindChipTone
import dev.factkeep.mobile.mvp.ui.components.kindLabel
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Review (screen "item"): the decision surface. It shows the whole item — kind, title, summary,
 * who/when, every body paragraph and every property — before any decision. Approve dispatches at
 * once (this screen is its confirmation); Refuse asks once in a confirm dialog; Keep for later
 * dispatches at once. All three dispatch the contract events and leave navigation/toasts to the core.
 *
 * A local `busy` guard disables the action bar during a dispatch so a double tap cannot double-count;
 * the core independently ignores a stale id with the warn toast "That item was already handled."
 */
@Composable
fun ReviewScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    onRefuseWithReason: (String, String) -> Unit = { _, _ -> },
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val item = state.item
    val isLive = state.connection != null
    val fontScale = LocalDensity.current.fontScale
    var confirmRefuse by remember(item?.id) { mutableStateOf(false) }
    var showReason by remember(item?.id) { mutableStateOf(false) }

    Column(modifier = modifier.fillMaxSize()) {
        // The item title is the h1; the topbar title is not a second heading.
        FkTopBar(title = "Review", onBack = { onEvent(AppEvent.Back) }, markHeading = false)
        if (item == null) {
            // Defensive only: core sets screen = "item" only with a non-null item, and Back clears both.
            Box(
                modifier = Modifier.weight(1f).fillMaxWidth().padding(horizontal = FkSpace.screen),
                contentAlignment = Alignment.Center,
            ) {
                FkEmptyState(
                    icon = FkIcon.Check,
                    title = "That item was already handled.",
                    body = "It is no longer waiting. Go back to see what still waits for you.",
                )
            }
        } else {
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = FkSpace.section),
            ) {
                Spacer(Modifier.height(FkSpace.xs))
                // Header block (addendum §3): kind chip + status chip + by/when meta; title 22/700;
                // summary; body paragraphs; then the property card.
                Row(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    FkChip(text = kindLabel(item.kind), tint = kindChipTone(item.kind))
                    FkChip(text = "Waits", tint = FkTheme.colors.yellow)
                }
                Spacer(Modifier.height(FkSpace.xs))
                Text(
                    text = "by ${item.by} · ${item.whenLabel}",
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                )
                Spacer(Modifier.height(14.dp))
                Text(
                    text = item.title,
                    style = FkType.reviewTitle,
                    color = FkTheme.colors.ink,
                    modifier = Modifier.semantics { heading() },
                )
                Spacer(Modifier.height(FkSpace.xs))
                Text(text = item.summary, style = FkType.body, color = FkTheme.colors.soft)
                Spacer(Modifier.height(FkSpace.md))
                item.body.forEachIndexed { index, paragraph ->
                    if (index > 0) Spacer(Modifier.height(FkSpace.sm))
                    Text(text = paragraph, style = FkType.body, color = FkTheme.colors.ink)
                }
                if (item.properties.isNotEmpty()) {
                    Spacer(Modifier.height(FkSpace.lg))
                    FkCard {
                        item.properties.forEachIndexed { index, property ->
                            if (index > 0) {
                                Spacer(Modifier.height(FkSpace.sm))
                                FkRowDivider()
                                Spacer(Modifier.height(FkSpace.sm))
                            }
                            Text(text = property.name, style = FkType.caption, color = FkTheme.colors.soft)
                            Spacer(Modifier.height(3.dp))
                            Text(text = property.value, style = FkType.value, color = FkTheme.colors.ink)
                        }
                    }
                }
            }

            // Pinned decision bar above the tab bar, separated by a 1 dp line on bg.
            Column(modifier = Modifier.fillMaxWidth().background(FkTheme.colors.bg)) {
                HorizontalDivider(thickness = 1.dp, color = FkTheme.colors.line)
                if (fontScale > 1.25f) {
                    // Large text: Approve full-width on top, Later/Refuse below (same order as the row layout).
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = FkSpace.screen, vertical = 10.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        FkPrimaryButton(
                            text = if (busy) "Approving…" else "Approve",
                            onClick = { if (!busy) onEvent(AppEvent.Approve(item.id)) },
                            enabled = !busy,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            FkQuietButton(
                                text = "Keep for later",
                                onClick = { if (!busy) onEvent(AppEvent.Later(item.id)) },
                                enabled = !busy,
                                modifier = Modifier.weight(1f),
                            )
                            FkDangerButton(
                                text = "Refuse",
                                onClick = { if (!busy) { if (isLive) showReason = true else confirmRefuse = true } },
                                enabled = !busy,
                                modifier = Modifier.weight(1f),
                            )
                        }
                    }
                } else {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = FkSpace.screen, vertical = 10.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        FkQuietButton(
                            text = "Keep for later",
                            onClick = { if (!busy) onEvent(AppEvent.Later(item.id)) },
                            enabled = !busy,
                            modifier = Modifier.weight(1.2f),
                        )
                        FkDangerButton(
                            text = "Refuse",
                            onClick = { if (!busy) { if (isLive) showReason = true else confirmRefuse = true } },
                            enabled = !busy,
                            modifier = Modifier.weight(1f),
                        )
                        FkPrimaryButton(
                            text = if (busy) "Approving…" else "Approve",
                            onClick = { if (!busy) onEvent(AppEvent.Approve(item.id)) },
                            enabled = !busy,
                            modifier = Modifier.weight(1.2f),
                        )
                    }
                }
            }
        }
    }

    if (item != null && confirmRefuse) {
        FkConfirmDialog(
            title = "Refuse this change?",
            body = "\u201C${item.title}\u201D will be recorded as refused. This can\u2019t be undone in the demo.",
            confirmLabel = "Refuse",
            confirmIcon = FkIcon.Close,
            onConfirm = {
                confirmRefuse = false
                if (!busy) onEvent(AppEvent.Refuse(item.id))
            },
            onDismiss = { confirmRefuse = false },
        )
    }

    if (item != null && showReason) {
        FkReasonDialog(
            itemTitle = item.title,
            onConfirm = { reason ->
                showReason = false
                if (!busy) onRefuseWithReason(item.id, reason)
            },
            onDismiss = { showReason = false },
        )
    }
}
