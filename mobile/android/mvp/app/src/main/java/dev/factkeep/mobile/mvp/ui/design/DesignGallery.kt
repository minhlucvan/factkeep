package dev.factkeep.mobile.mvp.ui.design

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.FkLiveBanner
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.Connection
import dev.factkeep.mobile.mvp.model.ConnectionError
import dev.factkeep.mobile.mvp.model.Day
import dev.factkeep.mobile.mvp.model.DemoInfo
import dev.factkeep.mobile.mvp.model.DeviceKeyItem
import dev.factkeep.mobile.mvp.model.NewsItem
import dev.factkeep.mobile.mvp.model.PageVersionItem
import dev.factkeep.mobile.mvp.model.ReviewItem
import dev.factkeep.mobile.mvp.model.SavedStory
import dev.factkeep.mobile.mvp.model.Stats
import dev.factkeep.mobile.mvp.model.TaskItem
import dev.factkeep.mobile.mvp.model.Toast
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkChip
import dev.factkeep.mobile.mvp.ui.components.FkConfirmDialog
import dev.factkeep.mobile.mvp.ui.components.FkCountChip
import dev.factkeep.mobile.mvp.ui.components.FkDangerButton
import dev.factkeep.mobile.mvp.ui.components.FkEmptyState
import dev.factkeep.mobile.mvp.ui.components.FkIconButton
import dev.factkeep.mobile.mvp.ui.components.FkIconTile
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkQuietButton
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSecondaryButton
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkSmallDangerButton
import dev.factkeep.mobile.mvp.ui.components.FkTabBar
import dev.factkeep.mobile.mvp.ui.components.FkTextField
import dev.factkeep.mobile.mvp.ui.components.FkToast
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.components.NewsRow
import dev.factkeep.mobile.mvp.ui.components.TaskRow
import dev.factkeep.mobile.mvp.ui.components.TodayTools
import dev.factkeep.mobile.mvp.ui.components.WaitingRow
import dev.factkeep.mobile.mvp.ui.components.fkClickable
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.screens.ActivityCard
import dev.factkeep.mobile.mvp.ui.screens.OtherKeyCard
import dev.factkeep.mobile.mvp.ui.screens.PageHistoryRow
import dev.factkeep.mobile.mvp.ui.screens.SettingDivider
import dev.factkeep.mobile.mvp.ui.screens.SettingRow
import dev.factkeep.mobile.mvp.ui.screens.SettingsActionRow
import dev.factkeep.mobile.mvp.ui.screens.ThisDeviceCard
import dev.factkeep.mobile.mvp.ui.theme.FkGenerated
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

private const val PAGE_TOKENS = 0
private const val PAGE_CONTROLS = 1
private const val PAGE_PATTERNS = 2
private val galleryPages = listOf("Tokens", "Controls", "Patterns")

/**
 * Debug-only Design Gallery (round 19): a catalogue of the real kit — tokens, controls and patterns
 * rendered with the same composables the app uses (FkCard, FkSectionHeading, FkChip, FkIconTile,
 * buttons, TodayTools, FkTopBar, FkTabBar, FkEmptyState, FkToast, FkTextField, Waiting/Task/News rows,
 * Settings rows, ActivityCard, ThisDeviceCard/OtherKeyCard, PageHistoryRow, FkConfirmDialog).
 * It is never part of normal navigation: MainActivity shows it only when BuildConfig.DEBUG and the
 * launch intent carries --ez gallery true. Three scrollable pages switched by the top tab row so the
 * emulator walk can capture each page light/dark/200%. The gallery is not an app screen.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun DesignGallery(initialPage: Int = PAGE_TOKENS, modifier: Modifier = Modifier) {
    var page by remember { mutableStateOf(initialPage.coerceIn(0, galleryPages.lastIndex)) }
    Column(
        modifier = modifier
            .fillMaxSize()
            .background(FkTheme.colors.bg)
            .windowInsetsPadding(WindowInsets.safeDrawing),
    ) {
        Column(modifier = Modifier.fillMaxWidth().background(FkTheme.colors.side)) {
            Text(
                text = "Design gallery",
                style = FkType.rowTitle,
                color = FkTheme.colors.ink,
                modifier = Modifier.padding(start = FkSpace.screen, end = FkSpace.screen, top = 10.dp),
            )
            FlowRow(
                modifier = Modifier.fillMaxWidth().padding(horizontal = FkSpace.screen, vertical = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(FkSpace.xs),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                galleryPages.forEachIndexed { index, label ->
                    val isSelected = page == index
                    val shape = RoundedCornerShape(FkRadius.pill)
                    Box(
                        modifier = Modifier
                            .heightIn(min = FkSize.quietButton)
                            .fkClickable(
                                onClick = { page = index },
                                onClickLabel = label,
                                shape = shape,
                                pressedScale = 0.97f,
                            )
                            .clearAndSetSemantics {
                                contentDescription = label
                                role = Role.Tab
                                selected = isSelected
                            },
                        contentAlignment = Alignment.Center,
                    ) {
                        Row(
                            modifier = Modifier
                                .height(FkSize.toolPill)
                                .clip(shape)
                                .background(if (isSelected) FkTheme.colors.act else FkTheme.colors.bg)
                                .border(1.dp, FkTheme.colors.line, shape)
                                .padding(horizontal = 14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = label,
                                style = FkType.tool,
                                color = if (isSelected) FkTheme.colors.on else FkTheme.colors.ink,
                            )
                        }
                    }
                }
            }
        }
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            when (page) {
                PAGE_TOKENS -> TokensPage()
                PAGE_CONTROLS -> ControlsPage()
                else -> PatternsPage()
            }
        }
    }
}

@Composable
private fun PageColumn(content: @Composable () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = FkSpace.screen)
            .padding(top = 8.dp, bottom = 26.dp),
    ) { content() }
}

// --------------------------------------------------------------------------------------------- tokens

@Composable
private fun TokensPage() {
    val palette = FkTheme.colors
    val swatches: List<Triple<String, String, Color>> = listOf(
        Triple("bg", "canvas", palette.bg),
        Triple("side", "card", palette.side),
        Triple("ink", "text", palette.ink),
        Triple("soft", "secondary text", palette.soft),
        Triple("line", "borders", palette.line),
        Triple("hover", "pressed wash", palette.hover),
        Triple("act", "action", palette.act),
        Triple("on", "on action", palette.on),
        Triple("sel", "selected", palette.sel),
        Triple("yellow", "waits", palette.yellow),
        Triple("green", "approved", palette.green),
        Triple("teal", "agent", palette.teal),
        Triple("red", "refused", palette.red),
        Triple("orange", "offline", palette.orange),
        Triple("grey", "neutral", palette.grey),
        Triple("blue", "in work", palette.blue),
    )
    PageColumn {
        FkSectionHeading(text = "Colour (16 tokens)", trailing = { FkCountChip(text = if (palette.isDark) "dark" else "light") })
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            swatches.chunked(2).forEachIndexed { rowIndex, row ->
                if (rowIndex > 0) Spacer(Modifier.height(10.dp))
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    row.forEach { swatch ->
                        SwatchItem(name = swatch.first, usage = swatch.second, color = swatch.third, modifier = Modifier.weight(1f))
                    }
                    if (row.size == 1) Spacer(Modifier.weight(1f))
                }
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Type (32 roles)", trailing = { FkCountChip(text = FkGenerated.type.size.toString()) })
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            val styles = galleryTypeStyles()
            FkGenerated.type.forEachIndexed { index, role ->
                if (index > 0) {
                    Spacer(Modifier.height(8.dp))
                    FkRowDivider()
                    Spacer(Modifier.height(8.dp))
                }
                Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text(text = role.name, style = FkType.keyMono, color = FkTheme.colors.soft, modifier = Modifier.weight(1f))
                    Text(
                        text = role.size.toInt().toString() + "/" + role.lineHeight + " " + role.weight +
                            (if (role.tracking != 0f) " " + role.tracking else "") +
                            (if (role.family == "mono") " mono" else "") + (if (role.tnum) " tnum" else ""),
                        style = FkType.meta,
                        color = FkTheme.colors.soft,
                    )
                }
                Spacer(Modifier.height(2.dp))
                Text(
                    text = typeSample(role.name),
                    style = styles.getValue(role.name),
                    color = FkTheme.colors.ink,
                )
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Spacing, radius, size", trailing = { FkCountChip(text = FkGenerated.metrics.size.toString()) })
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            val spacing = listOf(
                "spacing.xxs" to FkSpace.xxs, "spacing.xs" to FkSpace.xs, "spacing.sm" to FkSpace.sm,
                "spacing.md" to FkSpace.md, "spacing.screen" to FkSpace.screen, "spacing.lg" to FkSpace.lg,
                "spacing.section" to FkSpace.section, "spacing.card" to FkSpace.card,
                "spacing.header" to FkSpace.header, "spacing.xl" to FkSpace.xl,
            )
            spacing.forEach { (name, value) ->
                MetricRow(name = name, value = value.value) {
                    Box(
                        modifier = Modifier
                            .width(value)
                            .height(12.dp)
                            .clip(RoundedCornerShape(3.dp))
                            .background(FkTheme.colors.act),
                    )
                }
            }
            Spacer(Modifier.height(10.dp))
            FkRowDivider()
            Spacer(Modifier.height(10.dp))
            val radii = listOf(
                "radius.chip" to FkRadius.chip, "radius.pill" to FkRadius.pill, "radius.input" to FkRadius.input,
                "radius.button" to FkRadius.button, "radius.card" to FkRadius.card, "radius.tile" to FkRadius.tile,
                "radius.hero" to FkRadius.hero, "radius.deviceTile" to FkRadius.deviceTile,
                "radius.keyPill" to FkRadius.keyPill, "radius.smallButton" to FkRadius.smallButton,
                "radius.sheet" to FkRadius.sheet,
            )
            radii.forEach { (name, value) ->
                MetricRow(name = name, value = value.value) {
                    Box(
                        modifier = Modifier
                            .width(56.dp)
                            .height(28.dp)
                            .clip(RoundedCornerShape(value))
                            .background(FkTheme.colors.side)
                            .border(1.dp, FkTheme.colors.line, RoundedCornerShape(value)),
                    )
                }
            }
            Spacer(Modifier.height(10.dp))
            FkRowDivider()
            Spacer(Modifier.height(10.dp))
            val sizes = listOf(
                "size.iconTile" to FkSize.iconTile, "size.iconTileSmall" to FkSize.iconTileSmall,
                "size.iconTileIcon" to FkSize.iconTileIcon, "size.heroTile" to FkSize.heroTile,
                "size.heroIcon" to FkSize.heroIcon, "size.dayCellWidth" to FkSize.dayCellWidth,
                "size.dayCellHeight" to FkSize.dayCellHeight, "size.primaryButton" to FkSize.primaryButton,
                "size.secondaryButton" to FkSize.secondaryButton, "size.quietButton" to FkSize.quietButton,
                "size.smallDanger" to FkSize.smallDanger, "size.deviceTile" to FkSize.deviceTile,
                "size.deviceTileIcon" to FkSize.deviceTileIcon, "size.toolPill" to FkSize.toolPill,
                "platform.android.target" to FkSize.target,
                "platform.android.sidePadding" to FkSpace.screen,
                "platform.android.topBarHeight" to FkSize.topbar,
                "platform.android.tabBarHeight" to FkSize.tabbar,
                "platform.android.cardInset" to FkSpace.md,
                "platform.android.rowInset" to FkSpace.md,
            )
            sizes.forEach { (name, value) ->
                MetricRow(name = name, value = value.value) {
                    Box(
                        modifier = Modifier
                            .width(value.coerceAtMost(80.dp))
                            .height(value.coerceAtMost(44.dp))
                            .clip(RoundedCornerShape(6.dp))
                            .background(FkTheme.colors.sel),
                    )
                }
            }
        }
    }
}

@Composable
private fun SwatchItem(name: String, usage: String, color: Color, modifier: Modifier = Modifier) {
    Row(modifier = modifier, verticalAlignment = Alignment.CenterVertically) {
        Box(
            modifier = Modifier
                .size(32.dp)
                .clip(RoundedCornerShape(8.dp))
                .background(color)
                .border(1.dp, FkTheme.colors.line, RoundedCornerShape(8.dp)),
        )
        Spacer(Modifier.width(8.dp))
        Column {
            Text(text = name, style = FkType.chip, color = FkTheme.colors.ink)
            Text(
                text = usage + "  #" + String.format("%06X", 0xFFFFFF and color.toArgb()),
                style = FkType.meta,
                color = FkTheme.colors.soft,
            )
        }
    }
}

@Composable
private fun MetricRow(name: String, value: Float, sample: @Composable () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = name, style = FkType.keyMono, color = FkTheme.colors.soft, modifier = Modifier.widthIn(min = 150.dp))
        Spacer(Modifier.width(8.dp))
        Box(modifier = Modifier.width(84.dp), contentAlignment = Alignment.CenterStart) { sample() }
        Text(
            text = if (value == value.toInt().toFloat()) value.toInt().toString() + " dp" else value.toString() + " dp",
            style = FkType.meta,
            color = FkTheme.colors.ink,
        )
    }
}

private fun galleryTypeStyles(): Map<String, TextStyle> = mapOf(
    "greeting" to FkType.greeting, "detailTitle" to FkType.detailTitle, "reviewTitle" to FkType.reviewTitle,
    "section" to FkType.section, "caption" to FkType.caption, "dialogTitle" to FkType.dialogTitle,
    "body" to FkType.body, "rowTitle" to FkType.rowTitle, "deviceName" to FkType.deviceName,
    "date" to FkType.date, "summary" to FkType.summary, "value" to FkType.value,
    "action" to FkType.action, "quiet" to FkType.quiet, "meta" to FkType.meta,
    "helper" to FkType.helper, "label" to FkType.label, "chip" to FkType.chip,
    "tool" to FkType.tool, "keyMono" to FkType.keyMono, "weekday" to FkType.weekday,
    "dayNumber" to FkType.dayNumber, "tab" to FkType.tab, "tabSelected" to FkType.tabSelected,
    "topbar" to FkType.topbar, "topbarPushed" to FkType.topbarPushed, "button" to FkType.button,
    "buttonSmall" to FkType.buttonSmall, "smallButton" to FkType.smallButton,
    "statNumber" to FkType.statNumber, "statLabel" to FkType.statLabel, "badge" to FkType.badge,
)

private fun typeSample(name: String): String = when (name) {
    "greeting" -> "Good morning, Ana"
    "detailTitle" -> "Chioggia"
    "reviewTitle" -> "What a kilo of Chioggia costs us"
    "section" -> "Waiting for you"
    "caption" -> "2 keys"
    "dialogTitle" -> "Refuse this change?"
    "body" -> "The price of a kilo of Chioggia is 50."
    "rowTitle" -> "Say what is sown in March"
    "deviceName" -> "Ana"
    "date" -> "Thursday 31 December"
    "summary" -> "reporter changed it, and it waits"
    "value" -> "Larkmoor Seeds"
    "action" -> "by reporter · just now"
    "quiet" -> "Keep for later"
    "meta" -> "made just now"
    "helper" -> "The body is Markdown. Every save keeps an older version."
    "label" -> "Workspace"
    "chip" -> "Waits"
    "tool" -> "Search"
    "keyMono" -> "Key a675445d"
    "weekday" -> "Thu"
    "dayNumber" -> "31"
    "tab" -> "Today"
    "tabSelected" -> "Today"
    "topbar" -> "Today"
    "topbarPushed" -> "Devices"
    "button" -> "Approve"
    "buttonSmall" -> "Edit page"
    "smallButton" -> "End"
    "statNumber" -> "5"
    "statLabel" -> "Waiting"
    "badge" -> "5"
    else -> "Factkeep"
}

// --------------------------------------------------------------------------------------------- controls

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ControlsPage() {
    PageColumn {
        FkSectionHeading(text = "Buttons")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            FkPrimaryButton(text = "Save page", onClick = {}, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(10.dp))
            FkSecondaryButton(text = "Edit page", onClick = {}, icon = FkIcon.Pencil, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(10.dp))
            FkDangerButton(text = "Refuse", onClick = {}, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(10.dp))
            FkQuietButton(text = "Keep for later", onClick = {}, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(10.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                FkSmallDangerButton(text = "End", onClick = {}, description = "End writer's key")
                FkSmallDangerButton(text = "Ending…", onClick = {}, enabled = false, description = "End writer's key")
                FkSmallDangerButton(text = "Refuse", onClick = {}, icon = FkIcon.Close)
            }
            Spacer(Modifier.height(10.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
                FkIconButton(icon = FkIcon.Back, label = "Back", onClick = {})
                FkIconButton(icon = FkIcon.Restore, label = "Reload", onClick = {})
                FkIconButton(icon = FkIcon.Logout, label = "Sign out", onClick = {})
                FkIconButton(icon = FkIcon.Search, label = "Search", onClick = {})
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Chips")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                FkChip(text = "Grey", tint = FkTheme.colors.grey)
                FkChip(text = "Waits", tint = FkTheme.colors.yellow)
                FkChip(text = "Approved", tint = FkTheme.colors.green, icon = FkIcon.Check)
                FkChip(text = "Agent", tint = FkTheme.colors.teal)
                FkChip(text = "Refuse", tint = FkTheme.colors.red)
                FkChip(text = "Offline", tint = FkTheme.colors.orange)
                FkChip(text = "In review", tint = FkTheme.colors.blue)
                FkChip(text = "This device", tint = FkTheme.colors.sel)
                FkChip(text = "Ended", tint = FkTheme.colors.grey)
                FkCountChip(text = "5")
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Icon tiles + icons")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                FkIconTile(icon = "document", tint = FkTheme.colors.grey)
                FkIconTile(icon = "pencil", tint = FkTheme.colors.teal)
                FkIconTile(icon = "leaf", tint = FkTheme.colors.yellow)
                Box(
                    modifier = Modifier.size(FkSize.deviceTile).clip(RoundedCornerShape(FkRadius.deviceTile)).background(FkTheme.colors.teal),
                    contentAlignment = Alignment.Center,
                ) { FkIconDraw(icon = FkIcon.Lock, tint = FkTheme.colors.ink, size = FkSize.deviceTileIcon) }
                Box(
                    modifier = Modifier.size(FkSize.iconTile).clip(RoundedCornerShape(FkRadius.tile)).background(FkTheme.colors.grey),
                    contentAlignment = Alignment.Center,
                ) { FkIconDraw(icon = FkIcon.Key, tint = FkTheme.colors.soft, size = FkSize.iconTileIcon) }
            }
            Spacer(Modifier.height(12.dp))
            FkRowDivider()
            Spacer(Modifier.height(12.dp))
            FkIconsGrid()
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Avatars")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
                GalleryAvatar(initial = "A", tint = FkTheme.colors.grey, name = "Ana")
                GalleryAvatar(initial = "W", tint = FkTheme.colors.teal, name = "writer")
                GalleryAvatar(initial = "I", tint = FkTheme.colors.sel, name = "Iris")
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Text fields")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            FkTextField(
                value = "Chioggia",
                onValueChange = {},
                label = "Title",
                placeholder = "What is this about?",
                singleLine = true,
            )
            Spacer(Modifier.height(14.dp))
            FkTextField(
                value = "The price of a kilo of Chioggia is 50.",
                onValueChange = {},
                label = "Body (Markdown)",
                placeholder = "Write the page in Markdown",
                singleLine = false,
                minLines = 3,
                helper = "The body is Markdown. Every save keeps an older version.",
            )
            Spacer(Modifier.height(14.dp))
            FkTextField(
                value = "",
                onValueChange = {},
                label = "Search pages",
                placeholder = "Words to find",
                singleLine = true,
                helper = "Type a word.",
            )
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Toast + banners")
        Spacer(Modifier.height(FkSpace.header))
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            FkToast(toast = Toast(text = "Saved \u201CChioggia\u201D", kind = "ok"), onDismiss = {})
            FkToast(toast = Toast(text = "Couldn't open devices: the server refused the request.", kind = "warn"), onDismiss = {})
            FkLiveBanner(
                connection = Connection(
                    mode = "live",
                    status = "offline",
                    address = "http://127.0.0.1:4882",
                    user = "Ana",
                    workspace = "larkmoor",
                    role = "manage",
                    pending = false,
                    error = ConnectionError(kind = "offline", code = "network", message = "The server could not be reached.", retryable = true),
                    retryable = true,
                    upto = 3,
                    lastSync = "just now",
                ),
                busy = false,
                onRetry = {},
            )
        }
    }
}

@Composable
private fun GalleryAvatar(initial: String, tint: Color, name: String) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(
            modifier = Modifier.size(28.dp).clip(CircleShape).background(tint).clearAndSetSemantics {},
            contentAlignment = Alignment.Center,
        ) {
            Text(text = initial, style = FkType.chip, color = FkTheme.colors.ink)
        }
        Spacer(Modifier.width(8.dp))
        Text(text = name, style = FkType.rowTitle, color = FkTheme.colors.ink)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FkIconsGrid() {
    val icons = listOf(
        "Sun" to FkIcon.Sun, "Back" to FkIcon.Back, "Forward" to FkIcon.Forward,
        "Document" to FkIcon.Document, "Pencil" to FkIcon.Pencil, "Sprout" to FkIcon.Sprout,
        "Leaf" to FkIcon.Leaf, "Agents" to FkIcon.Agents, "Page" to FkIcon.Page,
        "Folder" to FkIcon.Folder, "Check" to FkIcon.Check, "Close" to FkIcon.Close,
        "Plus" to FkIcon.Plus, "Clock" to FkIcon.Clock, "Tray" to FkIcon.Tray,
        "Sliders" to FkIcon.Sliders, "Info" to FkIcon.Info, "Warning" to FkIcon.Warning,
        "ChevronRight" to FkIcon.ChevronRight, "Restore" to FkIcon.Restore, "Logout" to FkIcon.Logout,
        "Search" to FkIcon.Search, "Journal" to FkIcon.Journal, "Graph" to FkIcon.Graph,
        "Members" to FkIcon.Members, "Trust" to FkIcon.Trust, "Lock" to FkIcon.Lock,
        "Key" to FkIcon.Key, "Globe" to FkIcon.Globe,
    )
    FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        icons.forEach { (name, icon) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier.size(30.dp).clip(RoundedCornerShape(8.dp)).background(FkTheme.colors.side),
                    contentAlignment = Alignment.Center,
                ) { FkIconDraw(icon = icon, tint = FkTheme.colors.ink, size = 18.dp) }
                Spacer(Modifier.width(4.dp))
                Text(text = name, style = FkType.meta, color = FkTheme.colors.soft)
            }
        }
    }
}

// --------------------------------------------------------------------------------------------- patterns

@Composable
private fun PatternsPage() {
    var showDialog by remember { mutableStateOf(false) }
    PageColumn {
        FkSectionHeading(text = "Top bars (root + pushed)")
        Spacer(Modifier.height(FkSpace.header))
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(FkRadius.card))
                .background(FkTheme.colors.side)
                .border(1.dp, FkTheme.colors.line, RoundedCornerShape(FkRadius.card)),
        ) {
            FkTopBar(title = "Today", markHeading = false)
            FkRowDivider()
            FkTopBar(title = "Devices", onBack = {}, markHeading = true, onReload = {})
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Today tools")
        Spacer(Modifier.height(FkSpace.header))
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(FkRadius.card))
                .background(FkTheme.colors.side)
                .border(1.dp, FkTheme.colors.line, RoundedCornerShape(FkRadius.card))
                .padding(vertical = 6.dp),
        ) {
            TodayTools(onSearch = {}, onJournal = {}, onGraph = {}, onMembers = {}, onTrust = {})
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Tab bar")
        Spacer(Modifier.height(FkSpace.header))
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(FkRadius.card))
                .border(1.dp, FkTheme.colors.line, RoundedCornerShape(FkRadius.card)),
        ) {
            FkTabBar(selectedTab = "today", waitingCount = 5, onTab = {})
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Waiting for you", trailing = { FkCountChip(text = "5") })
        Spacer(Modifier.height(FkSpace.header))
        FkCard(contentPadding = PaddingValues(0.dp)) {
            WaitingRow(
                item = ReviewItem(
                    id = "item-1",
                    kind = "price",
                    icon = "document",
                    title = "What a kilo of Chioggia costs us, in EUR",
                    summary = "reporter changed it, and it waits: it moves from 50 to 70, by 40 percent, and 20 percent is the limit",
                    by = "reporter",
                    whenLabel = "just now",
                    status = "waiting",
                ),
                onClick = {},
            )
            FkRowDivider(startIndent = 16.dp, endIndent = 16.dp)
            TaskRow(
                task = TaskItem(
                    id = "task-1",
                    title = "Check the price of Chioggia",
                    detail = "with the grower",
                    whenLabel = "Today",
                    icon = "document",
                ),
                onClick = {},
            )
            FkRowDivider(startIndent = 16.dp, endIndent = 16.dp)
            NewsRow(
                item = NewsItem(
                    id = "news-1",
                    title = "Chioggia",
                    summary = "writer wrote this page",
                    whenLabel = "2 min ago",
                    icon = "document",
                ),
                onClick = {},
            )
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Settings rows")
        Spacer(Modifier.height(FkSpace.header))
        FkCard(contentPadding = PaddingValues(0.dp)) {
            SettingsActionRow(
                icon = FkIcon.Key,
                title = "Devices & keys",
                subtitle = "This device and the other keys in this space.",
                tile = FkTheme.colors.blue,
                onClick = {},
                description = "Devices & keys",
            )
            FkRowDivider(startIndent = 16.dp, endIndent = 16.dp)
            SettingsActionRow(
                icon = FkIcon.Restore,
                title = "Reload from server",
                subtitle = "Refresh the workspace from the server.",
                tile = FkTheme.colors.blue,
                onClick = {},
                description = "Reload from server",
            )
            FkRowDivider(startIndent = 16.dp, endIndent = 16.dp)
            SettingsActionRow(
                icon = FkIcon.Logout,
                title = "Sign out",
                subtitle = "Forget this key on this device",
                tile = FkTheme.colors.grey,
                onClick = {},
            )
        }
        Spacer(Modifier.height(12.dp))
        FkCard {
            SettingRow(icon = FkIcon.Folder, label = "Workspace", value = "Larkmoor Seeds")
            SettingDivider()
            SettingRow(icon = FkIcon.Agents, label = "User", value = "Ana")
            SettingDivider()
            SettingRow(
                icon = FkIcon.Globe,
                label = "Server",
                value = "http://127.0.0.1:4882",
                trailing = { FkChip(text = "Connected", tint = FkTheme.colors.green) },
            )
            SettingDivider()
            Row(verticalAlignment = Alignment.Top) {
                FkIconDraw(icon = FkIcon.Info, tint = FkTheme.colors.soft, size = 16.dp)
                Spacer(Modifier.width(8.dp))
                Text(
                    text = "Live server · real workspace data",
                    style = FkType.helper,
                    color = FkTheme.colors.soft,
                    modifier = Modifier.weight(1f),
                )
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Property list")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            listOf("Plant" to "tomato", "Status" to "for sale", "Stock" to "340", "Tested" to "28 Dec 2026").forEachIndexed { index, property ->
                if (index > 0) {
                    Spacer(Modifier.height(10.dp))
                    FkRowDivider()
                    Spacer(Modifier.height(10.dp))
                }
                Text(text = property.first, style = FkType.caption, color = FkTheme.colors.soft)
                Spacer(Modifier.height(2.dp))
                Text(text = property.second, style = FkType.value, color = FkTheme.colors.ink)
            }
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Stat grid", trailing = { FkCountChip(text = "demo") })
        Spacer(Modifier.height(FkSpace.header))
        ActivityCard(state = gallerySampleState(), includeNote = true)
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Key cards (this device, active, ended)")
        Spacer(Modifier.height(FkSpace.header))
        ThisDeviceCard(
            key = DeviceKeyItem(id = "a675445d", name = "Ana", role = "manage", kind = "hand", made = "just now", ends = "", ended = "", you = true, active = true),
            busy = false,
            onSignOut = {},
        )
        Spacer(Modifier.height(FkSpace.card))
        OtherKeyCard(
            key = DeviceKeyItem(id = "5333dc0b", name = "writer", role = "work", kind = "hand", made = "just now", ends = "", ended = "", you = false, active = true),
            ending = false,
            busy = false,
            onEnd = {},
        )
        Spacer(Modifier.height(FkSpace.card))
        OtherKeyCard(
            key = DeviceKeyItem(id = "5333dc0b", name = "writer", role = "work", kind = "hand", made = "5 min ago", ends = "", ended = "just now", you = false, active = false),
            ending = false,
            busy = false,
            onEnd = {},
        )
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "History")
        Spacer(Modifier.height(FkSpace.header))
        FkCard(contentPadding = PaddingValues(0.dp)) {
            PageHistoryRow(PageVersionItem(version = 2, from = 2, by = "Ana", whenLabel = "just now", current = true, folder = ""))
            FkRowDivider(startIndent = 16.dp, endIndent = 16.dp)
            PageHistoryRow(PageVersionItem(version = 1, from = 1, by = "writer", whenLabel = "5 min ago", current = false, folder = "handbook"))
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Empty state")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            FkEmptyState(icon = FkIcon.Tray, title = "Nothing waits for you", body = "Your agents ask when they need you.")
        }
        Spacer(Modifier.height(FkSpace.section))

        FkSectionHeading(text = "Dialog")
        Spacer(Modifier.height(FkSpace.header))
        FkCard {
            FkSecondaryButton(text = "Open confirm dialog", onClick = { showDialog = true }, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(6.dp))
            Text(
                text = "FkConfirmDialog: title, body, quiet Cancel (initial focus), red-tinted confirm.",
                style = FkType.caption,
                color = FkTheme.colors.soft,
            )
        }
    }

    if (showDialog) {
        FkConfirmDialog(
            title = "Refuse this change?",
            body = "\u201CWhat a kilo of Chioggia costs us\u201D will be recorded as refused. This can\u2019t be undone in the demo.",
            confirmLabel = "Refuse",
            confirmIcon = FkIcon.Close,
            onConfirm = { showDialog = false },
            onDismiss = { showDialog = false },
        )
    }
}

private fun gallerySampleState(): AppState = AppState(
    screen = "today",
    tab = "today",
    demo = DemoInfo(
        workspace = "Larkmoor Seeds",
        person = "Me",
        server = "Demo fixture",
        note = "Numbers only; no facts are changed on a server in demo mode.",
    ),
    greeting = "Good morning, Me",
    dateLabel = "Thursday 31 December",
    selectedDayIndex = 0,
    days = listOf(Day(weekday = "Thu", day = "31", label = "Thursday 31 December", selected = true)),
    waiting = emptyList(),
    waitingCount = 0,
    tasks = emptyList(),
    news = emptyList(),
    pages = emptyList(),
    item = null,
    page = null,
    toast = null,
    savedStory = SavedStory(approved = 0, refused = 0, added = 0, note = "Numbers only; no facts are changed on a server in demo mode."),
    stats = Stats(waiting = 5, tasks = 3, news = 4, pages = 3, approved = 0, refused = 0, added = 0),
)
