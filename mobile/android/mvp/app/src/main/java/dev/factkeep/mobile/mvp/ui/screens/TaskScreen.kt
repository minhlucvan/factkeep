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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.TaskDetailState
import dev.factkeep.mobile.mvp.model.TaskRefItem
import dev.factkeep.mobile.mvp.model.TaskStepItem
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Task (screen "task", live only): one task's read-only story, drawn from state.task. Everything is
 * static: no page links, no task links, no tick/state menu and no actions. The core owns fetching
 * and navigation: openTask (from the board) loads the story and only then sets screen = "task";
 * Back returns to the Tasks board it came from (the board is kept, no refetch); a Refresh
 * re-fetches the current screen. Busy shows "Opening…" (polite live region).
 */
@Composable
fun TaskScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val task = state.task
    val isLive = state.connection != null
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Task",
            onBack = { onEvent(AppEvent.Back) },
            onReload = { onEvent(AppEvent.Refresh) },
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = FkSpace.screen)
                .padding(bottom = FkSpace.section),
        ) {
            if (busy) {
                Spacer(Modifier.height(FkSpace.xs))
                Text(
                    text = "Opening…",
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
            }
            if (task == null) {
                Spacer(Modifier.height(FkSpace.sm))
                Text(text = "No task is open.", style = FkType.body, color = FkTheme.colors.soft)
            } else {
                Spacer(Modifier.height(FkSpace.xxs))
                if (task.whereLabel.isNotBlank()) TaskWhereChip(label = task.whereLabel)
                Spacer(Modifier.height(FkSpace.header))
                Text(
                    text = task.title,
                    style = FkType.detailTitle,
                    color = FkTheme.colors.ink,
                    modifier = Modifier.semantics { heading() },
                )
                val meta = taskDetailMeta(task)
                if (meta.isNotEmpty()) {
                    Spacer(Modifier.height(6.dp))
                    Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
                }
                val place = taskDetailPlace(task)
                if (place.isNotEmpty()) {
                    Spacer(Modifier.height(FkSpace.xxs))
                    Text(text = place, style = FkType.meta, color = FkTheme.colors.soft)
                }
                val goalParagraphs = taskGoalParagraphs(task.goal)
                if (goalParagraphs.isNotEmpty()) {
                    Spacer(Modifier.height(14.dp))
                    goalParagraphs.forEachIndexed { index, paragraph ->
                        if (index > 0) Spacer(Modifier.height(FkSpace.header))
                        Text(text = paragraph, style = FkType.body, color = FkTheme.colors.ink)
                    }
                }
                if (task.steps.isNotEmpty()) {
                    Spacer(Modifier.height(FkSpace.section))
                    FkSectionHeading(text = "What happened (${task.steps.size})")
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard(contentPadding = PaddingValues(0.dp)) {
                        task.steps.forEachIndexed { index, step ->
                            TaskStepRow(step = step)
                            if (index != task.steps.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    }
                }
                TaskRefSection(title = "What came out of it", refs = task.made)
                TaskRefSection(title = "Needs a yes", refs = task.needsYes)
                TaskRefSection(title = "Waits for", refs = task.blockedBy)
                TaskRefSection(title = "Missing results", refs = task.missing)
                if (task.note.isNotBlank()) {
                    Spacer(Modifier.height(FkSpace.section))
                    FkSectionHeading(text = "Note")
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard {
                        Text(text = task.note, style = FkType.body, color = FkTheme.colors.ink)
                    }
                }
            }
        }
    }
}

/**
 * The detail meta: "For {forName} · asked by {askedBy}, {askedWhen}" with empty parts omitted.
 * Examples: "For writer · asked by You, just now"; "For You · asked by writer, 1 min ago".
 */
internal fun taskDetailMeta(task: TaskDetailState): String {
    val parts = ArrayList<String>()
    if (task.forName.isNotBlank()) parts.add("For ${task.forName.trim()}")
    val by = task.askedBy.trim()
    val whenLabel = task.askedWhen.trim()
    val asked = when {
        by.isNotEmpty() && whenLabel.isNotEmpty() -> "asked by $by, $whenLabel"
        by.isNotEmpty() -> "asked by $by"
        whenLabel.isNotEmpty() -> "asked $whenLabel"
        else -> ""
    }
    if (asked.isNotEmpty()) parts.add(asked)
    return parts.joinToString(" · ")
}

/**
 * The optional place line: "On X · until Y" when both are present, else "On X" or "Until Y", else "".
 */
internal fun taskDetailPlace(task: TaskDetailState): String = when {
    task.pageTitle.isNotBlank() && task.until.isNotBlank() -> "On ${task.pageTitle.trim()} · until ${task.until.trim()}"
    task.pageTitle.isNotBlank() -> "On ${task.pageTitle.trim()}"
    task.until.isNotBlank() -> "Until ${task.until.trim()}"
    else -> ""
}

/** Goal text split into paragraphs on blank lines (single newlines stay inside a paragraph). */
internal fun taskGoalParagraphs(goal: String): List<String> =
    goal.replace("\r\n", "\n").split(Regex("\\n\\s*\\n")).map { it.trim() }.filter { it.isNotEmpty() }

/** A step's soft meta: "by {byName} · {when}" (empty parts omitted). */
internal fun taskStepMeta(step: TaskStepItem): String {
    val parts = ArrayList<String>()
    if (step.byName.isNotBlank()) parts.add("by ${step.byName.trim()}")
    if (step.whenLabel.isNotBlank()) parts.add(step.whenLabel.trim())
    return parts.joinToString(" · ")
}

/**
 * A step's single spoken label: "action. by {byName}, {when}." with empty parts omitted.
 * Example: "started it. by You, just now."
 */
internal fun taskStepLabel(step: TaskStepItem): String {
    val parts = ArrayList<String>()
    val action = step.action.trim().trimEnd('.')
    if (action.isNotEmpty()) parts.add(action)
    val meta = ArrayList<String>()
    if (step.byName.isNotBlank()) meta.add("by ${step.byName.trim()}")
    if (step.whenLabel.isNotBlank()) meta.add(step.whenLabel.trim())
    if (meta.isNotEmpty()) parts.add(meta.joinToString(", "))
    return if (parts.isEmpty()) "" else parts.joinToString(". ") + "."
}

/** One "What happened" row: action (semibold), soft by/when meta, optional words paragraph; static, >= 48 dp. */
@Composable
private fun TaskStepRow(
    step: TaskStepItem,
    modifier: Modifier = Modifier,
) {
    val label = taskStepLabel(step)
    val meta = taskStepMeta(step)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = label }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(text = step.action, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (meta.isNotEmpty()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
            }
            if (step.words.isNotBlank()) {
                Spacer(Modifier.height(6.dp))
                Text(text = step.words, style = FkType.body, color = FkTheme.colors.ink)
            }
        }
    }
}

/** One referenced page/task title row (static, >= 48 dp, labelled with the title). */
@Composable
private fun TaskRefRow(
    ref: TaskRefItem,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clearAndSetSemantics { contentDescription = ref.title }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = ref.title, style = FkType.body, color = FkTheme.colors.ink)
    }
}

/** A titled block of references, drawn only when non-empty: "Title (n)", then one row per ref. */
@Composable
private fun TaskRefSection(
    title: String,
    refs: List<TaskRefItem>,
) {
    if (refs.isEmpty()) return
    Spacer(Modifier.height(FkSpace.section))
    FkSectionHeading(text = "$title (${refs.size})")
    Spacer(Modifier.height(FkSpace.header))
    FkCard(contentPadding = PaddingValues(0.dp)) {
        refs.forEachIndexed { index, ref ->
            TaskRefRow(ref = ref)
            if (index != refs.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
        }
    }
}
