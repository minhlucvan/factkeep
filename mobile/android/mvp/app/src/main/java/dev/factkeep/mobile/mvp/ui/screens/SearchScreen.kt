package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.SearchResultItem
import dev.factkeep.mobile.mvp.model.SearchState
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkTextField
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Search (screen "search", live only): one query field + Search button and the server's results.
 *
 * The field is local while typing and is synced from state.search.query whenever the screen
 * (re)appears or the core's query changes — so Back from a result page returns to the same query and
 * results without a refetch, and a completed find trims the field to the searched words. Submitting
 * dispatches Find(trimmed); a blank field disables the button (the core would clear results without a
 * request). Rows come from state.search.results in server order and dispatch OpenPage(key) on tap; the
 * core's Back returns here with the results intact. No optimistic UI: the summary and rows are drawn
 * from state.search only; while a find is in flight the button reads "Searching…" and rows/actions
 * are not tappable.
 */
@Composable
fun SearchScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val search = state.search
    val isLive = state.connection != null
    val focusManager = LocalFocusManager.current
    var query by remember { mutableStateOf(search?.query.orEmpty()) }
    // Seed/sync from the core: first entry, Back from a result page, or a completed find.
    LaunchedEffect(search?.query) { query = search?.query.orEmpty() }
    val trimmed = query.trim()
    val canSearch = trimmed.isNotEmpty() && !busy
    fun submit() {
        if (canSearch) {
            focusManager.clearFocus()
            onEvent(AppEvent.Find(trimmed))
        }
    }

    Column(modifier = modifier.fillMaxSize()) {
        // The topbar title is the screen heading (there is no in-content h1 on Search).
        FkTopBar(title = "Search", onBack = { onEvent(AppEvent.Back) })
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = FkSpace.screen)
                .padding(bottom = FkSpace.section),
        ) {
            Spacer(Modifier.height(FkSpace.xs))
            FkTextField(
                value = query,
                onValueChange = { query = it },
                label = "Search pages",
                placeholder = "Words to find",
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { submit() }),
            )
            Spacer(Modifier.height(FkSpace.header))
            FkPrimaryButton(
                text = if (busy) "Searching…" else "Search",
                onClick = { submit() },
                enabled = canSearch,
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(14.dp))
            Text(
                text = searchSummary(search),
                style = FkType.summary,
                color = FkTheme.colors.soft,
                modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            )
            val results = search?.results.orEmpty()
            if (results.isNotEmpty()) {
                Spacer(Modifier.height(FkSpace.header))
                results.forEachIndexed { index, result ->
                    if (index > 0) Spacer(Modifier.height(FkSpace.header))
                    SearchResultCard(
                        result = result,
                        onClick = { if (!busy) onEvent(AppEvent.OpenPage(result.key)) },
                    )
                }
            }
        }
    }
}

/**
 * Summary / empty copy for the query the results belong to (state.search, not the draft text):
 * empty query -> "Type a word."; no results -> the web's no-match sentence; results -> "N page(s)"
 * or, when the server's total exceeds the rows returned, "The best N of M pages".
 */
internal fun searchSummary(search: SearchState?): String = when {
    search == null || search.query.isBlank() -> "Type a word."
    search.results.isEmpty() -> "No page has these words. Try fewer, or another one."
    search.total > search.results.size -> {
        val pages = if (search.total == 1L) "page" else "pages"
        "The best ${search.results.size} of ${search.total} $pages"
    }
    else -> {
        val n = search.results.size
        "$n ${if (n == 1) "page" else "pages"}"
    }
}

/**
 * One result: a full-width card (title semibold, matching line soft unless blank/equal to the title,
 * meta "by · when" with empty parts omitted) and the whole card is one 48 dp button labelled
 * "Open <title>" plus the matching line and meta when present (uiautomator/TalkBack see one node).
 */
@Composable
private fun SearchResultCard(
    result: SearchResultItem,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(FkRadius.card)
    val title = result.title.trim()
    val line = result.line.trim()
    val hasLine = line.isNotEmpty() && line != title
    val meta = listOf(result.by.trim(), result.whenLabel.trim()).filter { it.isNotEmpty() }.joinToString(" · ")
    val spoken = buildString {
        append("Open $title")
        if (hasLine) append(". ${line.trimEnd('.')}")
        if (meta.isNotEmpty()) append(". $meta")
    }
    Column(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .clip(shape)
            .background(FkTheme.colors.side)
            .border(1.dp, FkTheme.colors.line, shape)
            .fkClickable(onClick = onClick, onClickLabel = "Opens page", shape = shape, pressedScale = 0.985f)
            .clearAndSetSemantics {
                contentDescription = spoken
                role = Role.Button
            }
            .padding(horizontal = FkSpace.md, vertical = 14.dp),
    ) {
        Text(text = title, style = FkType.rowTitle, color = FkTheme.colors.ink)
        if (hasLine) {
            Spacer(Modifier.height(FkSpace.xxs))
            Text(text = line, style = FkType.summary, color = FkTheme.colors.soft)
        }
        if (meta.isNotEmpty()) {
            Spacer(Modifier.height(6.dp))
            Text(text = meta, style = FkType.meta, color = FkTheme.colors.soft)
        }
    }
}
