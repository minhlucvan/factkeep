package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.SearchResultItem
import dev.factkeep.mobile.mvp.model.SearchState
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Pure JVM tests for the Search summary / empty copy (the web's web/app/found/index.tsx wording):
 * empty query, no match, N pages, and "The best N of M pages" when the server total exceeds the rows.
 */
class SearchSummaryTest {

    private fun item(key: String) = SearchResultItem(key = key, title = key, line = "", by = "", whenLabel = "")

    @Test
    fun emptyQuerySaysTypeAWord() {
        assertEquals("Type a word.", searchSummary(null))
        assertEquals("Type a word.", searchSummary(SearchState(query = "")))
        assertEquals("Type a word.", searchSummary(SearchState(query = "   ", results = listOf(item("a")))))
    }

    @Test
    fun noResultsUsesTheWebsNoMatchSentence() {
        assertEquals(
            "No page has these words. Try fewer, or another one.",
            searchSummary(SearchState(query = "zzzz", results = emptyList(), total = 0, complete = true)),
        )
    }

    @Test
    fun resultsUsePageOrPagesForTheRowsReturned() {
        assertEquals("1 page", searchSummary(SearchState(query = "chioggia", results = listOf(item("a")), total = 1, complete = true)))
        assertEquals("2 pages", searchSummary(SearchState(query = "price", results = listOf(item("a"), item("b")), total = 2, complete = true)))
        // total smaller than the rows (inconsistent server answer) still counts the rows shown.
        assertEquals("2 pages", searchSummary(SearchState(query = "x", results = listOf(item("a"), item("b")), total = 0, complete = true)))
    }

    @Test
    fun bestNOfMPagesWhenTheServerTotalExceedsTheRows() {
        assertEquals(
            "The best 2 of 8 pages",
            searchSummary(SearchState(query = "seed", results = listOf(item("a"), item("b")), total = 8, complete = false)),
        )
        assertEquals(
            "The best 1 of 2 pages",
            searchSummary(SearchState(query = "seed", results = listOf(item("a")), total = 2, complete = true)),
        )
    }

    @Test
    fun theSummaryUsesTheSearchedQueryNotTheDraftText() {
        // What the screen draws is driven by state.search only: a draft text that was never submitted
        // cannot turn the copy into "No page has these words..." because query is still empty.
        val initial = SearchState(query = "", results = emptyList(), total = 0, complete = true)
        assertEquals("Type a word.", searchSummary(initial))
    }
}
