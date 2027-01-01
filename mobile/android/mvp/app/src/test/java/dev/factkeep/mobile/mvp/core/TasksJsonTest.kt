package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-13 Tasks board contract (no server, no native library): taskBoard
 * parsing (groups order/names, line fields, made/madeMore, until, empty board, more, absent/null,
 * tolerant missing fields) and the exact JSON of openTasks / openTask.
 */
class TasksJsonTest {

    private fun stateJson(screen: String, extra: String): String = """
        {
          "screen":"$screen","tab":"today",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":[],"item":null,"page":null,
          "toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":0,"tasks":0,"news":0,"pages":0,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$extra
        }
    """.trimIndent()

    private val boardReady = """,
      "taskBoard":{"groups":[
        {"name":"You","lines":[
          {"key":"sys/tasks/b/check-price","title":"Check the price of Chioggia","where":"to_do","whereLabel":"To do","forName":"You","askedBy":"writer","pageTitle":"","made":[],"madeMore":0,"until":"2027-01-15"}
        ]},
        {"name":"writer","lines":[
          {"key":"sys/tasks/a/compare-offers","title":"Compare the two offers","where":"to_do","whereLabel":"To do","forName":"writer","askedBy":"You","pageTitle":"Chioggia","made":["Leaflet","Price sheet"],"madeMore":1,"until":""}
        ]},
        {"name":"Nobody yet","lines":[
          {"key":"sys/tasks/c/tidy-notes","title":"Tidy the notes","where":"to_do","whereLabel":"To do","forName":"Nobody yet","askedBy":"You","pageTitle":"","made":[],"madeMore":0,"until":""}
        ]}
      ],"total":3,"complete":true,"more":false}"""

    @Test
    fun parsesTaskBoardOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson("tasks", boardReady))
        assertEquals("tasks", state.screen)
        assertEquals("today", state.tab)
        val board = state.taskBoard
        assertTrue("taskBoard must be parsed", board != null)
        board!!
        // Groups in server order: You first, then others by name, Nobody yet last.
        assertEquals(listOf("You", "writer", "Nobody yet"), board.groups.map { it.name })
        assertEquals(listOf(1, 1, 1), board.groups.map { it.lines.size })
        assertEquals(3, board.total)
        assertTrue(board.complete)
        assertFalse(board.more)
        // Group "You": B, asked by writer, until set.
        val b = board.groups[0].lines[0]
        assertEquals("sys/tasks/b/check-price", b.key)
        assertEquals("Check the price of Chioggia", b.title)
        assertEquals("to_do", b.where)
        assertEquals("To do", b.whereLabel)
        assertEquals("You", b.forName)
        assertEquals("writer", b.askedBy)
        assertEquals("", b.pageTitle)
        assertEquals(emptyList<String>(), b.made)
        assertEquals(0, b.madeMore)
        assertEquals("2027-01-15", b.until)
        // Group "writer": A, on Chioggia, made list capped to two plus madeMore.
        val a = board.groups[1].lines[0]
        assertEquals("sys/tasks/a/compare-offers", a.key)
        assertEquals("Compare the two offers", a.title)
        assertEquals("writer", a.forName)
        assertEquals("You", a.askedBy)
        assertEquals("Chioggia", a.pageTitle)
        assertEquals(listOf("Leaflet", "Price sheet"), a.made)
        assertEquals(1, a.madeMore)
        assertEquals("", a.until)
        // Group "Nobody yet": C, no doer, asked by You.
        val c = board.groups[2].lines[0]
        assertEquals("sys/tasks/c/tidy-notes", c.key)
        assertEquals("Tidy the notes", c.title)
        assertEquals("Nobody yet", c.forName)
        assertEquals("You", c.askedBy)
        // The rest of the shared state is intact around it.
        assertNull(state.task)
        assertNull(state.trust)
        assertNull(state.page)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun toleratesMissingLineFieldsAndReadsTotalCompleteMore() {
        val field = """,
      "taskBoard":{"groups":[{"name":"Nobody yet","lines":[{"key":"k","title":"T","where":"to_do","whereLabel":"To do"}]}],"total":7,"complete":false,"more":true}"""
        val board = StateJson.parseAppState(stateJson("tasks", field)).taskBoard!!
        assertEquals(listOf("Nobody yet"), board.groups.map { it.name })
        val line = board.groups[0].lines[0]
        assertEquals("k", line.key)
        assertEquals("T", line.title)
        assertEquals("", line.forName)
        assertEquals("", line.askedBy)
        assertEquals("", line.pageTitle)
        assertEquals(emptyList<String>(), line.made)
        assertEquals(0, line.madeMore)
        assertEquals("", line.until)
        assertEquals(7, board.total)
        assertFalse(board.complete)
        assertTrue(board.more)
    }

    @Test
    fun emptyOrAbsentBoardParsesToEmptyOrNull() {
        val empty = StateJson.parseAppState(stateJson("tasks", """,
      "taskBoard":{"groups":[],"total":0,"complete":true,"more":false}""")).taskBoard
        assertTrue(empty != null)
        assertEquals(0, empty!!.groups.size)
        assertEquals(0, empty.total)
        assertTrue(empty.complete)
        assertFalse(empty.more)
        // Fixture and older state: explicit null, and no member at all.
        assertNull(StateJson.parseAppState(stateJson("today", ""","taskBoard":null""")).taskBoard)
        assertNull(StateJson.parseAppState(stateJson("today", "")).taskBoard)
        // The rest of the state parses either way.
        assertNull(StateJson.parseAppState(stateJson("tasks", "")).page)
    }

    @Test
    fun openTasksEventSerialisesToTheExactContractJson() {
        val event = JSONObject(AppEvent.OpenTasks.toJson())
        assertEquals("openTasks", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("openTasks", AppEvent.OpenTasks.type)
    }

    @Test
    fun openTaskEventSerialisesToTheExactContractJson() {
        val key = "sys/tasks/2026-12-31-cdebb9a98b8e/compare-offers"
        val event = JSONObject(AppEvent.OpenTask(key).toJson())
        assertEquals("openTask", event.getString("type"))
        assertEquals(key, event.getString("task"))
        assertEquals(2, event.length())
        assertEquals("openTask", AppEvent.OpenTask(key).type)
    }

    @Test
    fun tasksEventsRoundTripThroughTheParser() {
        assertEquals(AppEvent.OpenTasks, parseEvent("""{"type":"openTasks"}"""))
        assertEquals(AppEvent.OpenTasks, parseEvent(AppEvent.OpenTasks.toJson()))
        val key = "sys/tasks/2026-12-31-cdebb9a98b8e/check-price"
        assertEquals(AppEvent.OpenTask(key), parseEvent("""{"type":"openTask","task":"$key"}"""))
        assertEquals(AppEvent.OpenTask(key), parseEvent(AppEvent.OpenTask(key).toJson()))
        // Extra members are tolerated; malformed/missing task keys and unknown types are ignored.
        assertEquals(AppEvent.OpenTasks, parseEvent("""{"type":"openTasks","extra":1}"""))
        assertNull(parseEvent("""{"type":"openTask"}"""))
        assertNull(parseEvent("""{"type":"openTask","task":5}"""))
        assertNull(parseEvent("""{"type":"task"}"""))
    }
}
