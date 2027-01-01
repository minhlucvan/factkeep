package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.Comment
import dev.factkeep.mobile.mvp.model.CommentThread
import dev.factkeep.mobile.mvp.model.PageVersionItem
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkQuietButton
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSecondaryButton
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTextActionDialog
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.components.kindLabel
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Page (screen "page"): read a page as it stands. There are NO Approve/Refuse/Later controls here —
 * a page is not a review. "Approved" pages get a green Approved chip plus the approval line; other
 * states ("Draft" / "Not approved") a neutral chip. Properties stack at large font scale.
 *
 * Comments: the heading is always Comments / Comments (N) with N = page.comments.size (the flat
 * list). Fixture pages have page.threads = [] and render exactly as before: the flat comments card
 * and nothing else. Live pages (state.connection != null) add an "Add a comment" button and, when
 * page.threads is non-empty, render comments grouped by thread: each said line in the existing
 * avatar/name/when/text style, open threads before resolved, a Resolved marker on resolved threads,
 * Reply / Resolve on open threads and Open again on resolved ones (when mayResolve). Every action
 * dispatches a live-only event and lets the core's toast report the result; nothing is optimistic.
 */
@Composable
fun PageScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val page = state.page
    val isLive = state.connection != null
    val fontScale = LocalDensity.current.fontScale
    var addComment by remember(page?.id) { mutableStateOf(false) }
    var replyThread by remember(page?.id) { mutableStateOf<CommentThread?>(null) }

    Column(modifier = modifier.fillMaxSize()) {
        // The page title is the h1; the topbar title is not a second heading.
        FkTopBar(title = "Page", onBack = { onEvent(AppEvent.Back) }, markHeading = false)
        if (page == null) {
            // Defensive only: core sets screen = "page" only with a non-null page, and Back clears both.
            Box(
                modifier = Modifier.weight(1f).fillMaxWidth().padding(horizontal = FkSpace.screen),
                contentAlignment = Alignment.Center,
            ) {
                FkEmptyState(
                    icon = FkIcon.Page,
                    title = "That page isn\u2019t here.",
                    body = "Go back to see what is still open.",
                )
            }
        } else {
            val isApproved = page.approved.startsWith("Approved")
            // MVP debt (same class as Swift): the core sets a page's summary to its first body
            // paragraph; do not print the leading paragraph twice. When they are equal the summary is
            // omitted and all body paragraphs (leading + later) render after the property card.
            val summaryDuplicatesBody = page.summary.trim() == (page.body.firstOrNull() ?: "").trim()
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = FkSpace.section),
            ) {
                Spacer(Modifier.height(FkSpace.xxs))
                Row(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    FkChip(text = kindLabel(page.kind), tint = FkTheme.colors.grey)
                    if (isApproved) {
                        FkChip(text = "Approved", tint = FkTheme.colors.green, icon = FkIcon.Check)
                    } else {
                        FkChip(text = page.approved.ifBlank { "Draft" }, tint = FkTheme.colors.grey)
                    }
                }
                if (isApproved && page.approved.isNotBlank()) {
                    Spacer(Modifier.height(6.dp))
                    Text(text = page.approved, style = FkType.meta, color = FkTheme.colors.soft)
                }
                Spacer(Modifier.height(FkSpace.sm))
                Text(
                    text = page.title,
                    style = FkType.detailTitle,
                    color = FkTheme.colors.ink,
                    modifier = Modifier.semantics { heading() },
                )
                Spacer(Modifier.height(6.dp))
                Text(text = "${page.author} · ${page.updated}", style = FkType.meta, color = FkTheme.colors.soft)
                if (isLive) {
                    // Live only: the editor entry after the author/approved line, before the summary/body.
                    // Fixture pages render exactly as before (no button).
                    Spacer(Modifier.height(FkSpace.header))
                    EditPageButton(onClick = { if (!busy) onEvent(AppEvent.EditPage) }, enabled = !busy)
                }
                if (page.summary.isNotBlank() && !summaryDuplicatesBody) {
                    Spacer(Modifier.height(FkSpace.sm))
                    Text(text = page.summary, style = FkType.body, color = FkTheme.colors.soft)
                }

                if (page.properties.isNotEmpty()) {
                    Spacer(Modifier.height(FkSpace.lg))
                    FkCard {
                        page.properties.forEachIndexed { index, property ->
                            if (index > 0) {
                                Spacer(Modifier.height(FkSpace.header))
                                HorizontalDivider(thickness = 1.dp, color = FkTheme.colors.line)
                                Spacer(Modifier.height(FkSpace.header))
                            }
                            if (fontScale > 1.5f) {
                                // Narrow/large text: stack name above value instead of truncating values.
                                Text(text = property.name, style = FkType.label, color = FkTheme.colors.soft)
                                Spacer(Modifier.height(2.dp))
                                Text(text = property.value, style = FkType.body, color = FkTheme.colors.ink)
                            } else {
                                Row(verticalAlignment = Alignment.Top) {
                                    Text(
                                        text = property.name,
                                        style = FkType.label,
                                        color = FkTheme.colors.soft,
                                        modifier = Modifier.width(104.dp),
                                    )
                                    Spacer(Modifier.width(FkSpace.sm))
                                    Text(
                                        text = property.value,
                                        style = FkType.body,
                                        color = FkTheme.colors.ink,
                                        modifier = Modifier.weight(1f),
                                    )
                                }
                            }
                        }
                    }
                }

                if (page.body.isNotEmpty()) {
                    Spacer(Modifier.height(FkSpace.lg))
                    page.body.forEachIndexed { index, paragraph ->
                        if (index > 0) Spacer(Modifier.height(FkSpace.sm))
                        Text(text = paragraph, style = FkType.body, color = FkTheme.colors.ink)
                    }
                }

                Spacer(Modifier.height(FkSpace.section))
                FkSectionHeading(text = if (page.comments.isEmpty()) "Comments" else "Comments (${page.comments.size})")
                Spacer(Modifier.height(FkSpace.header))
                // Round-18 follow-up: ONE Comments card (threads or the flat list or No comments yet.)
                // with Add a comment as a quiet pencil + chevron row inside the card (live only).
                // Thread blocks are separated by inset hairlines; no card nested inside a card.
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    when {
                        page.threads.isNotEmpty() -> {
                            page.threads.forEachIndexed { index, thread ->
                                if (index > 0) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                                ThreadCard(
                                    thread = thread,
                                    busy = busy,
                                    fontScale = fontScale,
                                    onReply = { if (!busy) replyThread = thread },
                                    onResolve = { if (!busy) onEvent(AppEvent.ThreadResolve(thread.id)) },
                                    onReopen = { if (!busy) onEvent(AppEvent.ThreadReopen(thread.id)) },
                                )
                            }
                        }
                        page.comments.isEmpty() -> {
                            Text(
                                text = "No comments yet.",
                                style = FkType.body,
                                color = FkTheme.colors.soft,
                                modifier = Modifier.padding(horizontal = FkSpace.md, vertical = 14.dp),
                            )
                        }
                        else -> {
                            page.comments.forEachIndexed { index, comment ->
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = FkSpace.md, vertical = 12.dp),
                                ) {
                                    CommentLine(comment = comment)
                                }
                                if (index != page.comments.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                            }
                        }
                    }
                    if (isLive) {
                        FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        AddCommentRow(onClick = { if (!busy) addComment = true }, enabled = !busy)
                    }
                }

                // Live only: page.history is empty for fixture pages (and fixture has no connection),
                // so fixture pages render without a History section.
                if (isLive && page.history.isNotEmpty()) {
                    Spacer(Modifier.height(FkSpace.section))
                    FkSectionHeading(text = "History (${page.history.size})")
                    Spacer(Modifier.height(FkSpace.header))
                    FkCard(contentPadding = PaddingValues(0.dp)) {
                        page.history.forEachIndexed { index, entry ->
                            PageHistoryRow(entry = entry)
                            if (index != page.history.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                        }
                    }
                }
            }
        }
    }

    if (isLive && page != null) {
        if (addComment) {
            FkTextActionDialog(
                title = "Add a comment",
                intro = "Add a comment to this page. It starts a new thread.",
                fieldLabel = "Comment",
                placeholder = "Write a comment",
                helper = "Your comment starts a new thread on this page.",
                confirmLabel = "Post",
                onConfirm = { text ->
                    addComment = false
                    if (!busy) onEvent(AppEvent.PageComment(text))
                },
                onDismiss = { addComment = false },
            )
        }
        val target = replyThread
        if (target != null) {
            val author = threadAuthor(target)
            FkTextActionDialog(
                title = "Reply",
                intro = "Replying to $author. Your reply is added to this thread.",
                fieldLabel = "Reply",
                placeholder = "Write a reply",
                helper = "Your reply is added to this thread.",
                confirmLabel = "Reply",
                onConfirm = { text ->
                    replyThread = null
                    if (!busy) onEvent(AppEvent.ThreadReply(target.id, text))
                },
                onDismiss = { replyThread = null },
            )
        }
    }
}

/** The first author of a thread ("someone" when a thread has no said lines yet). */
private fun threadAuthor(thread: CommentThread): String =
    thread.said.firstOrNull()?.by?.trim()?.takeIf { it.isNotEmpty() } ?: "someone"

/**
 * The quiet Add a comment row inside the Comments card (round-18 follow-up; live only): pencil 16 +
 * Add a comment 15/600 ink + soft chevron, 48 dp min height, one labelled button node
 * (contentDescription "Add a comment", Button role, action hint "Add a comment"), pressed wash.
 */
@Composable
private fun AddCommentRow(onClick: () -> Unit, enabled: Boolean, modifier: Modifier = Modifier) {
    val shape = RoundedCornerShape(FkRadius.input)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = "Add a comment", shape = shape, pressedScale = 0.985f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = "Add a comment"
                role = Role.Button
                if (!enabled) disabled()
            }
            .padding(horizontal = FkSpace.md, vertical = 13.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        FkIconDraw(icon = FkIcon.Pencil, tint = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft, size = 16.dp)
        Text(
            text = "Add a comment",
            style = FkType.quiet,
            color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft,
            modifier = Modifier.weight(1f),
        )
        FkIconDraw(icon = FkIcon.ChevronRight, tint = FkTheme.colors.soft, size = 14.dp)
    }
}

/**
 * One thread: optional Resolved marker, its said lines in the existing comment style, then the
 * actions for its state. Open: Reply (+ Resolve when mayResolve). Resolved: Open again (when
 * mayResolve). Actions stack at large font scale; each is a 48 dp target with a distinct
 * contentDescription naming the thread's first author (Reply to Ana / Resolve thread started by
 * Ana / Open thread started by Ana again), because a page can have several threads.
 */
@Composable
private fun ThreadCard(
    thread: CommentThread,
    busy: Boolean,
    fontScale: Float,
    onReply: () -> Unit,
    onResolve: () -> Unit,
    onReopen: () -> Unit,
) {
    val author = threadAuthor(thread)
    val canResolve = thread.mayResolve
    Column(modifier = Modifier.fillMaxWidth().padding(horizontal = FkSpace.md, vertical = 12.dp)) {
        if (thread.resolved) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                FkChip(text = "Resolved", tint = FkTheme.colors.green, icon = FkIcon.Check)
                if (thread.whenLabel.isNotBlank()) {
                    Spacer(Modifier.width(FkSpace.xs))
                    Text(text = thread.whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
                }
            }
            Spacer(Modifier.height(FkSpace.header))
        }
        if (thread.said.isEmpty()) {
            Text(text = "No text in this thread yet.", style = FkType.body, color = FkTheme.colors.soft)
        } else {
            thread.said.forEachIndexed { index, comment ->
                if (index > 0) {
                    Spacer(Modifier.height(FkSpace.header))
                    HorizontalDivider(thickness = 1.dp, color = FkTheme.colors.line)
                    Spacer(Modifier.height(FkSpace.header))
                }
                CommentLine(comment = comment)
            }
        }
        if (thread.resolved) {
            if (canResolve) {
                Spacer(Modifier.height(FkSpace.sm))
                ThreadAction(
                    label = "Open again",
                    contentDescription = "Open thread started by $author again",
                    onClick = onReopen,
                    enabled = !busy,
                    modifier = if (fontScale > 1.3f) Modifier.fillMaxWidth() else Modifier,
                )
            }
        } else {
            Spacer(Modifier.height(FkSpace.sm))
            if (fontScale > 1.3f) {
                Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    ThreadAction(
                        label = "Reply",
                        contentDescription = "Reply to $author",
                        onClick = onReply,
                        enabled = !busy,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    if (canResolve) {
                        ThreadAction(
                            label = "Resolve",
                            contentDescription = "Resolve thread started by $author",
                            onClick = onResolve,
                            enabled = !busy,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            } else {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    ThreadAction(
                        label = "Reply",
                        contentDescription = "Reply to $author",
                        onClick = onReply,
                        enabled = !busy,
                    )
                    if (canResolve) {
                        ThreadAction(
                            label = "Resolve",
                            contentDescription = "Resolve thread started by $author",
                            onClick = onResolve,
                            enabled = !busy,
                        )
                    }
                }
            }
        }
    }
}

/** One said line (existing fixture/live comment style): avatar initial, by, when, then the text. */
@Composable
private fun CommentLine(comment: Comment) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(
            modifier = Modifier
                .size(FkSizeAvatar)
                .clip(CircleShape)
                .background(FkTheme.colors.grey)
                .clearAndSetSemantics {},
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = comment.by.firstOrNull()?.uppercase() ?: "?",
                style = FkType.chip,
                color = FkTheme.colors.ink,
            )
        }
        Spacer(Modifier.width(FkSpace.header))
        Column(modifier = Modifier.weight(1f)) {
            Text(text = comment.by, style = FkType.label, color = FkTheme.colors.ink)
            Text(text = comment.whenLabel, style = FkType.meta, color = FkTheme.colors.soft)
        }
    }
    Spacer(Modifier.height(FkSpace.xs))
    Text(text = comment.text, style = FkType.body, color = FkTheme.colors.ink)
}

/**
 * Compact 48 dp thread action. Visible text stays short ("Reply", "Resolve", "Open again") while
 * the clickable node's contentDescription is the distinct label (e.g. "Reply to Ana") — the same
 * pattern as the waiting rows, so uiautomator/TalkBack see one labelled button per thread.
 */
@Composable
private fun ThreadAction(
    label: String,
    contentDescription: String,
    onClick: () -> Unit,
    enabled: Boolean,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(FkRadius.chip)
    Box(
        modifier = modifier
            .heightIn(min = 48.dp)
            .clip(shape)
            .background(if (enabled) FkTheme.colors.grey else FkTheme.colors.side)
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = contentDescription, shape = shape, pressedScale = 0.97f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                this.contentDescription = contentDescription
                role = Role.Button
                if (!enabled) disabled()
            }
            .padding(horizontal = 14.dp, vertical = 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(text = label, style = FkType.buttonSmall, color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft)
    }
}

/** "Version N" for one save, "Versions A–B" when the server merged a same-author burst (from < version). */
internal fun pageHistoryTitle(version: Int, from: Int): String =
    if (from == version) "Version $version" else "Versions $from\u2013$version"

/** The soft meta line under a history row: "by <by> · <when> · from <folder>" with empty parts omitted. */
internal fun pageHistoryMeta(entry: PageVersionItem): String {
    val parts = ArrayList<String>()
    val by = entry.by.trim()
    if (by.isNotEmpty()) parts.add("by $by")
    val whenLabel = entry.whenLabel.trim()
    if (whenLabel.isNotEmpty()) parts.add(whenLabel)
    val folder = entry.folder.trim()
    if (folder.isNotEmpty()) parts.add("from $folder")
    return parts.joinToString(" · ")
}

/**
 * One accessibility label per history row, read as a sentence: "Version 2, current. by Ana, just
 * now." / "Version 1. by writer, just now, from handbook." (the Current chip and meta in words).
 */
internal fun pageHistoryLabel(entry: PageVersionItem): String {
    val title = pageHistoryTitle(entry.version, entry.from) + if (entry.current) ", current" else ""
    val spoken = ArrayList<String>()
    val by = entry.by.trim()
    if (by.isNotEmpty()) spoken.add("by $by")
    val whenLabel = entry.whenLabel.trim()
    if (whenLabel.isNotEmpty()) spoken.add(whenLabel)
    val folder = entry.folder.trim()
    if (folder.isNotEmpty()) spoken.add("from $folder")
    return if (spoken.isEmpty()) "$title." else "$title. ${spoken.joinToString(", ")}."
}

/**
 * One read-only history row: "Version N" (or "Versions A–B"), a small Current chip when this is the
 * page's current version, and the soft meta line. Static single node labelled as a sentence, ≥ 48 dp,
 * no chevron, never tappable.
 */
@Composable
internal fun PageHistoryRow(
    entry: PageVersionItem,
    modifier: Modifier = Modifier,
) {
    val title = pageHistoryTitle(entry.version, entry.from)
    val meta = pageHistoryMeta(entry)
    val label = pageHistoryLabel(entry)
    Row(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .clearAndSetSemantics { contentDescription = label }
            .padding(horizontal = FkSpace.md, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(text = title, style = FkType.rowTitle, color = FkTheme.colors.ink)
                if (entry.current) {
                    FkChip(text = "Current", tint = FkTheme.colors.green)
                }
            }
            if (meta.isNotEmpty()) {
                Spacer(Modifier.height(FkSpace.xxs))
                Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
    }
}

/**
 * Live-only "Edit page" button (round-18 addendum §3): a compact secondary button hugging its content,
 * left-aligned beside the meta — 44 high, 1 px line border, radius 12, pencil icon + label. One
 * clickable node with contentDescription "Edit page", role Button and action hint "Edit page" (same
 * single-node pattern as the thread actions / All tasks, so uiautomator and TalkBack see one
 * clickable, labelled button).
 */
@Composable
private fun EditPageButton(
    onClick: () -> Unit,
    enabled: Boolean,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(FkRadius.button)
    Box(
        modifier = modifier
            .heightIn(min = 44.dp)
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = "Edit page", shape = shape, pressedScale = 0.985f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = "Edit page"
                role = Role.Button
                if (!enabled) disabled()
            },
        contentAlignment = Alignment.Center,
    ) {
        Row(
            modifier = Modifier
                .heightIn(min = 44.dp)
                .clip(shape)
                .background(FkTheme.colors.side)
                .border(1.dp, FkTheme.colors.line, shape)
                .padding(horizontal = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            FkIconDraw(icon = FkIcon.Pencil, tint = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft, size = 15.dp)
            Text(text = "Edit page", style = FkType.buttonSmall, color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft)
        }
    }
}

private val FkSizeAvatar = FkSize.iconTileSmall
