package dev.factkeep.mobile.mvp.ui.components

import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.model.NewsItem
import dev.factkeep.mobile.mvp.model.ReviewItem
import dev.factkeep.mobile.mvp.model.TaskItem
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/** Row anatomy (round-18 addendum §1): min 56 high, 14 vertical padding, icon tile 36, title 16/600,
 * summary 14.5 soft, meta 12.5 soft, trailing status chip then a 14 pt chevron (chips never after the
 * chevron). Rows sit inside cards (16 horizontal padding) and are separated by inset hairlines. */

/**
 * One full-width button per row: icon tile (decorative), text column, then the Waits chip and a
 * 14 pt chevron, vertically centred. The whole row is a single labelled button (hint "Opens review");
 * title, who/when, summary and status are announced in that order by one merged contentDescription.
 */
@Composable
fun WaitingRow(item: ReviewItem, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val metaParts = listOf(item.by, item.whenLabel).filter { it.isNotBlank() }
    val who = metaParts.joinToString(", ")
    val meta = if (metaParts.isEmpty()) "" else "by " + metaParts.joinToString(" · ")
    val spoken = listOf(item.title, who, item.summary, "Waits")
        .filter { it.isNotBlank() }
        .joinToString(". ") + "."
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .fkClickable(onClick = onClick, onClickLabel = "Opens review", shape = RoundedCornerShape(FkRadius.input), pressedScale = 0.985f)
            .clearAndSetSemantics {
                contentDescription = spoken
                role = Role.Button
            }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        FkIconTile(icon = item.icon, tint = waitingTileTone(item.kind))
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = item.title,
                style = FkType.rowTitle,
                color = FkTheme.colors.ink,
            )
            Spacer(Modifier.height(3.dp))
            Text(text = item.summary, style = FkType.summary, color = FkTheme.colors.soft)
            Spacer(Modifier.height(6.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                FkChip(text = kindLabel(item.kind), tint = kindChipTone(item.kind))
                if (meta.isNotBlank()) {
                    Spacer(Modifier.width(FkSpace.xs))
                    Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
                }
            }
        }
        Spacer(Modifier.width(FkSpace.xs))
        Row(verticalAlignment = Alignment.CenterVertically) {
            FkChip(text = "Waits", tint = FkTheme.colors.yellow)
            Spacer(Modifier.width(FkSpace.xs))
            FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
        }
    }
}

/** Task row: tappable only when the caller resolved a real page target; otherwise static text, no chevron. */
@Composable
fun TaskRow(task: TaskItem, onClick: (() -> Unit)?, modifier: Modifier = Modifier) {
    val spoken = listOf(task.title, task.detail, task.whenLabel)
        .filter { it.isNotBlank() }
        .joinToString(". ") + "."
    val rowModifier = if (onClick != null) {
        modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .fkClickable(onClick = onClick, onClickLabel = "Opens page", shape = RoundedCornerShape(FkRadius.input), pressedScale = 0.985f)
            .clearAndSetSemantics {
                contentDescription = spoken
                role = Role.Button
            }
    } else {
        modifier.fillMaxWidth().heightIn(min = 56.dp).clearAndSetSemantics { contentDescription = spoken }
    }
    Row(
        modifier = rowModifier.padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        FkIconTile(icon = task.icon, tint = FkTheme.colors.grey)
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = task.title, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (task.detail.isNotBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(text = task.detail, style = FkType.summary, color = FkTheme.colors.soft)
            }
        }
        if (task.whenLabel.isNotBlank()) {
            Spacer(Modifier.width(FkSpace.xs))
            Text(text = task.whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
        }
        if (onClick != null) {
            Spacer(Modifier.width(FkSpace.xs))
            FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
        }
    }
}

/** News row: tone by event (approved = green check, refused = red x, others = grey); static if no page. */
@Composable
fun NewsRow(item: NewsItem, onClick: (() -> Unit)?, modifier: Modifier = Modifier) {
    val spoken = listOf(item.title, item.whenLabel, item.summary)
        .filter { it.isNotBlank() }
        .joinToString(". ") + "."
    val rowModifier = if (onClick != null) {
        modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .fkClickable(onClick = onClick, onClickLabel = "Opens page", shape = RoundedCornerShape(FkRadius.input), pressedScale = 0.985f)
            .clearAndSetSemantics {
                contentDescription = spoken
                role = Role.Button
            }
    } else {
        modifier.fillMaxWidth().heightIn(min = 56.dp).clearAndSetSemantics { contentDescription = spoken }
    }
    Row(
        modifier = rowModifier.padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.Top,
    ) {
        FkIconTile(icon = item.icon, tint = newsTileTone(item.icon))
        Spacer(Modifier.width(FkSpace.sm))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = item.title, style = FkType.rowTitle, color = FkTheme.colors.ink)
            if (item.summary.isNotBlank()) {
                Spacer(Modifier.height(2.dp))
                Text(text = item.summary, style = FkType.summary, color = FkTheme.colors.soft)
            }
            if (item.whenLabel.isNotBlank()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = item.whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
        if (onClick != null) {
            Spacer(Modifier.width(FkSpace.xs))
            Box14 { FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp) }
        }
    }
}

/** Keeps the 14 pt trailing chevron optically centred on the first line of a top-aligned row. */
@Composable
private fun Box14(content: @Composable () -> Unit) {
    Column(modifier = Modifier.padding(top = 4.dp)) { content() }
}
