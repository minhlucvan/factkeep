package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-14 page editor contract (no server, no native library):
 * `edit` parsing on the shared AppState (key/title/raw Markdown body/version, screen "edit", the
 * page kept alongside it, absent/null -> null, tolerant missing fields, empty body).
 */
class EditJsonTest {

    private fun stateJson(screen: String, extra: String, pageField: String = "null"): String = """
        {
          "screen":"$screen","tab":"today",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":[],"item":null,"page":$pageField,
          "toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":0,"tasks":0,"news":0,"pages":0,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$extra
        }
    """.trimIndent()

    private val pageJson = """
        {"id":"notes/chioggia","title":"Chioggia","kind":"Page","summary":"The price of a kilo of Chioggia is 50.",
          "author":"writer","updated":"just now","approved":"Not approved","properties":[],
          "body":["The price of a kilo of Chioggia is 50."],"comments":[],"threads":[],"history":[]}
    """.trimIndent()

    @Test
    fun parsesEditOnTheSharedStateAndKeepsThePage() {
        val extra = """,
      "edit":{"key":"notes/chioggia","title":"Chioggia","body":"# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n","version":3}"""
        val state = StateJson.parseAppState(stateJson("edit", extra, pageJson))
        assertEquals("edit", state.screen)
        val edit = state.edit
        assertTrue("edit must be parsed", edit != null)
        edit!!
        assertEquals("notes/chioggia", edit.key)
        assertEquals("Chioggia", edit.title)
        // The body is the raw stored Markdown, newlines and heading included.
        assertEquals("# Chioggia\n\nThe price of a kilo of Chioggia is 50.\n\nIt is sweet, and a little salty.\n", edit.body)
        assertEquals(3, edit.version)
        // The page is kept alongside the edit state; the rest of the state is intact.
        assertEquals("Chioggia", state.page?.title)
        assertEquals("notes/chioggia", state.page?.id)
        assertNull(state.taskBoard)
        assertNull(state.task)
        assertNull(state.trust)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun toleratesMissingEditFields() {
        val keyOnly = StateJson.parseAppState(stateJson("edit", ""","edit":{"key":"notes/x"}""")).edit!!
        assertEquals("notes/x", keyOnly.key)
        assertEquals("", keyOnly.title)
        assertEquals("", keyOnly.body)
        assertEquals(0, keyOnly.version)
        val partial = StateJson.parseAppState(stateJson("edit", ""","edit":{"title":"T","version":7}""")).edit!!
        assertEquals("", partial.key)
        assertEquals("T", partial.title)
        assertEquals("", partial.body)
        assertEquals(7, partial.version)
    }

    @Test
    fun absentOrNullEditParsesToNull() {
        assertNull(StateJson.parseAppState(stateJson("edit", ""","edit":null""")).edit)
        assertNull(StateJson.parseAppState(stateJson("page", "")).edit)
        val board = StateJson.parseAppState(stateJson("tasks", ""","taskBoard":{"groups":[],"total":0,"complete":true,"more":false}"""))
        assertNull(board.edit)
        assertTrue(board.taskBoard != null)
    }

    @Test
    fun emptyBodyAndLargeVersionParseAsGiven() {
        val edit = StateJson.parseAppState(stateJson("edit", ""","edit":{"key":"k","title":"T","body":"","version":12}""")).edit!!
        assertEquals("k", edit.key)
        assertEquals("T", edit.title)
        assertEquals("", edit.body)
        assertEquals(12, edit.version)
        // A title-only Markdown body and CRLF/newlines are kept verbatim by the parser.
        val raw = "# T\r\n\r\nline one\nline two"
        val rawJson = "\"# T\\r\\n\\r\\nline one\\nline two\""
        val parsed = StateJson.parseAppState(stateJson("edit", ""","edit":{"key":"k","title":"T","body":$rawJson,"version":1}""")).edit!!
        assertEquals(raw, parsed.body)
    }
}
