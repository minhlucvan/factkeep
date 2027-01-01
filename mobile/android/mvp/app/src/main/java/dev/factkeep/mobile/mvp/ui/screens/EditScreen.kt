package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkTextField
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/** The helper under the Markdown body field (view-owned copy, same in every editor state). */
const val EDIT_BODY_HELPER: String = "The body is Markdown. Every save keeps an older version."

/** The soft "Based on version N" line: the version the editor was opened at, sent back as saw. */
internal fun editBasedOn(version: Int): String = "Based on version $version"

/** Save is enabled only when the trimmed title is non-empty (the core trims the title too). */
internal fun editCanSave(title: String): Boolean = title.trim().isNotEmpty()

/** The title sent to the core: trimmed (an empty title never saves; the core rejects it with a warn). */
internal fun editTitleToSave(title: String): String = title.trim()

/** The primary button text: "Save page", or "Saving…" while the live save is in flight. */
internal fun editSaveButtonText(busy: Boolean): String = if (busy) "Saving…" else "Save page"

/** The Title field helper: a hint while blank, none once there is a title. */
internal fun editTitleHelper(title: String): String? = if (editCanSave(title)) null else "Add a title to save."

/**
 * Edit page (screen "edit", live only): the whole-Markdown editor for the open page, drawn from
 * state.edit (key, title, raw stored body, version read when it opened).
 *
 * The draft (title + body) is LOCAL state, rememberSaveable-keyed by edit.key + edit.version, so it
 * survives recomposition after a conflict/failure (the core keeps screen "edit" and the same edit)
 * and resets when a newer edit opens (new version) or when the editor is entered again. Save page
 * dispatches SaveEdit(trimmed title, body); the core does the version-checked POST and owns the
 * outcome: success returns to the page (new title/body + History, toast); "both" conflict or another
 * failure keeps the editor and shows a warn toast; the draft stays. Back cancels (core: page, edit
 * None, cached page kept). No optimistic UI, no raw hex, dark/light tokens only.
 */
@Composable
fun EditScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val edit = state.edit
    val isLive = state.connection != null
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(
            title = "Edit page",
            onBack = { onEvent(AppEvent.Back) },
        )
        if (edit == null) {
            // Defensive only: the core sets screen "edit" only with a non-null edit, and Back clears both.
            Box(
                modifier = Modifier.weight(1f).fillMaxWidth().padding(horizontal = FkSpace.screen),
                contentAlignment = Alignment.Center,
            ) {
                FkEmptyState(
                    icon = FkIcon.Pencil,
                    title = "Nothing is being edited.",
                    body = "Go back to the page and choose Edit page.",
                )
            }
        } else {
            var title by rememberSaveable(edit.key, edit.version) { mutableStateOf(edit.title) }
            var body by rememberSaveable(edit.key, edit.version) { mutableStateOf(edit.body) }
            val focusManager = LocalFocusManager.current
            val canSave = editCanSave(title) && !busy
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = 8.dp),
            ) {
                Spacer(Modifier.height(FkSpace.xs))
                Text(
                    text = editBasedOn(edit.version),
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                )
                Spacer(Modifier.height(FkSpace.sm))
                FkCard {
                FkTextField(
                    value = title,
                    onValueChange = { title = it },
                    label = "Title",
                    placeholder = "What is this about?",
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(
                        capitalization = KeyboardCapitalization.Sentences,
                        imeAction = ImeAction.Next,
                    ),
                    helper = editTitleHelper(title),
                )
                Spacer(Modifier.height(FkSpace.md))
                FkTextField(
                    value = body,
                    onValueChange = { body = it },
                    label = "Body (Markdown)",
                    placeholder = "Write the page in Markdown",
                    singleLine = false,
                    minLines = 8,
                    keyboardOptions = KeyboardOptions(
                        capitalization = KeyboardCapitalization.Sentences,
                    ),
                    helper = EDIT_BODY_HELPER,
                )
                }
                Spacer(Modifier.height(26.dp))
            }
            Column(modifier = Modifier.fillMaxWidth().background(FkTheme.colors.bg)) {
                HorizontalDivider(thickness = 1.dp, color = FkTheme.colors.line)
                FkPrimaryButton(
                    text = editSaveButtonText(busy),
                    onClick = {
                        focusManager.clearFocus()
                        if (editCanSave(title) && !busy) {
                            onEvent(AppEvent.SaveEdit(editTitleToSave(title), body))
                        }
                    },
                    enabled = canSave,
                    modifier = Modifier.fillMaxWidth().padding(horizontal = FkSpace.screen, vertical = 10.dp),
                )
            }
        }
    }
}
