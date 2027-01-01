package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.state.CaptureDraft
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkTextField
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme

/**
 * Capture: a new draft note. The draft itself lives in the ViewModel (AppUiState.Content.capture), so
 * it survives tab switches and clears only after a successful save or Reset demo. Save page is
 * disabled while the trimmed title is empty and the helper says why; the core still validates a
 * blank title as a safety net (warn toast "A page needs a title."). The Save bar is pinned above the
 * tab bar and sits above the keyboard (the app root applies the safe-drawing/IME insets).
 */
@Composable
fun CaptureScreen(
    draft: CaptureDraft,
    onTitleChange: (String) -> Unit,
    onBodyChange: (String) -> Unit,
    onSave: () -> Unit,
    isLive: Boolean = false,
    busy: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val focusManager = LocalFocusManager.current
    val noteFocus = remember { FocusRequester() }
    val canSave = draft.title.isNotBlank()
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(title = "Capture")
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = FkSpace.screen),
        ) {
            Spacer(Modifier.height(FkSpace.xs))
            FkCard {
                FkTextField(
                    value = draft.title,
                    onValueChange = onTitleChange,
                    label = "Title",
                    placeholder = "What is this about?",
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(
                        capitalization = KeyboardCapitalization.Sentences,
                        imeAction = ImeAction.Next,
                    ),
                    keyboardActions = KeyboardActions(onNext = { noteFocus.requestFocus() }),
                    helper = if (canSave) null else "Add a title to save.",
                )
                Spacer(Modifier.height(14.dp))
                FkTextField(
                    value = draft.body,
                    onValueChange = onBodyChange,
                    label = "Note",
                    placeholder = "Write the note. Each non-empty line becomes a paragraph.",
                    singleLine = false,
                    minLines = 7,
                    focusRequester = noteFocus,
                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                    helper = "Each non-empty line becomes a paragraph. It saves as a draft and opens the page.",
                )
            }
            Spacer(Modifier.height(26.dp))
        }
        Column(modifier = Modifier.fillMaxWidth().background(FkTheme.colors.bg)) {
            HorizontalDivider(thickness = 1.dp, color = FkTheme.colors.line)
            FkPrimaryButton(
                text = if (busy) "Saving…" else "Save page",
                onClick = {
                    focusManager.clearFocus()
                    onSave()
                },
                enabled = canSave && !busy,
                modifier = Modifier.fillMaxWidth().padding(horizontal = FkSpace.screen, vertical = 10.dp),
            )
        }
    }
}
