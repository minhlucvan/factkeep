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
import dev.factkeep.mobile.mvp.model.TaskBoardState
import dev.factkeep.mobile.mvp.model.TaskLineItem
import dev.factkeep.mobile.mvp.ui.components.FkChip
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
 * Tasks (screen "tasks", live only): the read-only board of every task, grouped by doer (You first,
 * then others by name, Nobody yet last) and drawn from state.taskBoard. Rows keep server order and
 * open the task story (OpenTask(key)); the task screen is read-only. The core owns fetching and
 * navigation: openTasks (the All tasks row on Today, or Reload here) loads the board and only then
 * sets screen = "tasks"; Back returns to Today and clears it; a Refresh re-fetches the current
 * screen. Busy shows "Opening…" (polite live region) and holds taps. No optimistic UI.
 */
@Composable
fun TasksScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val board = state.taskBoard
    val isLive = state.connection != null
    val groups = board?.groups.orEmpty()
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Tasks",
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
            Spacer(Modifier.height(FkSpace.xs))
            FkSectionHeading(text = "Tasks")
            Spacer(Modifier.height(FkSpace.xxs))
            Text(text = "All tasks of all pages", style = FkType.summary, color = FkTheme.colors.soft)
            Spacer(Modifier.height(FkSpace.xxs))
            Text(text = tasksStatusText(board), style = FkType.summary, color = FkTheme.colors.soft)
            if (busy) {
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "Opening…",
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
            }
            if (board?.more == true) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = "Not all tasks are shown.", style = FkType.meta, color = FkTheme.colors.soft)
            }
            if (groups.isEmpty()) {
                Spacer(Modifier.height(FkSpace.sm))
                FkCard {
                    Text(text = "Nobody asked for anything yet.", style = FkType.body, color = FkTheme.colors.soft)
                }
            } else {
                groups.forEach { group ->
                    Spacer(Modifier.height(24.dp))
                    FkSectionHeading(text = group.name)
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard(contentPadding = PaddingValues(0.dp)) {
                        group.lines.forEachIndexed { index, line ->
                            TaskLineRow(
                                line = line,
                                onClick = if (busy) null else ({ onEvent(AppEvent.OpenTask(line.key)) }),
                            )
                            if (index != group.lines.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    }
                }
            }
        }
    }
}

/** The count line: "No tasks" / "1 task" / "N tasks". */
internal fun taskCountText(total: Int): String = when {
    total <= 0 -> "No tasks"
    total == 1 -> "1 task"
    else -> "$total tasks"
}

/** The board's count line: the server total when it has one, else the number of rows shown. */
internal fun tasksStatusText(board: TaskBoardState?): String {
    if (board == null) return "No tasks"
    val n = if (board.total > 0) board.total else board.groups.sumOf { it.lines.size }
    return taskCountText(n)
}

/**
 * The row's soft meta: "asked by X", "on P", "until U", "made T1, T2", "and N more" (empty parts
 * omitted), joined with " · ". Example: "asked by You · on Chioggia".
 */
internal fun taskRowMeta(line: TaskLineItem): String {
    val parts = ArrayList<String>()
    if (line.askedBy.isNotBlank()) parts.add("asked by ${line.askedBy.trim()}")
    if (line.pageTitle.isNotBlank()) parts.add("on ${line.pageTitle.trim()}")
    if (line.until.isNotBlank()) parts.add("until ${line.until.trim()}")
    val made = line.made.map { it.trim() }.filter { it.isNotEmpty() }
    if (made.isNotEmpty()) parts.add("made ${made.joinToString(", ")}")
    if (line.madeMore > 0) parts.add("and ${line.madeMore} more")
    return parts.joinToString(" · ")
}

/**
 * The row's single spoken label: "title. Where. asked by X, on P." (empty parts omitted).
 * Example: "Compare the two offers. To do. asked by You, on Chioggia."
 */
internal fun taskRowLabel(line: TaskLineItem): String {
    val parts = ArrayList<String>()
    val title = line.title.trim().trimEnd('.')
    if (title.isNotEmpty()) parts.add(title)
    if (line.whereLabel.isNotBlank()) parts.add(line.whereLabel.trim())
    val meta = ArrayList<String>()
    if (line.askedBy.isNotBlank()) meta.add("asked by ${line.askedBy.trim()}")
    if (line.pageTitle.isNotBlank()) meta.add("on ${line.pageTitle.trim()}")
    if (meta.isNotEmpty()) parts.add(meta.joinToString(", "))
    return if (parts.isEmpty()) "" else parts.joinToString(". ") + "."
}

/** The chip tone for a whereLabel: grey for To do/Dropped, blue In work, yellow Waits for a yes, green Done. */
internal fun taskWhereTone(whereLabel: String): String = when (whereLabel.trim()) {
    "In work" -> "blue"
    "Waits for a yes" -> "yellow"
    "Done" -> "green"
    else -> "grey"
}

/** The whereLabel chip (grey To do/Dropped, blue In work, yellow Waits for a yes, green Done). */
@Composable
internal fun TaskWhereChip(label: String, modifier: Modifier = Modifier) {
    if (label.isBlank()) return
    val tint = when (taskWhereTone(label)) {
        "blue" -> FkTheme.colors.blue
        "yellow" -> FkTheme.colors.yellow
        "green" -> FkTheme.colors.green
        else -> FkTheme.colors.grey
    }
    FkChip(text = label.trim(), tint = tint, modifier = modifier)
}

/**
 * One board row: title (semibold) + whereLabel chip + soft meta; the whole row is one button
 * labelled title. Where. asked by ..., on ... (action hint "Opens the task"); >= 48 dp, chevron
 * only when clickable; hairline dividers are drawn by the caller.
 */
@Composable
private fun TaskLineRow(
    line: TaskLineItem,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    val meta = taskRowMeta(line)
    val label = taskRowLabel(line)
    val rowModifier = if (onClick != null) {
        modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .fkClickable(
                onClick = onClick,
                onClickLabel = "Opens the task",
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
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = line.title,
                    style = FkType.rowTitle,
                    color = FkTheme.colors.ink,
                    modifier = Modifier.weight(1f),
                )
                TaskWhereChip(label = line.whereLabel)
            }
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
