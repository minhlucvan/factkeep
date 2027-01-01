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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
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
import dev.factkeep.mobile.mvp.model.TrustPolicyItem
import dev.factkeep.mobile.mvp.model.TrustRuleItem
import dev.factkeep.mobile.mvp.model.TrustWaitingItem
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Trust (screen "trust", live only): who may say yes, the policies that hold, policies waiting for
 * a yes, and the fixed rules that always need a person, drawn from state.trust.
 *
 * Read-only: no policy editing/creating, no mandates page, no approve/refuse of a waiting policy,
 * no views or filters; rows never dispatch OpenPage. The core owns fetching/navigation: openTrust
 * (Today topbar, or Reload here) fetches /v1/trust and only then sets screen = "trust"; Back returns
 * to Today and clears it. Lists keep server order; the rules are grouped by consecutive `about`
 * (rules → agents → rights → decided → waits). Busy shows "Opening…" (polite live region). No
 * optimistic UI; copy is view-owned strings.
 */
@Composable
fun TrustScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val trust = state.trust
    val isLive = state.connection != null
    val approvers = trust?.approvers.orEmpty()
    val policies = trust?.policies.orEmpty()
    val waiting = trust?.waiting.orEmpty()
    val rules = trust?.rules.orEmpty()
    val more = trust?.more ?: 0L
    val groups = remember(rules) { trustRuleGroups(rules) }
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Trust",
            onBack = { onEvent(AppEvent.Back) },
            // openTrust again on the trust screen reloads it (the core documents this); Reload makes
            // that path reachable and the busy label observable on a slow link.
            onReload = { onEvent(AppEvent.OpenTrust) },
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
                text = "Who may say yes, the policies that hold, and what always needs a person.",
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

            // 1) Who may say yes
            Spacer(Modifier.height(FkSpace.xs))
            FkSectionHeading(text = "Who may say yes")
            Spacer(Modifier.height(FkSpace.header))
            FkCard {
                Text(text = trustApproversLine(approvers), style = FkType.body, color = FkTheme.colors.ink)
            }

            // 2) Policies
            Spacer(Modifier.height(FkSpace.section))
            FkSectionHeading(text = "Policies (${policies.size})")
            Spacer(Modifier.height(FkSpace.header))
            if (policies.isEmpty()) {
                FkCard {
                    Text(text = "No policy holds now.", style = FkType.body, color = FkTheme.colors.soft)
                }
            } else {
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    policies.forEachIndexed { index, policy ->
                        TrustPolicyRow(policy = policy)
                        if (index != policies.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                    }
                }
            }
            if (more > 0) {
                Spacer(Modifier.height(6.dp))
                Text(text = "and $more more", style = FkType.meta, color = FkTheme.colors.soft)
            }

            // 3) Waiting for a yes
            Spacer(Modifier.height(FkSpace.section))
            FkSectionHeading(text = "Waiting for a yes (${waiting.size})")
            Spacer(Modifier.height(FkSpace.header))
            if (waiting.isEmpty()) {
                FkCard {
                    Text(text = "Nothing waits for a yes.", style = FkType.body, color = FkTheme.colors.soft)
                }
            } else {
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    waiting.forEachIndexed { index, item ->
                        TrustWaitingRow(item = item)
                        if (index != waiting.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                    }
                }
            }

            // 4) Rules, grouped by consecutive about
            Spacer(Modifier.height(FkSpace.section))
            FkSectionHeading(text = "Rules (${rules.size})")
            Spacer(Modifier.height(FkSpace.header))
            if (rules.isEmpty()) {
                FkCard {
                    Text(text = "Nothing always needs a person.", style = FkType.body, color = FkTheme.colors.soft)
                }
            } else {
                groups.forEachIndexed { groupIndex, group ->
                    if (groupIndex > 0) Spacer(Modifier.height(24.dp))
                    FkSectionHeading(text = group.aboutName)
                    if (group.aboutSays.isNotBlank()) {
                        Spacer(Modifier.height(2.dp))
                        Text(text = group.aboutSays, style = FkType.meta, color = FkTheme.colors.soft)
                    }
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard(contentPadding = PaddingValues(0.dp)) {
                        group.rules.forEachIndexed { index, rule ->
                            TrustRuleRow(rule = rule)
                            if (index != group.rules.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    }
                }
            }
        }
    }
}

/** The approvers joined with ", ", or the empty copy when nobody may say yes yet. */
internal fun trustApproversLine(approvers: List<String>): String {
    val names = approvers.map { it.trim() }.filter { it.isNotEmpty() }
    return if (names.isEmpty()) "Nobody may say yes yet." else names.joinToString(", ")
}

/**
 * The meta line under a policy's title: standsLabel · "by <approvedBy>" (omitted when empty) ·
 * "for everyone" / "for <onlyFor joined with ', '>" · when (omitted when empty). Parts joined with
 * " · "; empty standsLabel/when are omitted.
 */
internal fun trustPolicyMeta(policy: TrustPolicyItem): String {
    val parts = ArrayList<String>()
    val stands = policy.standsLabel.trim()
    if (stands.isNotEmpty()) parts.add(stands)
    val by = policy.approvedBy.trim()
    if (by.isNotEmpty()) parts.add("by $by")
    parts.add(if (policy.onlyFor.isEmpty()) "for everyone" else "for ${policy.onlyFor.joinToString(", ")}")
    val whenLabel = policy.whenLabel.trim()
    if (whenLabel.isNotEmpty()) parts.add(whenLabel)
    return parts.joinToString(" · ")
}

/** The single accessibility label of a policy row: title · meta (or just the title). */
internal fun trustPolicyLabel(policy: TrustPolicyItem): String {
    val meta = trustPolicyMeta(policy)
    return if (meta.isEmpty()) policy.title else "${policy.title} · $meta"
}

/** The single accessibility label of a waiting row: title · sentence · when (empty parts omitted). */
internal fun trustWaitingLabel(item: TrustWaitingItem): String =
    listOf(item.title, item.sentence, item.whenLabel).map { it.trim() }.filter { it.isNotEmpty() }.joinToString(" · ")

/** Consecutive rules sharing an about, in server order, with the group's aboutName/aboutSays. */
data class TrustRuleGroup(
    val about: String,
    val aboutName: String,
    val aboutSays: String,
    val rules: List<TrustRuleItem>,
)

/**
 * Groups [rules] by consecutive equal `about` values (server order kept; a later group with the same
 * about stays a separate group rather than merging into an earlier one). The group name falls back
 * to the raw about when aboutName is blank; aboutSays is kept as given.
 */
internal fun trustRuleGroups(rules: List<TrustRuleItem>): List<TrustRuleGroup> {
    val groups = ArrayList<TrustRuleGroup>()
    for (rule in rules) {
        val last = groups.lastOrNull()
        if (last != null && last.about == rule.about) {
            groups[groups.lastIndex] = last.copy(rules = last.rules + rule)
        } else {
            groups.add(
                TrustRuleGroup(
                    about = rule.about,
                    aboutName = rule.aboutName.ifBlank { rule.about },
                    aboutSays = rule.aboutSays,
                    rules = listOf(rule),
                ),
            )
        }
    }
    return groups
}

/** One read-only approved-policy row: title + meta; one static labelled node, ≥ 48 dp. */
@Composable
private fun TrustPolicyRow(
    policy: TrustPolicyItem,
    modifier: Modifier = Modifier,
) {
    val meta = trustPolicyMeta(policy)
    val label = trustPolicyLabel(policy)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = label }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = policy.title, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (meta.isNotEmpty()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
    }
}

/** One read-only waiting-policy row: title + sentence + soft when; one static labelled node, ≥ 48 dp. */
@Composable
private fun TrustWaitingRow(
    item: TrustWaitingItem,
    modifier: Modifier = Modifier,
) {
    val label = trustWaitingLabel(item)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = label }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = item.title, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (item.sentence.isNotBlank()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = item.sentence, style = FkType.summary, color = FkTheme.colors.soft)
            }
            if (item.whenLabel.isNotBlank()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = item.whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
    }
}

/** One read-only rule row: the sentence verbatim, static, ≥ 48 dp, never tappable. */
@Composable
private fun TrustRuleRow(
    rule: TrustRuleItem,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = rule.sentence }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = rule.sentence, style = FkType.summary, color = FkTheme.colors.soft)
    }
}
