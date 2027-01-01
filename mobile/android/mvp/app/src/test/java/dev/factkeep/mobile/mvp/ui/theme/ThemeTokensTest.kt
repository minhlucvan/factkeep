package dev.factkeep.mobile.mvp.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM tests that the Compose theme is genuinely derived from the lead-owned generated tokens
 * (mobile/design/tokens.json -> FkGenerated): all 16 palette colours map 1:1 (keeping the round-18
 * values), spacing/radius/size come from the generated metrics (including the Android platform
 * metrics), and all 32 generated type roles are mapped with the same size/line/weight/tracking/
 * family/tnum (weights 400/500/600/700 -> Normal/Medium/SemiBold/Bold; mono -> Monospace).
 * No Android class is touched; values are compared against FkGenerated, never hand-copied.
 */
class ThemeTokensTest {

    private val paletteRoles = listOf(
        "bg", "side", "ink", "soft", "line", "hover", "act", "on",
        "sel", "yellow", "green", "teal", "red", "orange", "grey", "blue",
    )

    private fun colors(p: FkPalette): Map<String, Color> = mapOf(
        "bg" to p.bg, "side" to p.side, "ink" to p.ink, "soft" to p.soft,
        "line" to p.line, "hover" to p.hover, "act" to p.act, "on" to p.on,
        "sel" to p.sel, "yellow" to p.yellow, "green" to p.green, "teal" to p.teal,
        "red" to p.red, "orange" to p.orange, "grey" to p.grey, "blue" to p.blue,
    )

    @Test
    fun palettesHaveAllSixteenRolesFromTheGeneratedArgbMaps() {
        assertEquals(16, FkGenerated.paletteLight.size)
        assertEquals(16, FkGenerated.paletteDark.size)
        assertEquals(paletteRoles.toSet(), FkGenerated.paletteLight.keys)
        assertEquals(paletteRoles.toSet(), FkGenerated.paletteDark.keys)
        val light = colors(FkLightPalette)
        val dark = colors(FkDarkPalette)
        for (role in paletteRoles) {
            assertEquals(
                "light " + role,
                FkGenerated.paletteLight.getValue(role).toInt(),
                light.getValue(role).toArgb(),
            )
            assertEquals(
                "dark " + role,
                FkGenerated.paletteDark.getValue(role).toInt(),
                dark.getValue(role).toArgb(),
            )
            assertNotEquals("light/dark differ for " + role, light.getValue(role), dark.getValue(role))
        }
        assertTrue("FkLightPalette.isDark is false", !FkLightPalette.isDark)
        assertTrue("FkDarkPalette.isDark is true", FkDarkPalette.isDark)
        // The round-18 palette values are unchanged (zero visual change on adoption).
        assertEquals(0xFFF8F7F5.toInt(), FkLightPalette.side.toArgb())
        assertEquals(0xFF23211E.toInt(), FkLightPalette.ink.toArgb())
        assertEquals(0xFF1F5FBF.toInt(), FkLightPalette.act.toArgb())
        assertEquals(0xFF191919.toInt(), FkDarkPalette.bg.toArgb())
        assertEquals(0xFF7FB0F5.toInt(), FkDarkPalette.act.toArgb())
    }

    @Test
    fun spacingRadiusAndSizesComeFromGeneratedMetrics() {
        val m = FkGenerated.metrics
        // FkSpace
        assertEquals(m.getValue("spacing.xxs"), FkSpace.xxs.value)
        assertEquals(m.getValue("spacing.xs"), FkSpace.xs.value)
        assertEquals(m.getValue("spacing.sm"), FkSpace.sm.value)
        assertEquals(m.getValue("spacing.md"), FkSpace.md.value)
        assertEquals(m.getValue("spacing.screen"), FkSpace.screen.value)
        assertEquals(m.getValue("spacing.lg"), FkSpace.lg.value)
        assertEquals(m.getValue("spacing.section"), FkSpace.section.value)
        assertEquals(m.getValue("spacing.card"), FkSpace.card.value)
        assertEquals(m.getValue("spacing.header"), FkSpace.header.value)
        assertEquals(m.getValue("spacing.xl"), FkSpace.xl.value)
        // FkRadius
        assertEquals(m.getValue("radius.chip"), FkRadius.chip.value)
        assertEquals(m.getValue("radius.input"), FkRadius.input.value)
        assertEquals(m.getValue("radius.button"), FkRadius.button.value)
        assertEquals(m.getValue("radius.card"), FkRadius.card.value)
        assertEquals(m.getValue("radius.tile"), FkRadius.tile.value)
        assertEquals(m.getValue("radius.hero"), FkRadius.hero.value)
        assertEquals(m.getValue("radius.deviceTile"), FkRadius.deviceTile.value)
        assertEquals(m.getValue("radius.keyPill"), FkRadius.keyPill.value)
        assertEquals(m.getValue("radius.smallButton"), FkRadius.smallButton.value)
        assertEquals(m.getValue("radius.sheet"), FkRadius.sheet.value)
        assertEquals(m.getValue("radius.pill"), FkRadius.pill.value)
        // FkSize (size.* plus the Android platform metrics)
        assertEquals(m.getValue("size.iconTile"), FkSize.iconTile.value)
        assertEquals(m.getValue("size.iconTileSmall"), FkSize.iconTileSmall.value)
        assertEquals(m.getValue("size.iconTileIcon"), FkSize.iconTileIcon.value)
        assertEquals(m.getValue("size.heroTile"), FkSize.heroTile.value)
        assertEquals(m.getValue("size.heroIcon"), FkSize.heroIcon.value)
        assertEquals(m.getValue("size.dayCellWidth"), FkSize.dayCellWidth.value)
        assertEquals(m.getValue("size.dayCellHeight"), FkSize.dayCellHeight.value)
        assertEquals(m.getValue("size.primaryButton"), FkSize.primaryButton.value)
        assertEquals(m.getValue("size.secondaryButton"), FkSize.secondaryButton.value)
        assertEquals(m.getValue("size.quietButton"), FkSize.quietButton.value)
        assertEquals(m.getValue("size.smallDanger"), FkSize.smallDanger.value)
        assertEquals(m.getValue("size.deviceTile"), FkSize.deviceTile.value)
        assertEquals(m.getValue("size.deviceTileIcon"), FkSize.deviceTileIcon.value)
        assertEquals(m.getValue("size.toolPill"), FkSize.toolPill.value)
        assertEquals(m.getValue("platform.android.target"), FkSize.target.value)
        assertEquals(m.getValue("platform.android.topBarHeight"), FkSize.topbar.value)
        assertEquals(m.getValue("platform.android.tabBarHeight"), FkSize.tabbar.value)
        assertEquals(m.getValue("platform.android.sidePadding"), FkSpace.screen.value)
        // Round-18 metric values are unchanged (zero visual change on adoption).
        assertEquals(18f, FkSpace.screen.value)
        assertEquals(28f, FkSpace.section.value)
        assertEquals(16f, FkRadius.card.value)
        assertEquals(48f, FkSize.target.value)
        assertEquals(58f, FkSize.tabbar.value)
        // noteMinLines is a layout hint, not a design token.
        assertEquals(7, FkSize.noteMinLines)
    }

    private fun styles(): Map<String, androidx.compose.ui.text.TextStyle> = mapOf(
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

    private fun weightOf(weight: Int): FontWeight = when (weight) {
        400 -> FontWeight.Normal
        500 -> FontWeight.Medium
        600 -> FontWeight.SemiBold
        700 -> FontWeight.Bold
        else -> error("unexpected weight " + weight)
    }

    @Test
    fun allThirtyTwoGeneratedTypeRolesAreMappedExactly() {
        assertEquals(32, FkGenerated.type.size)
        val styles = styles()
        assertEquals("every generated role is mapped by FkType", FkGenerated.type.map { it.name }.toSet(), styles.keys)
        for (role in FkGenerated.type) {
            val style = styles.getValue(role.name)
            assertEquals(role.name + " size", role.size, style.fontSize.value)
            assertEquals(role.name + " lineHeight", role.lineHeight, style.lineHeight.value)
            assertEquals(role.name + " weight", weightOf(role.weight), style.fontWeight)
            if (role.tracking == 0f) {
                assertEquals(role.name + " zero tracking stays Unspecified", TextUnit.Unspecified, style.letterSpacing)
            } else {
                assertEquals(role.name + " tracking", role.tracking, style.letterSpacing.value)
            }
            if (role.family == "mono") {
                assertEquals(role.name + " mono family", FontFamily.Monospace, style.fontFamily)
            } else {
                assertNull(role.name + " system family", style.fontFamily)
            }
            if (role.tnum) {
                assertEquals(role.name + " tnum", "tnum", style.fontFeatureSettings)
            } else {
                assertNull(role.name + " no tnum", style.fontFeatureSettings)
            }
        }
    }

    @Test
    fun round18TypeValuesArePreservedThroughTheGeneratedMapping() {
        // A few spot checks of the values the round-18 screens rely on (zero visual change).
        assertEquals(28f, FkType.greeting.fontSize.value)
        assertEquals(32f, FkType.greeting.lineHeight.value)
        assertEquals(FontWeight.Bold, FkType.greeting.fontWeight)
        assertEquals(-0.56f, FkType.greeting.letterSpacing.value)
        assertEquals(17.5f, FkType.section.fontSize.value)
        assertEquals(FontWeight.Bold, FkType.section.fontWeight)
        assertEquals(-0.2f, FkType.section.letterSpacing.value)
        assertEquals(FontWeight.SemiBold, FkType.rowTitle.fontWeight)
        assertEquals(16f, FkType.rowTitle.fontSize.value)
        assertEquals(FontWeight.Medium, FkType.value.fontWeight)
        assertEquals(15.5f, FkType.value.fontSize.value)
        assertEquals(FontFamily.Monospace, FkType.keyMono.fontFamily)
        assertEquals(12.5f, FkType.keyMono.fontSize.value)
        assertEquals("tnum", FkType.statNumber.fontFeatureSettings)
        assertEquals(FontWeight.Bold, FkType.badge.fontWeight)
        assertEquals(FontWeight.Medium, FkType.tab.fontWeight)
        assertEquals(FontWeight.SemiBold, FkType.tabSelected.fontWeight)
        // Body/row text keeps the unspecified tracking the round-18 TextStyle had.
        assertEquals(TextUnit.Unspecified, FkType.body.letterSpacing)
        assertEquals(TextUnit.Unspecified, FkType.rowTitle.letterSpacing)
    }
}
