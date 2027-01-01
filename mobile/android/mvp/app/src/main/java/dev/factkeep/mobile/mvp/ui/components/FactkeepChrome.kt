package dev.factkeep.mobile.mvp.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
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
import androidx.compose.ui.graphics.Color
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
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.model.Toast
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Shared topbar: leading Back slot (Review/Page and the live detail routes), title, optional Reload
 * icon button. Title only: no Live chip (round-18 addendum §2) and no Today tool icons (those moved to
 * [TodayTools] as labelled pills). markHeading is true only when this title is the screen's sole
 * heading — Today (greeting), Review and Page (content title) pass false to avoid double headings.
 */
@Composable
fun FkTopBar(
    title: String,
    modifier: Modifier = Modifier,
    onBack: (() -> Unit)? = null,
    markHeading: Boolean = true,
    onReload: (() -> Unit)? = null,
) {
    // Root screens (no Back) start the title at the 18 dp content margin; pushed screens keep the
    // same pushed title geometry as before: 12 + 44 dp Back + 8 gap = 64 dp. Back is a 44 dp target.
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = FkSize.topbar)
            .padding(start = if (onBack != null) 12.dp else FkSpace.screen, end = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onBack != null) {
            FkIconButton(icon = FkIcon.Back, label = "Back", onClick = onBack, iconSize = 18.dp, size = 44.dp)
            Spacer(Modifier.width(FkSpace.xs))
        }
        Text(
            text = title,
            style = if (onBack != null) FkType.topbarPushed else FkType.topbar,
            color = FkTheme.colors.ink,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f).semantics { if (markHeading) heading() },
        )
        if (onReload != null) {
            FkIconButton(icon = FkIcon.Restore, label = "Reload", onClick = onReload, iconSize = 20.dp)
        }
    }
}

private data class FkTool(val label: String, val icon: FkIcon, val onClick: () -> Unit)

/**
 * Live-ready Today tool strip (round-18 addendum §2): one horizontally scrolling row of labelled
 * pills in the order Search, Journal, Graph, Members, Trust. Each pill is 36 high (side fill, 1 px
 * line, radius 999, icon 15 + label 13.5/600) inside a 44 dp touch target; the strip has 18 side
 * padding, an 8 gap, a hidden scroll indicator and lets the next pill peek. Accessibility labels stay
 * the five words and the events are unchanged (openSearch/openJournal/openGraph/openMembers/openTrust).
 * Fixture Today never renders it; the caller only shows it on a ready live workspace.
 */
@Composable
fun TodayTools(
    onSearch: () -> Unit,
    onJournal: () -> Unit,
    onGraph: () -> Unit,
    onMembers: () -> Unit,
    onTrust: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val tools = listOf(
        FkTool("Search", FkIcon.Search, onSearch),
        FkTool("Journal", FkIcon.Journal, onJournal),
        FkTool("Graph", FkIcon.Graph, onGraph),
        FkTool("Members", FkIcon.Members, onMembers),
        FkTool("Trust", FkIcon.Trust, onTrust),
    )
    LazyRow(
        modifier = modifier.fillMaxWidth(),
        contentPadding = PaddingValues(horizontal = FkSpace.screen),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        items(tools, key = { it.label }) { tool -> ToolPill(tool) }
    }
}

@Composable
private fun ToolPill(tool: FkTool) {
    FkToolPill(label = tool.label, icon = tool.icon, onClick = tool.onClick)
}

/**
 * One labelled Today tool pill (36 high inside a 44 dp touch target, side fill, 1 px line, radius
 * pill, icon 15 + label 13.5/600). Shared by the legacy Today strip and the UiTree renderer so a
 * tree tool keeps the exact look; a disabled tree tool is not clickable and announces disabled.
 */
@Composable
internal fun FkToolPill(
    label: String,
    icon: FkIcon,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val shape = RoundedCornerShape(FkRadius.pill)
    Box(
        modifier = modifier
            .heightIn(min = 44.dp)
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = label, shape = shape, pressedScale = 0.97f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = label
                role = Role.Button
                if (!enabled) disabled()
            },
        contentAlignment = Alignment.Center,
    ) {
        Row(
            modifier = Modifier
                .height(FkSize.toolPill)
                .clip(shape)
                .background(FkTheme.colors.side)
                .border(1.dp, FkTheme.colors.line, shape)
                .padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            FkIconDraw(icon = icon, tint = FkTheme.colors.ink, size = 15.dp)
            Text(text = label, style = FkType.tool, color = FkTheme.colors.ink)
        }
    }
}

private data class FkTab(val id: String, val label: String, val icon: FkIcon)

private val fkTabs = listOf(
    FkTab("today", "Today", FkIcon.Sun),
    FkTab("inbox", "Inbox", FkIcon.Tray),
    FkTab("capture", "Capture", FkIcon.Plus),
    FkTab("settings", "Settings", FkIcon.Sliders),
)

/**
 * Persistent bottom tab bar (Today, Inbox, Capture, Settings). It stays visible on Review and Page
 * too, so tapping a tab is always a way back to a root. Inbox carries the waiting-count badge; the
 * count is part of the tab's accessible name, never an unlabelled dot.
 */
@Composable
fun FkTabBar(
    selectedTab: String,
    waitingCount: Int,
    onTab: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier.fillMaxWidth().background(FkTheme.colors.bg)) {
        HorizontalDivider(thickness = 1.dp, color = FkTheme.colors.line)
        Row(modifier = Modifier.fillMaxWidth().height(FkSize.tabbar)) {
            fkTabs.forEach { tab ->
                TabItem(
                    tab = tab,
                    selected = tab.id == selectedTab,
                    waitingCount = waitingCount,
                    onClick = { onTab(tab.id) },
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}

@Composable
private fun TabItem(
    tab: FkTab,
    selected: Boolean,
    waitingCount: Int,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val spoken = if (tab.id == "inbox") {
        if (waitingCount > 0) "Inbox, $waitingCount waiting" else "Inbox"
    } else tab.label
    val iconTint by animateColorAsState(if (selected) FkTheme.colors.act else FkTheme.colors.soft, tween(150), label = "tabIcon")
    val labelColor by animateColorAsState(if (selected) FkTheme.colors.act else FkTheme.colors.soft, tween(150), label = "tabLabel")
    Column(
        modifier = modifier
            .fillMaxHeight()
            .fkSelectable(selected = selected, onClick = onClick, role = Role.Tab, shape = RoundedCornerShape(FkRadius.input), pressedScale = 0.96f)
            .clearAndSetSemantics {
                contentDescription = spoken
                this.selected = selected
                role = Role.Tab
            },
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Box(modifier = Modifier.width(40.dp).height(26.dp), contentAlignment = Alignment.Center) {
            FkIconDraw(icon = tab.icon, tint = iconTint, size = 24.dp)
            if (tab.id == "inbox" && waitingCount > 0) {
                Box(
                    modifier = Modifier
                        .align(Alignment.TopEnd)
                        .height(16.dp)
                        .widthIn(min = 16.dp)
                        .clip(RoundedCornerShape(FkRadius.pill))
                        .background(FkTheme.colors.act)
                        .padding(horizontal = 4.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = if (waitingCount > 99) "99+" else waitingCount.toString(),
                        style = FkType.badge,
                        color = FkTheme.colors.on,
                    )
                }
            }
        }
        Spacer(Modifier.height(2.dp))
        Text(text = tab.label, style = if (selected) FkType.tabSelected else FkType.tab, color = labelColor)
    }
}

/**
 * Toast: ink surface, bg text, status icon, live region, tap to dismiss. Appears when
 * state.toast != null; auto-dismiss timing (4 s ok/info, 5 s warn) is owned by FactkeepApp.
 * Rendered as an overlay so it never moves layout.
 */
@Composable
fun FkToast(toast: Toast?, onDismiss: () -> Unit, modifier: Modifier = Modifier) {
    // Keep the last non-null toast so the exit animation has content while toast is already null.
    var shown by remember { mutableStateOf<Toast?>(null) }
    LaunchedEffect(toast) { if (toast != null) shown = toast }
    AnimatedVisibility(
        visible = toast != null,
        modifier = modifier,
        enter = fadeIn(tween(160)) + slideInVertically(tween(160)) { it / 3 },
        exit = fadeOut(tween(200)),
    ) {
        val current = shown ?: return@AnimatedVisibility
        val c = FkTheme.colors
        val icon = when (current.kind) {
            "ok" -> FkIcon.Check
            "warn" -> FkIcon.Warning
            else -> FkIcon.Info
        }
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(FkRadius.input))
                .background(c.ink)
                .clickable(onClickLabel = "Dismiss", role = Role.Button, onClick = onDismiss)
                .clearAndSetSemantics {
                    contentDescription = current.text
                    role = Role.Button
                    liveRegion = LiveRegionMode.Polite
                }
                .padding(horizontal = 14.dp, vertical = 11.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            FkIconDraw(icon = icon, tint = c.bg, size = 18.dp)
            Text(text = current.text, style = FkType.action, color = c.bg, modifier = Modifier.weight(1f))
        }
    }
}

/** Centred empty state: decorative tile, heading, one sentence, no dead button. */
@Composable
fun FkEmptyState(
    icon: FkIcon,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    tint: Color = FkTheme.colors.grey,
) {
    Column(
        modifier = modifier.fillMaxWidth().padding(horizontal = FkSpace.screen),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier.size(52.dp).clip(RoundedCornerShape(FkRadius.hero)).background(tint),
            contentAlignment = Alignment.Center,
        ) {
            FkIconDraw(icon = icon, tint = FkTheme.colors.ink, size = 24.dp)
        }
        Spacer(Modifier.height(FkSpace.md))
        Text(
            text = title,
            style = FkType.section,
            color = FkTheme.colors.ink,
            textAlign = TextAlign.Center,
            modifier = Modifier.semantics { heading() },
        )
        Spacer(Modifier.height(6.dp))
        Text(text = body, style = FkType.body, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
    }
}
