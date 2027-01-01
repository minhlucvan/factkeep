package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.JournalEntryItem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pure JVM tests for the Journal day grouping: consecutive entries with the same day label share a
 * group, server order is kept, and a later group with the same label is not merged into an earlier
 * one (the server sends days in order; grouping must not reorder or coalesce them).
 */
class JournalGroupsTest {

    private fun entry(id: String, day: String) = JournalEntryItem(
        id = id,
        whenLabel = "just now",
        day = day,
        sentence = "writer wrote $id",
        act = "did",
        by = "writer",
        title = id,
        pageKey = "",
    )

    @Test
    fun groupsConsecutiveEntriesByDayPreservingServerOrder() {
        val groups = journalGroups(listOf(entry("a", "Today"), entry("b", "Today"), entry("c", "Yesterday")))
        assertEquals(2, groups.size)
        assertEquals("Today", groups[0].day)
        assertEquals(listOf("a", "b"), groups[0].entries.map { it.id })
        assertEquals("Yesterday", groups[1].day)
        assertEquals(listOf("c"), groups[1].entries.map { it.id })
    }

    @Test
    fun aLaterGroupWithTheSameDayLabelStaysSeparate() {
        val groups = journalGroups(listOf(entry("a", "Today"), entry("b", "Yesterday"), entry("c", "Today")))
        assertEquals(3, groups.size)
        assertEquals(listOf("Today", "Yesterday", "Today"), groups.map { it.day })
        assertEquals(listOf("a"), groups[0].entries.map { it.id })
        assertEquals(listOf("b"), groups[1].entries.map { it.id })
        assertEquals(listOf("c"), groups[2].entries.map { it.id })
    }

    @Test
    fun anEmptyJournalHasNoGroupsAndBlankDaysStillGroup() {
        assertTrue(journalGroups(emptyList()).isEmpty())
        val groups = journalGroups(listOf(entry("a", ""), entry("b", ""), entry("c", "30 December")))
        assertEquals(2, groups.size)
        assertEquals("", groups[0].day)
        assertEquals(listOf("a", "b"), groups[0].entries.map { it.id })
        assertEquals("30 December", groups[1].day)
    }
}
