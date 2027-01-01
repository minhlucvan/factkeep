package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-12 page history contract (no server, no native library):
 * `page.history` parsing on the shared AppState (version/from/by/when->whenLabel/current/folder,
 * order newest first, merged from < version, absent -> empty, pages[] entries too) and that the
 * rest of the page (body/comments/threads) still parses alongside it.
 */
class PageHistoryJsonTest {

    private val historyTwo = """,
          "history":[
            {"version":2,"from":2,"by":"Ana","when":"just now","current":true,"folder":""},
            {"version":1,"from":1,"by":"writer","when":"2 min ago","current":false,"folder":""}
          ]"""

    private val historyMerged = """,
          "history":[
            {"version":5,"from":3,"by":"writer","when":"just now","current":true,"folder":"handbook"},
            {"version":2,"from":2,"by":"Ana","when":"1 hour ago","current":false,"folder":""}
          ]"""

    private fun pageJson(historyField: String): String = """
        {"id":"p1","title":"Chioggia","kind":"Page","summary":"The price of a kilo of Chioggia is 50.",
         "author":"Ana","updated":"just now","approved":"Not approved",
         "properties":[],
         "body":["The price of a kilo of Chioggia is 50.","It is sweet, and a little salty."],
         "comments":[{"by":"Ana","when":"just now","text":"Is this the current price?"}],
         "threads":[{"id":"c1","when":"just now","resolved":false,"mayResolve":true,"said":[{"by":"Ana","when":"just now","text":"Is this the current price?"}]}]$historyField}
    """.trimIndent()

    private fun stateJson(pageField: String, pagesField: String = "[]"): String = """
        {
          "screen":"page","tab":"today",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":$pagesField,"item":null,
          "page":$pageField,
          "toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":0,"tasks":0,"news":0,"pages":1,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}
        }
    """.trimIndent()

    @Test
    fun parsesPageHistoryOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson(pageJson(historyTwo)))
        val page = state.page
        assertTrue("live page must be present", page != null)
        page!!
        assertEquals(2, page.history.size)
        // Newest first, server order kept.
        val newest = page.history[0]
        assertEquals(2, newest.version)
        assertEquals(2, newest.from)
        assertEquals("Ana", newest.by)
        assertEquals("just now", newest.whenLabel)
        assertTrue(newest.current)
        assertEquals("", newest.folder)
        val older = page.history[1]
        assertEquals(1, older.version)
        assertEquals(1, older.from)
        assertEquals("writer", older.by)
        assertEquals("2 min ago", older.whenLabel)
        assertFalse(older.current)
        assertEquals("", older.folder)
        // The rest of the page still parses alongside the history.
        assertEquals("Chioggia", page.title)
        assertEquals("Page", page.kind)
        assertEquals(2, page.body.size)
        assertEquals("It is sweet, and a little salty.", page.body[1])
        assertEquals(1, page.comments.size)
        assertEquals("Is this the current price?", page.comments[0].text)
        assertEquals(1, page.threads.size)
        assertEquals("c1", page.threads[0].id)
        assertEquals(1, page.threads[0].said.size)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun parsesMergedHistoryLinesAndFolders() {
        val state = StateJson.parseAppState(stateJson(pageJson(historyMerged)))
        val history = state.page!!.history
        assertEquals(2, history.size)
        val merged = history[0]
        assertEquals(5, merged.version)
        assertEquals(3, merged.from)
        assertTrue("from < version marks a merged burst", merged.from < merged.version)
        assertEquals("writer", merged.by)
        assertEquals("just now", merged.whenLabel)
        assertTrue(merged.current)
        assertEquals("handbook", merged.folder)
        assertEquals(2, history[1].version)
        assertEquals(2, history[1].from)
        assertEquals("1 hour ago", history[1].whenLabel)
        assertFalse(history[1].current)
        assertEquals("", history[1].folder)
    }

    @Test
    fun absentOrEmptyHistoryParsesToEmpty() {
        // Fixture pages / older state: no history member at all.
        val absent = StateJson.parseAppState(stateJson(pageJson("")))
        assertEquals(0, absent.page!!.history.size)
        assertEquals("Chioggia", absent.page!!.title)
        // Fixture pages now carry "history": [] explicitly.
        val empty = StateJson.parseAppState(stateJson(pageJson(""",
          "history":[]""")))
        assertEquals(0, empty.page!!.history.size)
        // The rest of the page is unaffected either way.
        assertEquals(1, empty.page!!.comments.size)
        assertEquals(2, empty.page!!.body.size)
    }

    @Test
    fun pagesArrayEntriesCarryHistoryToo() {
        val state = StateJson.parseAppState(stateJson("null", "[" + pageJson(historyTwo) + "]"))
        assertNull(state.page)
        assertEquals(1, state.pages.size)
        val page = state.pages[0]
        assertEquals(2, page.history.size)
        assertEquals("Ana", page.history[0].by)
        assertTrue(page.history[0].current)
        assertEquals("writer", page.history[1].by)
        assertFalse(page.history[1].current)
    }

    @Test
    fun historyRowsKeepEmptyStringsAndAnAbsentFromDefaultsToVersion() {
        val field = """,
          "history":[
            {"version":9,"from":6,"by":"Ana","when":"just now","current":true,"folder":"handbook"},
            {"version":4,"by":"","when":"","current":false,"folder":""},
            {"version":1,"from":1,"by":"writer","when":"2 min ago","current":false,"folder":"notes/chioggia"}
          ]"""
        val history = StateJson.parseAppState(stateJson(pageJson(field))).page!!.history
        assertEquals(3, history.size)
        // Order kept: merged current first, then an older line with no from/by/when/folder.
        assertEquals(9, history[0].version)
        assertEquals(6, history[0].from)
        assertEquals("handbook", history[0].folder)
        assertEquals(4, history[1].version)
        assertEquals("from absent defaults to version", 4, history[1].from)
        assertEquals("", history[1].by)
        assertEquals("", history[1].whenLabel)
        assertFalse(history[1].current)
        assertEquals("", history[1].folder)
        assertEquals(1, history[2].version)
        assertEquals("writer", history[2].by)
        assertEquals("2 min ago", history[2].whenLabel)
        assertEquals("notes/chioggia", history[2].folder)
    }
}
