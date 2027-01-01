package dev.factkeep.mobile.mvp.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * The Compose MVP's single theme home, now derived from the lead-owned design tokens:
 * mobile/design/tokens.json -> GeneratedTokens.kt (FkGenerated) via node mobile/harness/design-tokens.mjs.
 *
 * Colours, spacing, radius, sizes and the 32 type roles are read from FkGenerated so SwiftUI and
 * Compose share one source. The public objects/properties keep their round-18 names and exact values
 * (zero visual change to the screens). Do not hand-edit values here: change tokens.json and
 * regenerate; if a generated key is missing or a value looks wrong, report it to the lead.
 */
@Immutable
data class FkPalette(
    val bg: Color,
    val side: Color,
    val ink: Color,
    val soft: Color,
    val line: Color,
    val hover: Color,
    val act: Color,
    val on: Color,
    val sel: Color,
    val yellow: Color,
    val green: Color,
    val teal: Color,
    val red: Color,
    val orange: Color,
    val grey: Color,
    val blue: Color,
    val isDark: Boolean,
)

/** Maps one generated palette (16 ARGB Longs) onto the 16-field FkPalette; missing keys fail loudly. */
private fun paletteFrom(argb: Map<String, Long>, isDark: Boolean): FkPalette = FkPalette(
    bg = Color(argb.getValue("bg").toInt()),
    side = Color(argb.getValue("side").toInt()),
    ink = Color(argb.getValue("ink").toInt()),
    soft = Color(argb.getValue("soft").toInt()),
    line = Color(argb.getValue("line").toInt()),
    hover = Color(argb.getValue("hover").toInt()),
    act = Color(argb.getValue("act").toInt()),
    on = Color(argb.getValue("on").toInt()),
    sel = Color(argb.getValue("sel").toInt()),
    yellow = Color(argb.getValue("yellow").toInt()),
    green = Color(argb.getValue("green").toInt()),
    teal = Color(argb.getValue("teal").toInt()),
    red = Color(argb.getValue("red").toInt()),
    orange = Color(argb.getValue("orange").toInt()),
    grey = Color(argb.getValue("grey").toInt()),
    blue = Color(argb.getValue("blue").toInt()),
    isDark = isDark,
)

val FkLightPalette: FkPalette = paletteFrom(FkGenerated.paletteLight, isDark = false)
val FkDarkPalette: FkPalette = paletteFrom(FkGenerated.paletteDark, isDark = true)

/** Design-token lookup: fails at the first use when a token key is missing (report it to the lead). */
private fun metric(key: String): Float = FkGenerated.metrics.getValue(key)

private fun dpMetric(key: String) = metric(key).dp

private fun spMetric(key: String) = metric(key).sp

object FkSpace {
    val xxs = dpMetric("spacing.xxs")
    val xs = dpMetric("spacing.xs")
    val sm = dpMetric("spacing.sm")
    val md = dpMetric("spacing.md")
    val screen = dpMetric("spacing.screen")
    val lg = dpMetric("spacing.lg")
    /** Gap between sections (round-18 addendum §1: 28). */
    val section = dpMetric("spacing.section")
    /** Gap between sibling cards (round-18 addendum §1: 12). */
    val card = dpMetric("spacing.card")
    /** Gap between a section header and its card (round-18 addendum §1: 10). */
    val header = dpMetric("spacing.header")
    val xl = dpMetric("spacing.xl")
}

object FkRadius {
    /** Chips are pills on both shells (round-18 addendum §1/§5). */
    val chip = dpMetric("radius.chip")
    val input = dpMetric("radius.input")
    val button = dpMetric("radius.button")
    val card = dpMetric("radius.card")
    val tile = dpMetric("radius.tile")
    val hero = dpMetric("radius.hero")
    val deviceTile = dpMetric("radius.deviceTile")
    val keyPill = dpMetric("radius.keyPill")
    val smallButton = dpMetric("radius.smallButton")
    val sheet = dpMetric("radius.sheet")
    val pill = dpMetric("radius.pill")
}

object FkSize {
    /** Android asks for 48x48 dp targets; icon buttons, tabs, day cells and actions all meet or exceed it. */
    val target = dpMetric("platform.android.target")
    val topbar = dpMetric("platform.android.topBarHeight")
    val tabbar = dpMetric("platform.android.tabBarHeight")
    val iconTile = dpMetric("size.iconTile")
    val iconTileSmall = dpMetric("size.iconTileSmall")
    val iconTileIcon = dpMetric("size.iconTileIcon")
    val heroTile = dpMetric("size.heroTile")
    val heroIcon = dpMetric("size.heroIcon")
    val dayCellWidth = dpMetric("size.dayCellWidth")
    val dayCellHeight = dpMetric("size.dayCellHeight")
    val primaryButton = dpMetric("size.primaryButton")
    val secondaryButton = dpMetric("size.secondaryButton")
    val quietButton = dpMetric("size.quietButton")
    val smallDanger = dpMetric("size.smallDanger")
    val deviceTile = dpMetric("size.deviceTile")
    val deviceTileIcon = dpMetric("size.deviceTileIcon")
    val toolPill = dpMetric("size.toolPill")
    /** Text-field note lines: a layout hint for Capture, not a design token (kept literal). */
    val noteMinLines = 7
}

/**
 * One type role from FkGenerated.type. Weight 400/500/600/700 map to Normal/Medium/SemiBold/Bold;
 * family "mono" -> FontFamily.Monospace; tnum -> fontFeatureSettings "tnum". A zero tracking value is
 * left as TextUnit.Unspecified so the exact round-18 typography inheritance is unchanged.
 */
private fun typeFrom(name: String): TextStyle {
    val role = FkGenerated.type.firstOrNull { it.name == name }
        ?: error("Missing generated type role: " + name)
    return TextStyle(
        fontSize = role.size.sp,
        lineHeight = role.lineHeight.sp,
        fontWeight = when (role.weight) {
            400 -> FontWeight.Normal
            500 -> FontWeight.Medium
            600 -> FontWeight.SemiBold
            700 -> FontWeight.Bold
            else -> FontWeight.Normal
        },
        letterSpacing = if (role.tracking != 0f) role.tracking.sp else TextUnit.Unspecified,
        fontFamily = if (role.family == "mono") FontFamily.Monospace else null,
        fontFeatureSettings = if (role.tnum) "tnum" else null,
    )
}

/** Semantic text roles, now generated from mobile/design/tokens.json (32 roles). Sizes scale with the system font scale. */
object FkType {
    val greeting = typeFrom("greeting")
    val detailTitle = typeFrom("detailTitle")
    val reviewTitle = typeFrom("reviewTitle")
    /** Section header: 17.5/700 tracking -0.2 (round-18 addendum §1). */
    val section = typeFrom("section")
    /** The N keys caption and other quiet captions (13.5 soft). */
    val caption = typeFrom("caption")
    val dialogTitle = typeFrom("dialogTitle")
    val body = typeFrom("body")
    val rowTitle = typeFrom("rowTitle")
    /** Device name in This device (17/600) and other identity headlines. */
    val deviceName = typeFrom("deviceName")
    val date = typeFrom("date")
    val summary = typeFrom("summary")
    /** Settings row value / property value (15.5/500). */
    val value = typeFrom("value")
    val action = typeFrom("action")
    val quiet = typeFrom("quiet")
    val meta = typeFrom("meta")
    /** Helper copy under Devices/fields (13.5/400, 20 line height). */
    val helper = typeFrom("helper")
    val label = typeFrom("label")
    val chip = typeFrom("chip")
    val tool = typeFrom("tool")
    /** Monospaced key pill text (12.5) for the Devices screen. */
    val keyMono = typeFrom("keyMono")
    val weekday = typeFrom("weekday")
    val dayNumber = typeFrom("dayNumber")
    val tab = typeFrom("tab")
    val tabSelected = typeFrom("tabSelected")
    val topbar = typeFrom("topbar")
    val topbarPushed = typeFrom("topbarPushed")
    val button = typeFrom("button")
    val buttonSmall = typeFrom("buttonSmall")
    /** Small danger button label (13.5/600), e.g. Devices End. */
    val smallButton = typeFrom("smallButton")
    val statNumber = typeFrom("statNumber")
    val statLabel = typeFrom("statLabel")
    val badge = typeFrom("badge")
}
