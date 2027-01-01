package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.PageVersionItem
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Pure JVM tests for the page history row text: "Version N" vs "Versions A–B" (from < version),
 * the soft meta line (by · when · from folder, empty parts omitted) and the spoken row label
 * ("Version 2, current. by Ana, just now.").
 */
class PageHistoryLabelsTest {

    private fun entry(
        version: Int,
        from: Int = version,
        by: String = "Ana",
        whenLabel: String = "just now",
        current: Boolean = false,
        folder: String = "",
    ) = PageVersionItem(version, from, by, whenLabel, current, folder)

    @Test
    fun titleUsesVersionForOneSaveAndVersionsRangeForAMergedLine() {
        assertEquals("Version 1", pageHistoryTitle(1, 1))
        assertEquals("Version 2", pageHistoryTitle(2, 2))
        assertEquals("Versions 1–3", pageHistoryTitle(3, 1))
        assertEquals("Versions 3–5", pageHistoryTitle(5, 3))
        assertEquals("Versions 2–4", pageHistoryTitle(4, 2))
    }

    @Test
    fun metaJoinsByWhenAndFolderOmittingEmptyParts() {
        assertEquals("by Ana · just now", pageHistoryMeta(entry(2)))
        assertEquals("by Ana · just now · from handbook", pageHistoryMeta(entry(2, folder = "handbook")))
        assertEquals("just now", pageHistoryMeta(entry(2, by = "")))
        assertEquals("from handbook", pageHistoryMeta(entry(2, by = "", whenLabel = "", folder = "handbook")))
        assertEquals("by writer · 2 min ago", pageHistoryMeta(entry(1, by = "writer", whenLabel = "2 min ago")))
        assertEquals("", pageHistoryMeta(entry(1, by = "", whenLabel = "", folder = "")))
        // Parts are trimmed; empty after trimming is omitted.
        assertEquals("by Ana · just now", pageHistoryMeta(entry(2, by = " Ana ", whenLabel = " just now ")))
    }

    @Test
    fun labelReadsAsASentence() {
        assertEquals("Version 2, current. by Ana, just now.", pageHistoryLabel(entry(2, current = true)))
        assertEquals("Version 1. by writer, just now.", pageHistoryLabel(entry(1, by = "writer", whenLabel = "just now")))
        assertEquals(
            "Version 2. by Ana, just now, from handbook.",
            pageHistoryLabel(entry(2, folder = "handbook")),
        )
        assertEquals(
            "Versions 3–5, current. by writer, just now.",
            pageHistoryLabel(entry(5, from = 3, by = "writer", current = true)),
        )
        // Missing meta parts leave a clean sentence.
        assertEquals("Version 2, current.", pageHistoryLabel(entry(2, by = "", whenLabel = "", current = true)))
        assertEquals("Version 1.", pageHistoryLabel(entry(1, by = "", whenLabel = "")))
        assertEquals("Version 1. from handbook.", pageHistoryLabel(entry(1, by = "", whenLabel = "", folder = "handbook")))
    }
}
