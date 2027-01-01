package dev.factkeep.mobile.mvp

import android.util.Log
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.model.Connection
import dev.factkeep.mobile.mvp.state.AppUiState
import dev.factkeep.mobile.mvp.state.AppViewModel
import dev.factkeep.mobile.mvp.ui.components.FkConfirmDialog
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkSecondaryButton
import dev.factkeep.mobile.mvp.ui.components.FkTabBar
import dev.factkeep.mobile.mvp.ui.components.FkToast
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.screens.CaptureScreen
import dev.factkeep.mobile.mvp.ui.screens.END_KEY_BODY
import dev.factkeep.mobile.mvp.ui.screens.END_KEY_CONFIRM
import dev.factkeep.mobile.mvp.ui.screens.EditScreen
import dev.factkeep.mobile.mvp.ui.screens.GraphScreen
import dev.factkeep.mobile.mvp.ui.screens.InboxScreen
import dev.factkeep.mobile.mvp.ui.screens.JournalScreen
import dev.factkeep.mobile.mvp.ui.screens.MembersScreen
import dev.factkeep.mobile.mvp.ui.screens.PageScreen
import dev.factkeep.mobile.mvp.ui.screens.ReviewScreen
import dev.factkeep.mobile.mvp.ui.screens.SearchScreen
import dev.factkeep.mobile.mvp.ui.screens.DevicesScreen
import dev.factkeep.mobile.mvp.ui.screens.SIGN_OUT_DEVICE_BODY
import dev.factkeep.mobile.mvp.ui.screens.SIGN_OUT_DEVICE_CONFIRM
import dev.factkeep.mobile.mvp.ui.screens.SIGN_OUT_DEVICE_TITLE
import dev.factkeep.mobile.mvp.ui.screens.SettingsScreen
import dev.factkeep.mobile.mvp.ui.screens.TaskScreen
import dev.factkeep.mobile.mvp.ui.screens.TasksScreen
import dev.factkeep.mobile.mvp.ui.screens.TodayScreen
import dev.factkeep.mobile.mvp.ui.screens.TrustScreen
import dev.factkeep.mobile.mvp.ui.screens.endKeyConfirmTitle
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType
import dev.factkeep.mobile.mvp.ui.tree.UiAction
import dev.factkeep.mobile.mvp.ui.tree.UiTreeScreen
import dev.factkeep.mobile.mvp.ui.web.WebAppScreen
import kotlinx.coroutines.delay

/** Blocking live surfaces: no workspace data is shown behind them. */
private enum class LiveBlock { SignedOut, FirstLoad }

/** Screens rendered from the Rust UiTree in phase 2a. Everything else stays legacy. */
private val TREE_SCREENS = setOf("today", "devices")

/** Shell-owned confirm dialogs opened by UiTree dialog intents (the tree overlay is ignored). */
private sealed interface TreeDialog {
    data class EndKey(val id: String, val name: String) : TreeDialog
    data object SignOut : TreeDialog
    data object Reset : TreeDialog
}

/**
 * App root. Draws the core's AppState: Today, Inbox, Capture, Settings tabs; Review and Page pushed
 * over the current tab. The tab bar stays visible on every screen (also on Review/Page), so a tab is
 * always a way back to a root. System Back on Review/Page dispatches the core back event.
 *
 * Fixture mode (state.connection == null) is unchanged. Live mode (connection != null) additionally
 * shows: a blocking signed-out screen, a blocking first-load error, or — after at least one good
 * load — an error banner with Retry while keeping the last loaded workspace on screen. The Live chip
 * in each topbar and the Live server section in Settings keep the two modes from being confused.
 */
@Composable
fun FactkeepApp(
    viewModel: AppViewModel = viewModel(),
    modifier: Modifier = Modifier,
    uiTree: Boolean = false,
) {
    val uiState by viewModel.uiState.collectAsStateWithLifecycle()
    val content = uiState as? AppUiState.Content
    val screen = content?.state?.screen
    val toast = content?.state?.toast

    // Phase-2a walking skeleton: with the debug ui_tree flag on, Today and Devices render from the
    // Rust UiTree (uiJson). Every other screen and every legacy-shaped answer keeps the legacy view.
    // Only Today and Devices are migrated in phase 2a: Settings and every other screen stay legacy,
    // even though uiJson("{}") also returns a golden-shaped tree for Settings.
    val treeActive = uiTree && content != null &&
        content.state.screen in TREE_SCREENS &&
        content.tree?.tree?.screen == content.state.screen
    var treeDialog by remember { mutableStateOf<TreeDialog?>(null) }
    // A tree dialog is shell state: dismiss it when the screen changes, like the legacy screen dialogs.
    LaunchedEffect(screen) { treeDialog = null }
    val onTreeAction: (UiAction) -> Unit = { action ->
        when (action.id) {
            "requestEndKey" -> {
                val id = action.string("id")
                val name = action.string("name")
                if (!id.isNullOrBlank() && name != null) {
                    treeDialog = TreeDialog.EndKey(id = id, name = name)
                } else {
                    Log.w("FactkeepUiTree", "requestEndKey without id/name ignored")
                }
            }
            "requestSignOut" -> treeDialog = TreeDialog.SignOut
            "requestReset" -> treeDialog = TreeDialog.Reset
            else -> viewModel.onTreeAction(action)
        }
    }

    // Core-authored toast auto-dismiss: 4 s for ok/info, 5 s for warn; a new toast replaces the old one.
    LaunchedEffect(toast) {
        if (toast != null) {
            delay(if (toast.kind == "warn") 5_000L else 4_000L)
            viewModel.onEvent(AppEvent.ClearToast)
        }
    }

    // System Back on Search/Journal/Graph/Members/Trust behaves like their Back buttons (returns to
    // the root tab and clears that screen); Back on a Page reached from Search/Journal/Graph returns
    // to that screen (the core enforces this; Members and Trust are read-only and never open a page).
    BackHandler(enabled = screen == "item" || screen == "page" || screen == "search" || screen == "journal" || screen == "graph" || screen == "members" || screen == "trust" || screen == "tasks" || screen == "task" || screen == "edit" || screen == "devices") {
        viewModel.onEvent(AppEvent.Back)
    }

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(FkTheme.colors.bg)
            .windowInsetsPadding(WindowInsets.safeDrawing),
    ) {
        when (val state = uiState) {
            AppUiState.Loading -> FkLoadingScreen()
            is AppUiState.Error -> FkErrorScreen(message = state.message, onRetry = viewModel::retry)
            // Round 21: the live workspace opens in the current web app inside the WebView shell.
            // Fixture mode, the native live screens and the signed-out block stay native as before.
            is AppUiState.Web -> WebAppScreen(
                state = state,
                onRetry = viewModel::retryWeb,
                onChangeServer = viewModel::changeServerFromWeb,
                onNativeScreens = viewModel::openNativeScreens,
                onSignOut = viewModel::signOutWeb,
                onWebPageSeen = viewModel::onWebPageSeen,
                onSignInPageSeen = viewModel::onSignInPageSeen,
                onWebLocation = viewModel::onWebLocation,
            )
            is AppUiState.Content -> {
                val connection = state.state.connection
                val block = liveBlockFor(connection)
                if (block != null && connection != null) {
                    FkLiveBlockScreen(
                        block = block,
                        connection = connection,
                        onRetry = viewModel::reloadLive,
                        onDisconnect = viewModel::disconnect,
                        busy = state.busy,
                    )
                } else {
                    Column(modifier = Modifier.fillMaxSize()) {
                        // The tree renders its own banner when it has one; the shell banner stays for legacy screens.
                        if (connection != null && connection.status != "ready" && connection.lastSync != null && !treeActive) {
                            FkLiveBanner(connection = connection, busy = state.busy, onRetry = viewModel::reloadLive)
                        }
                        AnimatedContent(
                            targetState = state,
                            contentKey = { it.state.screen },
                            transitionSpec = {
                                val enteringDetail = targetState.state.screen == "item" || targetState.state.screen == "page"
                                if (enteringDetail) {
                                    (fadeIn(tween(250, easing = FastOutSlowInEasing)) +
                                        slideInHorizontally(tween(250, easing = FastOutSlowInEasing)) { it / 3 }) togetherWith
                                        fadeOut(tween(160))
                                } else {
                                    (fadeIn(tween(220)) +
                                        slideInHorizontally(tween(220, easing = FastOutSlowInEasing)) { -it / 6 }) togetherWith
                                        fadeOut(tween(160))
                                }
                            },
                            label = "screen",
                            modifier = Modifier.weight(1f).fillMaxWidth(),
                        ) { current ->
                            // 'current' is the whole Content, so an outgoing screen keeps its old state during
                            // a push/pop (Review still has its item while Today fades in, and vice versa).
                            val stateNow = current.state
                            val currentTree = if (uiTree && stateNow.screen in TREE_SCREENS) {
                                current.tree?.tree?.takeIf { it.screen == stateNow.screen }
                            } else {
                                null
                            }
                            if (currentTree != null) {
                                UiTreeScreen(
                                    tree = currentTree,
                                    busy = current.busy,
                                    onAction = onTreeAction,
                                )
                            } else when (stateNow.screen) {
                                "inbox" -> InboxScreen(state = stateNow, onEvent = viewModel::onEvent)
                                "capture" -> CaptureScreen(
                                    draft = current.capture,
                                    onTitleChange = viewModel::onTitleChange,
                                    onBodyChange = viewModel::onBodyChange,
                                    onSave = viewModel::submitCapture,
                                    isLive = current.live,
                                    busy = current.busy,
                                )
                                "settings" -> SettingsScreen(
                                    state = stateNow,
                                    engineName = viewModel.engineName,
                                    connect = current.connect,
                                    onConnectAddressChange = viewModel::onConnectAddressChange,
                                    onConnectKeyChange = viewModel::onConnectKeyChange,
                                    onConnect = viewModel::connect,
                                    onReload = viewModel::reloadLive,
                                    onDisconnect = viewModel::disconnect,
                                    onEvent = viewModel::onEvent,
                                    onOpenWeb = viewModel::openWebApp,
                                    busy = current.busy,
                                )
                                "item" -> ReviewScreen(
                                    state = stateNow,
                                    onEvent = viewModel::onEvent,
                                    onRefuseWithReason = { id, reason -> viewModel.onEvent(AppEvent.RefuseWithReason(id, reason)) },
                                    busy = current.busy,
                                )
                                "page" -> PageScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "search" -> SearchScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "journal" -> JournalScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "graph" -> GraphScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "members" -> MembersScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "trust" -> TrustScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "tasks" -> TasksScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "task" -> TaskScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "edit" -> EditScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                "devices" -> DevicesScreen(state = stateNow, onEvent = viewModel::onEvent, busy = current.busy)
                                else -> TodayScreen(state = stateNow, onEvent = viewModel::onEvent)
                            }
                        }
                        // Tree tabbar (selected/badge) when the tree screen renders; legacy state otherwise.
                        val treeTabbar = if (treeActive) state.tree?.tree?.tabbar else null
                        FkTabBar(
                            selectedTab = if (treeTabbar != null) treeTabbar.selected else state.state.tab,
                            waitingCount = if (treeTabbar != null) (treeTabbar.badge ?: 0) else state.state.waitingCount,
                            onTab = { tab ->
                                if (treeActive) {
                                    viewModel.onTreeAction(UiAction("tab", mapOf("tab" to tab)))
                                } else {
                                    viewModel.onEvent(AppEvent.Tab(tab))
                                }
                            },
                        )
                    }
                    FkToast(
                        toast = state.state.toast,
                        onDismiss = { viewModel.onEvent(AppEvent.ClearToast) },
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .padding(start = FkSpace.screen, end = FkSpace.screen, bottom = FkSize.tabbar + 10.dp),
                    )
                    // Native confirm dialogs opened by tree dialog intents (requestEndKey / requestSignOut /
                    // requestReset). The tree overlay is ignored; these are the shell's existing dialogs and
                    // the confirm dispatches the same AppEvent as the legacy screen.
                    when (val dialog = treeDialog) {
                        is TreeDialog.EndKey -> FkConfirmDialog(
                            title = endKeyConfirmTitle(dialog.name),
                            body = END_KEY_BODY,
                            confirmLabel = END_KEY_CONFIRM,
                            confirmIcon = FkIcon.Close,
                            onConfirm = {
                                treeDialog = null
                                viewModel.onEvent(AppEvent.EndKey(dialog.id))
                            },
                            onDismiss = { treeDialog = null },
                        )
                        TreeDialog.SignOut -> FkConfirmDialog(
                            title = SIGN_OUT_DEVICE_TITLE,
                            body = SIGN_OUT_DEVICE_BODY,
                            confirmLabel = SIGN_OUT_DEVICE_CONFIRM,
                            confirmIcon = FkIcon.Logout,
                            onConfirm = {
                                treeDialog = null
                                viewModel.onEvent(AppEvent.SignOut)
                            },
                            onDismiss = { treeDialog = null },
                        )
                        TreeDialog.Reset -> FkConfirmDialog(
                            title = "Reset the demo?",
                            body = "Approvals, refusals, saved notes and the selected day go back to how the fixture started.",
                            confirmLabel = "Reset demo",
                            confirmIcon = FkIcon.Restore,
                            onConfirm = {
                                treeDialog = null
                                viewModel.onEvent(AppEvent.Reset)
                            },
                            onDismiss = { treeDialog = null },
                        )
                        null -> Unit
                    }
                }
            }
        }
    }
}

private fun liveBlockFor(connection: Connection?): LiveBlock? = when {
    connection == null -> null
    connection.status == "signedOut" -> LiveBlock.SignedOut
    connection.status != "ready" && connection.lastSync == null -> LiveBlock.FirstLoad
    else -> null
}

private fun connectionStatusLabel(status: String): String = when (status) {
    "loading" -> "Connecting"
    "ready" -> "Connected"
    "signedOut" -> "Signed out"
    "offline" -> "Offline"
    "forbidden" -> "Not allowed"
    "invalid" -> "Refused by the server"
    "version" -> "Version mismatch"
    "busy" -> "Server busy"
    "network" -> "Network problem"
    "notFound" -> "Not found"
    "server" -> "Server problem"
    else -> status.ifBlank { "Unknown" }
}

private fun liveErrorTitle(status: String): String = when (status) {
    "loading" -> "Connecting to the server\u2026"
    "offline", "network" -> "The server didn\u2019t answer"
    "forbidden" -> "This key can\u2019t see this workspace"
    "version" -> "The app and server don\u2019t match"
    "busy" -> "The server is busy"
    "notFound" -> "The workspace wasn\u2019t found"
    "invalid" -> "The server refused the request"
    "server" -> "The server had a problem"
    "signedOut" -> "You\u2019re signed out"
    else -> "Can\u2019t reach the server"
}

private fun liveErrorFallback(status: String): String = when (status) {
    "loading" -> "The workspace is still loading."
    "busy" -> "It is busy right now. Try again in a moment."
    "forbidden" -> "This key is not allowed to read this workspace."
    "version" -> "Update the app or the server so both use the same version."
    "notFound" -> "Check the server address and the workspace name."
    "invalid" -> "The server did not accept this request."
    "server" -> "The server stopped while answering. Try again."
    else -> "Check the address, and whether the server is running, then try again."
}

/**
 * Live error banner shown after at least one successful load while connection.status != ready.
 * It sits above the screen content; the last loaded workspace stays on screen and interactive.
 */
@Composable
internal fun FkLiveBanner(connection: Connection, busy: Boolean, onRetry: () -> Unit) {
    val message = connection.error?.message?.takeIf { it.isNotBlank() } ?: liveErrorFallback(connection.status)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = FkSpace.screen, end = FkSpace.screen, top = 6.dp, bottom = 6.dp)
            .clip(RoundedCornerShape(FkRadius.card))
            .background(FkTheme.colors.yellow)
            .padding(horizontal = 14.dp, vertical = 10.dp)
            .semantics { liveRegion = LiveRegionMode.Polite },
    ) {
        Row(verticalAlignment = Alignment.Top) {
            FkIconDraw(icon = FkIcon.Info, tint = FkTheme.colors.ink, size = 15.dp)
            Spacer(Modifier.width(8.dp))
            Text(text = message, style = FkType.meta, color = FkTheme.colors.ink, modifier = Modifier.weight(1f))
        }
        Spacer(Modifier.height(6.dp))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = "Live \u00B7 ${connectionStatusLabel(connection.status)} \u00B7 showing the last loaded workspace",
                style = FkType.meta,
                color = FkTheme.colors.ink,
                modifier = Modifier.weight(1f),
            )
            Spacer(Modifier.width(8.dp))
            FkSecondaryButton(
                text = if (busy || connection.pending) "Retrying\u2026" else "Retry",
                onClick = onRetry,
                enabled = !busy && !connection.pending,
            )
        }
    }
}

/**
 * Blocking live surfaces. Signed out shows no workspace data (the core cleared it) and offers only
 * the way back to the fixture demo; a failed first load (no lastSync yet) offers Retry and Back to
 * demo. Neither shows the tab bar or any workspace content.
 */
@Composable
private fun FkLiveBlockScreen(
    block: LiveBlock,
    connection: Connection,
    onRetry: () -> Unit,
    onDisconnect: () -> Unit,
    busy: Boolean,
) {
    val signedOut = block == LiveBlock.SignedOut
    val title = if (signedOut) "You\u2019re signed out" else liveErrorTitle(connection.status)
    val body = if (signedOut) {
        "This key isn\u2019t accepted. Go back to the demo, or connect again with a valid key."
    } else {
        connection.error?.message?.takeIf { it.isNotBlank() } ?: liveErrorFallback(connection.status)
    }
    Box(
        modifier = Modifier.fillMaxSize().padding(horizontal = 24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Box(
                modifier = Modifier
                    .size(56.dp)
                    .clip(RoundedCornerShape(FkRadius.tile))
                    .background(if (signedOut) FkTheme.colors.grey else FkTheme.colors.red),
                contentAlignment = Alignment.Center,
            ) {
                FkIconDraw(
                    icon = if (signedOut) FkIcon.Logout else FkIcon.Warning,
                    tint = FkTheme.colors.ink,
                    size = 28.dp,
                )
            }
            Spacer(Modifier.height(16.dp))
            Text(
                text = title,
                style = FkType.section,
                color = FkTheme.colors.ink,
                textAlign = TextAlign.Center,
                modifier = Modifier.semantics { heading() },
            )
            Spacer(Modifier.height(8.dp))
            Text(text = body, style = FkType.body, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
            if (connection.address.isNotBlank()) {
                Spacer(Modifier.height(6.dp))
                Text(text = connection.address, style = FkType.meta, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
            }
            if (signedOut) {
                Spacer(Modifier.height(6.dp))
                Text(
                    text = "No workspace data is shown while signed out.",
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                    textAlign = TextAlign.Center,
                )
                Spacer(Modifier.height(20.dp))
                FkPrimaryButton(text = "Back to demo", onClick = onDisconnect, modifier = Modifier.widthIn(min = 180.dp))
            } else {
                Spacer(Modifier.height(20.dp))
                FkPrimaryButton(
                    text = if (busy) "Retrying\u2026" else "Try again",
                    onClick = onRetry,
                    enabled = !busy,
                    modifier = Modifier.widthIn(min = 180.dp),
                )
                Spacer(Modifier.height(8.dp))
                FkSecondaryButton(text = "Back to demo", onClick = onDisconnect)
            }
            val code = connection.error?.code
            if (!signedOut && !code.isNullOrBlank()) {
                Spacer(Modifier.height(8.dp))
                Text(
                    text = "${connection.status} \u00B7 ${code}",
                    style = FkType.meta,
                    color = FkTheme.colors.soft,
                    textAlign = TextAlign.Center,
                )
            }
        }
    }
}

/**
 * Loading is reserved for an async transport. The fixture is synchronous (the ViewModel initialises
 * in init before the first frame), so the MVP never shows a spinner or skeleton for demo data.
 */
@Composable
private fun FkLoadingScreen() {
    Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Box(
                modifier = Modifier
                    .size(FkSize.heroTile)
                    .clip(RoundedCornerShape(FkRadius.hero))
                    .background(FkTheme.colors.yellow),
                contentAlignment = Alignment.Center,
            ) {
                FkIconDraw(icon = FkIcon.Sun, tint = FkTheme.colors.ink, size = FkSize.heroIcon)
            }
            Spacer(Modifier.height(16.dp))
            Text(text = "Factkeep", style = FkType.greeting, color = FkTheme.colors.ink)
            Spacer(Modifier.height(6.dp))
            Text(text = "Opening the demo\u2026", style = FkType.body, color = FkTheme.colors.soft)
        }
    }
}

/**
 * Host-level blocking error (invalid fixture / an engine failed unexpectedly): the
 * mobile/design/mvp.md §6.10 copy, a Try again that re-initialises the fixture, and the
 * non-sensitive diagnostic as a detail line. No keys, paths or server secrets exist here.
 */
@Composable
private fun FkErrorScreen(message: String, onRetry: () -> Unit) {
    Box(
        modifier = Modifier.fillMaxSize().padding(horizontal = 24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Box(
                modifier = Modifier
                    .size(56.dp)
                    .clip(RoundedCornerShape(FkRadius.tile))
                    .background(FkTheme.colors.red),
                contentAlignment = Alignment.Center,
            ) {
                FkIconDraw(icon = FkIcon.Warning, tint = FkTheme.colors.ink, size = 28.dp)
            }
            Spacer(Modifier.height(16.dp))
            Text(
                text = "The demo couldn\u2019t start.",
                style = FkType.section,
                color = FkTheme.colors.ink,
                textAlign = TextAlign.Center,
                modifier = Modifier.semantics { heading() },
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "The fixture didn\u2019t load. Try again.",
                style = FkType.body,
                color = FkTheme.colors.soft,
                textAlign = TextAlign.Center,
            )
            if (message.isNotBlank()) {
                Spacer(Modifier.height(8.dp))
                Text(text = message, style = FkType.meta, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
            }
            Spacer(Modifier.height(20.dp))
            FkPrimaryButton(
                text = "Try again",
                onClick = onRetry,
                modifier = Modifier.widthIn(min = 180.dp),
            )
        }
    }
}
