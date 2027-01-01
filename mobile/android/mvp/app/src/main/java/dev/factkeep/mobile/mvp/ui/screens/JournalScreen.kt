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
import androidx.compose.runtime.remember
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
import dev.factkeep.mobile.mvp.model.JournalEntryItem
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
 * Journal (screen "journal", live only): what happened, newest first, drawn from state.journal.
 *
 * The core owns navigation: openJournal (Today topbar, or Reload here) fetches /v1/journal?limit=50
 * and only then sets screen = "journal" with the entries; Back from a page opened from a row returns
 * to the same entries (no refetch); Back here returns to Today and clears the journal. Entries are
 * drawn in server order, grouped by consecutive entry.day labels. A row opens entry.pageKey when it
 * is non-empty (OpenPage); rows with no page are static. Busy shows "Opening…" and holds taps until
 * the core answers; no optimistic UI. Copy: subtitle and empty state are the web's journal copy.
 */
@Composable
fun JournalScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val journal = state.journal
    val isLive = state.connection != null
    val entries = journal?.entries.orEmpty()
    val groups = remember(entries) { journalGroups(entries) }
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Journal",
            onBack = { onEvent(AppEvent.Back) },
            // openJournal again on the journal reloads the feed (the core documents this); the
            // Reload action makes that path reachable and the busy label observable on a slow link.
            onReload = { onEvent(AppEvent.OpenJournal) },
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
                text = "Everything that happened, the newest first",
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
            if (entries.isEmpty()) {
                Spacer(Modifier.height(FkSpace.sm))
                Text(text = "Nobody did anything yet.", style = FkType.body, color = FkTheme.colors.soft)
            } else {
                groups.forEach { group ->
                    Spacer(Modifier.height(24.dp))
                    if (group.day.isNotBlank()) {
                        FkSectionHeading(text = group.day)
                        Spacer(Modifier.height(FkSpace.header))
                    }
                    FkCard(contentPadding = PaddingValues(0.dp)) {
                        group.entries.forEachIndexed { index, entry ->
                            val target = entry.pageKey.trim()
                            val canOpen = target.isNotEmpty() && !busy
                            JournalRow(
                                entry = entry,
                                onClick = if (canOpen) ({ onEvent(AppEvent.OpenPage(target)) }) else null,
                            )
                            if (index != group.entries.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    }
                }
            }
        }
    }
}

/** Consecutive journal entries sharing a day group label, in server order. */
data class JournalDay(val day: String, val entries: List<JournalEntryItem>)

/**
 * Groups [entries] by consecutive equal day labels (server order preserved; a later group with the
 * same label stays a separate group rather than being merged). A blank day forms its own header-less
 * group.
 */
internal fun journalGroups(entries: List<JournalEntryItem>): List<JournalDay> {
    val groups = ArrayList<JournalDay>()
    for (entry in entries) {
        val last = groups.lastOrNull()
        if (last != null && last.day == entry.day) {
            groups[groups.lastIndex] = JournalDay(last.day, last.entries + entry)
        } else {
            groups.add(JournalDay(entry.day, listOf(entry)))
        }
    }
    return groups
}

/**
 * One journal row: the ready sentence (primary) and its relative time (soft meta). With a pageKey
 * the whole row is one button labelled with the sentence (the action hint is "Opens the page");
 * without one it is a static row with the same single label. Minimum height 48 dp; long sentences
 * wrap at 200% font scale.
 */
@Composable
private fun JournalRow(
    entry: JournalEntryItem,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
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
                contentDescription = entry.sentence
                role = Role.Button
            }
    } else {
        modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = entry.sentence }
    }
    Row(
        modifier = rowModifier.padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = entry.sentence, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (entry.whenLabel.isNotBlank()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = entry.whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
        if (onClick != null) {
            Spacer(Modifier.width(FkSpace.xxs))
            FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
        }
    }
}
