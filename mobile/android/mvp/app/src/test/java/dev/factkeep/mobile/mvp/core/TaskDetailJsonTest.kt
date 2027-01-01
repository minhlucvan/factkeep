package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-13 task detail contract: task parsing (goal, meta, page/until,
 * note, made/blockedBy/needsYes/missing refs, steps oldest first with action/words/when->whenLabel,
 * absent/null -> null, tolerant missing fields).
 */
class TaskDetailJsonTest {

    private fun stateJson(extra: String): String = """
        {
          "screen":"task","tab":"today",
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

    private val detailReady = """,
      "task":{"key":"sys/tasks/2026-12-31-a/compare-offers","title":"Compare the two offers","where":"to_do","whereLabel":"To do",
        "goal":"Check both offers line by line.\n\nSay which one is better and why.",
        "forName":"writer","askedBy":"You","askedWhen":"just now",
        "pageKey":"notes/chioggia","pageTitle":"Chioggia","until":"","note":"Look at both sheets first.",
        "made":[{"key":"notes/leaflet","title":"Leaflet"},{"key":"notes/price-sheet","title":"Price sheet"}],
        "blockedBy":[{"key":"sys/tasks/other","title":"Other task"}],
        "needsYes":[{"key":"notes/tips","title":"Tips"}],
        "missing":[{"key":"sys/tasks/gone","title":"Gone task"}],
        "steps":[
          {"version":1,"when":"just now","byName":"You","action":"started it","words":""},
          {"version":2,"when":"2 min ago","byName":"writer","action":"took it","words":"On it now."},
          {"version":3,"when":"1 min ago","byName":"writer","action":"answered","words":"It is 50."}
        ]}"""

    @Test
    fun parsesTaskDetailOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson(detailReady))
        assertEquals("task", state.screen)
        val task = state.task
        assertTrue("task must be parsed", task != null)
        task!!
        assertEquals("sys/tasks/2026-12-31-a/compare-offers", task.key)
        assertEquals("Compare the two offers", task.title)
        assertEquals("to_do", task.where)
        assertEquals("To do", task.whereLabel)
        // Goal keeps its paragraphs; the core already stripped the title line.
        assertEquals("Check both offers line by line.\n\nSay which one is better and why.", task.goal)
        assertEquals("writer", task.forName)
        assertEquals("You", task.askedBy)
        assertEquals("just now", task.askedWhen)
        assertEquals("notes/chioggia", task.pageKey)
        assertEquals("Chioggia", task.pageTitle)
        assertEquals("", task.until)
        assertEquals("Look at both sheets first.", task.note)
        // Refs: key + title, order kept.
        assertEquals(2, task.made.size)
        assertEquals("notes/leaflet", task.made[0].key)
        assertEquals("Leaflet", task.made[0].title)
        assertEquals("Price sheet", task.made[1].title)
        assertEquals(1, task.blockedBy.size)
        assertEquals("sys/tasks/other", task.blockedBy[0].key)
        assertEquals("Other task", task.blockedBy[0].title)
        assertEquals(1, task.needsYes.size)
        assertEquals("notes/tips", task.needsYes[0].key)
        assertEquals("Tips", task.needsYes[0].title)
        assertEquals(1, task.missing.size)
        assertEquals("Gone task", task.missing[0].title)
        // Steps: oldest first, every field, words kept (empty when none).
        assertEquals(3, task.steps.size)
        val first = task.steps[0]
        assertEquals(1, first.version)
        assertEquals("just now", first.whenLabel)
        assertEquals("You", first.byName)
        assertEquals("started it", first.action)
        assertEquals("", first.words)
        val second = task.steps[1]
        assertEquals(2, second.version)
        assertEquals("2 min ago", second.whenLabel)
        assertEquals("writer", second.byName)
        assertEquals("took it", second.action)
        assertEquals("On it now.", second.words)
        val third = task.steps[2]
        assertEquals(3, third.version)
        assertEquals("answered", third.action)
        assertEquals("It is 50.", third.words)
        // The rest of the shared state is intact; no board is carried on the detail screen.
        assertNull(state.taskBoard)
        assertNull(state.page)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun toleratesMissingTaskFields() {
        val minimal = StateJson.parseAppState(stateJson(""",
      "task":{"key":"k","title":"T"}""")).task!!
        assertEquals("k", minimal.key)
        assertEquals("T", minimal.title)
        assertEquals("", minimal.where)
        assertEquals("", minimal.whereLabel)
        assertEquals("", minimal.goal)
        assertEquals("", minimal.forName)
        assertEquals("", minimal.askedBy)
        assertEquals("", minimal.askedWhen)
        assertEquals("", minimal.pageKey)
        assertEquals("", minimal.pageTitle)
        assertEquals("", minimal.until)
        assertEquals("", minimal.note)
        assertEquals(0, minimal.made.size)
        assertEquals(0, minimal.blockedBy.size)
        assertEquals(0, minimal.needsYes.size)
        assertEquals(0, minimal.missing.size)
        assertEquals(0, minimal.steps.size)
    }

    @Test
    fun absentOrNullTaskParsesToNull() {
        assertNull(StateJson.parseAppState(stateJson(""","task":null""")).task)
        assertNull(StateJson.parseAppState(stateJson("")).task)
        // Fixture/board-only state carries neither.
        val boardOnly = StateJson.parseAppState(stateJson(""","taskBoard":{"groups":[],"total":0,"complete":true,"more":false}"""))
        assertNull(boardOnly.task)
        assertTrue(boardOnly.taskBoard != null)
    }

    @Test
    fun emptyRefArraysAndStepsStayEmpty() {
        val empty = StateJson.parseAppState(stateJson(""",
      "task":{"key":"k","title":"T","where":"done","whereLabel":"Done","made":[],"blockedBy":[],"needsYes":[],"missing":[],"steps":[]}""")).task!!
        assertEquals("done", empty.where)
        assertEquals("Done", empty.whereLabel)
        assertEquals(0, empty.made.size)
        assertEquals(0, empty.blockedBy.size)
        assertEquals(0, empty.needsYes.size)
        assertEquals(0, empty.missing.size)
        assertEquals(0, empty.steps.size)
    }
}
