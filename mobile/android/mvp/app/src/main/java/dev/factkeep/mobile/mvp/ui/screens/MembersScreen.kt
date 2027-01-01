package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.ui.components.FkCard
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.MemberItem
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Members (screen "members", live only): everyone in the space, what they may do here and what they
 * do now, drawn from state.members. Read-only: rows never open a page, there are no link actions,
 * role edits, invites or removals.
 *
 * The core owns fetching/navigation: openMembers (Today topbar, or Reload here) fetches /v1/members
 * (required) and /v1/agents (best effort) and only then sets screen = "members"; Back returns to
 * Today and clears it. Rows are drawn in the order the core gives (people first, then agents). Busy
 * shows "Opening…" (polite live region). No optimistic UI; copy and the kind/may/standing wording
 * are view-owned strings.
 */
@Composable
fun MembersScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val members = state.members
    val isLive = state.connection != null
    val rows = members?.members.orEmpty()
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Members",
            onBack = { onEvent(AppEvent.Back) },
            // openMembers again on the members screen reloads it (the core documents this); Reload
            // makes that path reachable and the busy label observable on a slow link.
            onReload = { onEvent(AppEvent.OpenMembers) },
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
                text = "Everyone in the space, what they may do here, and what they do now.",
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
            if (rows.isEmpty()) {
                Spacer(Modifier.height(FkSpace.sm))
                Text(text = "Nobody is here yet.", style = FkType.body, color = FkTheme.colors.soft)
            } else {
                Spacer(Modifier.height(FkSpace.sm))
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    rows.forEachIndexed { index, member ->
                        MemberRow(member = member)
                        if (index != rows.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                    }
                }
            }
        }
    }
}

/** Human label for a raw member kind: person | agent. Unknown kinds fall back to the raw word; blank -> "Member". */
internal fun membersKindLabel(kind: String): String = when (val raw = kind.trim()) {
    "person" -> "Person"
    "agent" -> "Agent"
    "" -> "Member"
    else -> raw
}

/**
 * What an agent does now, or "" for people (and unknown kinds):
 * - stands == "out" -> "Let go" (wins over quiet/heard);
 * - quiet -> "Away since <heard>" (or "Away" when heard is empty);
 * - otherwise -> "Here, nothing to do".
 * The fixed "Here, nothing to do" wording is used even when heard is non-empty (deterministic).
 */
internal fun memberStanding(member: MemberItem): String {
    if (member.kind.trim() != "agent") return ""
    return when {
        member.stands.trim() == "out" -> "Let go"
        member.quiet -> {
            val heard = member.heard.trim()
            if (heard.isNotEmpty()) "Away since $heard" else "Away"
        }
        else -> "Here, nothing to do"
    }
}

/**
 * The meta line under a member's name: kind label, the may word as given ("looks after it", "writes",
 * "sees", "says yes"), and for agents the standing. Empty parts are omitted, joined with " · ".
 * Examples: "Person · looks after it"; "Agent · writes · Here, nothing to do".
 */
internal fun memberMeta(member: MemberItem): String {
    val parts = ArrayList<String>()
    parts.add(membersKindLabel(member.kind))
    val may = member.may.trim()
    if (may.isNotEmpty()) parts.add(may)
    val standing = memberStanding(member)
    if (standing.isNotEmpty()) parts.add(standing)
    return parts.joinToString(" · ")
}

/**
 * The single accessibility label of a row: name, the "you" marker when it is the signed-in person,
 * and the meta line, joined with " · ". Example: "Ana · you · Person · looks after it".
 */
internal fun memberLabel(member: MemberItem): String {
    val parts = ArrayList<String>()
    if (member.name.isNotBlank()) parts.add(member.name)
    if (member.you) parts.add("you")
    val meta = memberMeta(member)
    if (meta.isNotEmpty()) parts.add(meta)
    return parts.joinToString(" · ")
}

/**
 * One read-only member row: the name (semibold) with a small "you" chip when it is the signed-in
 * person, and the meta line (soft). The whole row is one static labelled node (no clickable, no
 * chevron, never dispatches anything), at least 48 dp tall; long names/meta wrap at 200% font scale.
 */
@Composable
private fun MemberRow(
    member: MemberItem,
    modifier: Modifier = Modifier,
) {
    val meta = memberMeta(member)
    val label = memberLabel(member)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = label }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text(text = member.name, style = FkType.rowTitle, color = FkTheme.colors.ink)
                if (member.you) {
                    FkChip(text = "you", tint = FkTheme.colors.sel)
                }
            }
            if (meta.isNotEmpty()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
    }
}
