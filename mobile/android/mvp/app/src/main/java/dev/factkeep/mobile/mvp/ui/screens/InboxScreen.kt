package dev.factkeep.mobile.mvp.ui.screens

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.WaitingRow
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Inbox (round-18 addendum §3): top bar "Inbox" only, the "{n} waiting" caption, the full waiting
 * queue in one card (same row component as Today, inset hairlines), empty state in a quiet card.
 * Tap targets and labels unchanged; the tab bar is the way back.
 */
@Composable
fun InboxScreen(
    state: AppState,
    onEvent: (AppEvent) -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier.fillMaxSize()) {
        FkTopBar(title = "Inbox")
        if (state.waiting.isEmpty()) {
            Box(
                modifier = Modifier.weight(1f).fillMaxWidth().padding(horizontal = FkSpace.screen, vertical = 8.dp),
                contentAlignment = Alignment.Center,
            ) {
                FkCard {
                    FkEmptyState(
                        icon = FkIcon.Tray,
                        title = "Nothing waits for you",
                        body = "Your agents ask when they need you.",
                    )
                }
            }
        } else {
            Column(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = FkSpace.screen)
                    .padding(bottom = 26.dp),
            ) {
                Spacer(Modifier.height(FkSpace.xs))
                Text(text = "${state.waitingCount} waiting", style = FkType.caption, color = FkTheme.colors.soft)
                Spacer(Modifier.height(FkSpace.sm))
                FkCard(contentPadding = PaddingValues(0.dp)) {
                    state.waiting.forEachIndexed { index, item ->
                        WaitingRow(item = item, onClick = { onEvent(AppEvent.OpenItem(item.id)) })
                        if (index != state.waiting.lastIndex) FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                    }
                }
            }
        }
    }
}
