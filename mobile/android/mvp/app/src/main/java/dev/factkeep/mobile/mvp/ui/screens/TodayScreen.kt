package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.Day
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkCountChip
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.NewsRow
import dev.factkeep.mobile.mvp.ui.components.TaskRow
import dev.factkeep.mobile.mvp.ui.components.TodayTools
import dev.factkeep.mobile.mvp.ui.components.WaitingRow
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.components.fkSelectable
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Today (round-18 addendum §2): top bar title only, a live-ready strip of labelled tool pills
 * (Search, Journal, Graph, Members, Trust), the compact hero (sun tile 44, greeting 28/700, date 15
 * soft), the compact day strip (44x50 cells), then three sections as cards — Waiting for you (count
 * chip in the header), Your day (tasks or the empty copy, then the live All tasks row with a hairline
 * between), Went without you (news or the empty copy) — and the quiet live footnote under the last
 * card. Every fact-derived string comes from AppState; the static section/empty copy is view-owned
 * (mobile/design/mvp.md §9.2). A task/news row is tappable only when its pageId resolves to a page
 * in state (the core ignores openPage for an unknown id, so the view never offers a dead tap).
 * Fixture Today has no tools and renders no footnote.
 */
@Composable
fun TodayScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    modifier: Modifier = Modifier,
) {
    val pageIds = remember(state.pages) { state.pages.map { it.id }.toSet() }
    val liveReady = state.connection?.status == "ready"
    Column(modifier = modifier.fillMaxSize()) {
        // The greeting is Today's h1, so the topbar title is not a second heading.
        FkTopBar(title = "Today", markHeading = false)
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState()),
        ) {
            // Live-ready only: the five entries as one horizontally scrolling row of labelled pills.
            // Fixture Today has no tool row; not-ready live states hide it.
            if (liveReady) {
                Spacer(Modifier.height(6.dp))
                TodayTools(
                    onSearch = { onEvent(AppEvent.OpenSearch) },
                    onJournal = { onEvent(AppEvent.OpenJournal) },
                    onGraph = { onEvent(AppEvent.OpenGraph) },
                    onMembers = { onEvent(AppEvent.OpenMembers) },
                    onTrust = { onEvent(AppEvent.OpenTrust) },
                )
                Spacer(Modifier.height(FkSpace.header))
            } else {
                Spacer(Modifier.height(FkSpace.xs))
            }
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = 26.dp),
            ) {
                // The Factkeep hero sun tile: decorative, hidden from accessibility (Canvas has no semantics).
                Box(
                    modifier = Modifier
                        .size(FkSize.heroTile)
                        .clip(RoundedCornerShape(FkRadius.hero))
                        .background(FkTheme.colors.yellow),
                    contentAlignment = Alignment.Center,
                ) {
                    FkIconDraw(icon = FkIcon.Sun, tint = FkTheme.colors.ink, size = FkSize.heroIcon)
                }
                Spacer(Modifier.height(FkSpace.md))
                Text(
                    text = state.greeting,
                    style = FkType.greeting,
                    color = FkTheme.colors.ink,
                    modifier = Modifier.semantics { heading() },
                )
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = state.dateLabel, style = FkType.date, color = FkTheme.colors.soft)
                Spacer(Modifier.height(24.dp))
                DayStrip(
                    days = state.days,
                    selectedIndex = state.selectedDayIndex,
                    onSelect = { index -> onEvent(AppEvent.SelectDay(index)) },
                )
                Spacer(Modifier.height(FkSpace.section))

                // Waiting for you: count chip in the header trailing, rows in one card.
                if (state.waiting.isNotEmpty()) {
                    FkSectionHeading(
                        text = "Waiting for you",
                        trailing = { FkCountChip(text = state.waitingCount.toString()) },
                    )
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard(contentPadding = PaddingValues(0.dp)) {
                        state.waiting.forEachIndexed { index, item ->
                            WaitingRow(item = item, onClick = { onEvent(AppEvent.OpenItem(item.id)) })
                            if (index != state.waiting.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    }
                } else {
                    FkSectionHeading(text = "Nothing waits for you")
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard {
                        Text(text = "Your agents ask when they need you.", style = FkType.body, color = FkTheme.colors.soft)
                    }
                }
                Spacer(Modifier.height(FkSpace.section))

                // Your day: tasks (or the empty copy), then the live All tasks row with a hairline between.
                FkSectionHeading(text = "Your day")
                Spacer(Modifier.height(FkSpace.header))
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    if (state.tasks.isNotEmpty()) {
                        state.tasks.forEachIndexed { index, task ->
                            val target = task.pageId?.takeIf { it in pageIds }
                            TaskRow(
                                task = task,
                                onClick = target?.let { id -> { onEvent(AppEvent.OpenPage(id)) } },
                            )
                            if (index != state.tasks.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    } else {
                        Text(
                            text = "Nothing planned for this week.",
                            style = FkType.body,
                            color = FkTheme.colors.soft,
                            modifier = Modifier.padding(16.dp),
                        )
                    }
                    // Live only: a way into the Tasks board at the end of Your day; fixture Today renders unchanged.
                    if (state.connection != null) {
                        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        AllTasksRow(onClick = { onEvent(AppEvent.OpenTasks) })
                    }
                }
                Spacer(Modifier.height(FkSpace.section))

                // Went without you: news rows in one card (or the empty copy).
                FkSectionHeading(text = "Went without you")
                Spacer(Modifier.height(FkSpace.header))
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    if (state.news.isNotEmpty()) {
                        state.news.forEachIndexed { index, news ->
                            val target = news.pageId?.takeIf { it in pageIds }
                            NewsRow(
                                item = news,
                                onClick = target?.let { id -> { onEvent(AppEvent.OpenPage(id)) } },
                            )
                            if (index != state.news.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    } else {
                        Text(
                            text = "Nothing new.",
                            style = FkType.body,
                            color = FkTheme.colors.soft,
                            modifier = Modifier.padding(16.dp),
                        )
                    }
                }

                // Quiet live footnote under the last card (live only; fixture Today has none).
                if (state.connection != null) {
                    Spacer(Modifier.height(FkSpace.sm))
                    Text(
                        text = "Live server · real workspace data",
                        style = FkType.meta,
                        color = FkTheme.colors.soft,
                    )
                }
            }
        }
    }
}

/**
 * Live only: the All tasks row at the end of Your day. One clickable node labelled All tasks
 * (Button role, 56 dp tall inside the card, 16 horizontal padding, 14 pt chevron on the right),
 * dispatching OpenTasks.
 */
@Composable
private fun AllTasksRow(onClick: () -> Unit, modifier: Modifier = Modifier) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .fkClickable(
                onClick = onClick,
                onClickLabel = "Opens tasks",
                shape = RoundedCornerShape(FkRadius.input),
                pressedScale = 0.985f,
            )
            .clearAndSetSemantics {
                contentDescription = "All tasks"
                role = Role.Button
            }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = "All tasks", style = FkType.rowTitle, color = FkTheme.colors.ink, modifier = Modifier.weight(1f))
        FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}

/**
 * Day strip (round-18 addendum §2): single-select group labelled Days. Each cell is 44 x 50 (min, so
 * 200% type still fits), radius 12, weekday 11.5, number 15.5/600; selected cell = sel fill + act
 * number + selected semantics (not colour alone); 8 gap; scrolls horizontally.
 */
@Composable
private fun DayStrip(days: List<Day>, selectedIndex: Int, onSelect: (Int) -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState())
            .selectableGroup()
            .semantics { contentDescription = "Days" },
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        days.forEachIndexed { index, day ->
            val selected = index == selectedIndex
            val fill by animateColorAsState(if (selected) FkTheme.colors.sel else Color.Transparent, tween(150), label = "dayFill")
            val numberColor by animateColorAsState(if (selected) FkTheme.colors.act else FkTheme.colors.ink, tween(150), label = "dayNumber")
            val weekdayColor by animateColorAsState(if (selected) FkTheme.colors.ink else FkTheme.colors.soft, tween(150), label = "dayWeekday")
            Column(
                modifier = Modifier
                    .widthIn(min = FkSize.dayCellWidth)
                    // min-height, not fixed: at 200% font scale the weekday + number grow without clipping.
                    .heightIn(min = FkSize.dayCellHeight)
                    .fkSelectable(
                        selected = selected,
                        onClick = { onSelect(index) },
                        role = Role.Button,
                        shape = RoundedCornerShape(FkRadius.hero),
                        pressedScale = 0.96f,
                    )
                    .background(fill)
                    .clearAndSetSemantics {
                        contentDescription = day.label
                        this.selected = selected
                        role = Role.Button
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
