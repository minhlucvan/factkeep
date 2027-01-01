package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.ui.components.FkCard
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.GraphLineItem
import dev.factkeep.mobile.mvp.model.GraphThingItem
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Graph (screen "graph", live only): the things in the workspace and the lines that tie them, drawn
 * from state.graph. This is the Android list reading of the web's drawing (the web draws positions;
 * the app lists things then connections).
 *
 * The core owns navigation and fetching: openGraph (Today topbar, or Reload here) fetches
 * /v1/graph and only then sets screen = "graph"; Back from a page opened from a thing returns here
 * with the same graph; Back here returns to Today and clears it. Things are drawn in server order,
 * then the connections in server order. Only a thing with a non-empty pageKey (pages) opens a page;
 * every other row is static and never dispatches OpenPage. Busy shows "Opening…" and holds taps.
 * No optimistic UI; copy/kind/standing labels are view-owned strings.
 */
@Composable
fun GraphScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val graph = state.graph
    val isLive = state.connection != null
    val things = graph?.things.orEmpty()
    val lines = graph?.lines.orEmpty()
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Graph",
            onBack = { onEvent(AppEvent.Back) },
            // openGraph again on the graph reloads it (the core documents this); Reload makes that
            // path reachable and the busy label observable on a slow link.
            onReload = { onEvent(AppEvent.OpenGraph) },
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = FkSpace.screen)
                .padding(bottom = FkSpace.section),
        ) {
            Spacer(Modifier.height(FkSpace.xs))
            Text(
                text = "Everything here, and how it ties together.",
                style = FkType.summary,
                color = FkTheme.colors.soft,
            )
            if (busy) {
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "Opening…",
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
            }
            if (things.isEmpty()) {
                Spacer(Modifier.height(FkSpace.sm))
                Text(text = "Nothing here yet.", style = FkType.body, color = FkTheme.colors.soft)
            } else {
                Spacer(Modifier.height(FkSpace.xs))
                FkSectionHeading(text = "Things (${things.size})")
                Spacer(Modifier.height(FkSpace.header))
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    things.forEachIndexed { index, thing ->
                        val target = thing.pageKey.trim()
                        val canOpen = target.isNotEmpty() && !busy
                        GraphThingRow(
                            thing = thing,
                            onClick = if (canOpen) ({ onEvent(AppEvent.OpenPage(target)) }) else null,
                        )
                        if (index != things.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                    }
                }
                Spacer(Modifier.height(FkSpace.section))
                FkSectionHeading(text = "Connections (${lines.size})")
                Spacer(Modifier.height(FkSpace.header))
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    lines.forEachIndexed { index, line ->
                        GraphLineRow(line = line)
                        if (index != lines.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                    }
                }
            }
        }
    }
}

/**
 * Human label for a raw graph kind: page | value | task | agent | person | mandate. Unknown kinds
 * fall back to the raw word (or "Thing" when blank) so nothing is hidden.
 */
internal fun graphKindLabel(kind: String): String = when (val raw = kind.trim()) {
    "page" -> "Page"
    "value" -> "Measured value"
    "task" -> "Task"
    "agent" -> "Agent"
    "person" -> "Person"
    "mandate" -> "Mandate"
    "" -> "Thing"
    else -> raw
}

/** Human label for a raw standing: approved | nobody | waits | refused. Blank or unknown -> "". */
internal fun graphStandingLabel(standing: String): String = when (standing.trim()) {
    "approved" -> "Approved"
    "nobody" -> "Nobody looked yet"
    "waits" -> "Waits for a yes"
    "refused" -> "A person said no"
    else -> ""
}

/**
 * The meta line under a thing's title: the kind label, then the value (values only), the place, and
 * the standing for kinds that have one (not for people, agents or tasks). Empty parts are omitted,
 * joined with " · ". Example: "Page · handbook · Waits for a yes"; "Measured value · 50 · price ·
 * Nobody looked yet"; "Agent · agents".
 */
internal fun graphThingMeta(thing: GraphThingItem): String {
    val kind = thing.kind.trim()
    val parts = ArrayList<String>()
    parts.add(graphKindLabel(kind))
    val value = thing.value.trim()
    if (kind == "value" && value.isNotEmpty()) parts.add(value)
    val place = thing.place.trim()
    if (place.isNotEmpty()) parts.add(place)
    val standing = when (kind) {
        "person", "agent", "task" -> ""
        else -> graphStandingLabel(thing.standing)
    }
    if (standing.isNotEmpty()) parts.add(standing)
    return parts.joinToString(" · ")
}

/** The single accessibility label of a thing row: "title · meta" (or just the title when meta is empty). */
internal fun graphThingLabel(thing: GraphThingItem): String {
    val meta = graphThingMeta(thing)
    return if (meta.isEmpty()) thing.title else "${thing.title} · $meta"
}

/**
 * One thing row: title as-is (semibold) and its meta line (soft). With a pageKey the whole row is
 * one button labelled "title · meta" (action hint "Opens the page"); without one it is a static row
 * with the same single label. Minimum height 48 dp; long titles/meta wrap at 200% font scale.
 */
@Composable
private fun GraphThingRow(
    thing: GraphThingItem,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    val label = graphThingLabel(thing)
    val meta = graphThingMeta(thing)
    val rowModifier = if (onClick != null) {
        modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .fkClickable(
                onClick = onClick,
                onClickLabel = "Opens the page",
                shape = RoundedCornerShape(FkRadius.input),
                pressedScale = 0.985f,
            )
            .clearAndSetSemantics {
                contentDescription = label
                role = Role.Button
            }
    } else {
        modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = label }
    }
    Row(
        modifier = rowModifier.padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = thing.title, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (meta.isNotEmpty()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
        if (onClick != null) {
            Spacer(Modifier.width(FkSpace.xxs))
            FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
        }
    }
}

/** One connection row: the core's ready sentence verbatim, static (never tappable). */
@Composable
private fun GraphLineRow(
    line: GraphLineItem,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = line.sentence }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = line.sentence, style = FkType.summary, color = FkTheme.colors.soft)
    }
}
