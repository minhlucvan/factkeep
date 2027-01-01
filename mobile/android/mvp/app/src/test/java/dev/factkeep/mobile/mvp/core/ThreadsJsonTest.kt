package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-6 live thread contract (no server, no native library):
 * `page.threads` parsing (open then resolved, mayResolve, said lines) and the exact JSON of the four
 * live-only thread events (`pageComment`, `threadReply`, `threadResolve`, `threadReopen`).
 */
class ThreadsJsonTest {

    private val threadsArray = """[
      {"id":"c1","when":"just now","resolved":false,"mayResolve":true,"said":[
        {"by":"Ana","when":"just now","text":"Is this the current price?"},
        {"by":"Ana","when":"just now","text":"The market sheet says 50."}
      ]},
      {"id":"c2","when":"2 min ago","resolved":true,"mayResolve":false,"said":[
        {"by":"Ines","when":"2 min ago","text":"This price needs a source."}
      ]}
    ]""".trimIndent()

    /** State JSON shaped like the live core's output; [threadsField] is either "" or a threads member. */
    private fun stateJson(threadsField: String): String = """
        {
          "screen":"page","tab":"today",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":[],"item":null,
          "page":{"id":"p1","title":"Chioggia","kind":"Page","summary":"The price of a kilo of Chioggia is 50.",
            "author":"Ana","updated":"just now","approved":"Not approved",
            "properties":[],"body":["The price of a kilo of Chioggia is 50."],
            "comments":[
              {"by":"Ana","when":"just now","text":"Is this the current price?"},
              {"by":"Ana","when":"just now","text":"The market sheet says 50."}
            ]$threadsField},
          "toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":0,"tasks":0,"news":0,"pages":1,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}
        }
    """.trimIndent()

    @Test
    fun parsesThreadsOnTheOpenPage() {
        val state = StateJson.parseAppState(stateJson(",\n\"threads\":$threadsArray"))
        val page = state.page
        assertTrue("live page must be present", page != null)
        page!!
        assertEquals(2, page.threads.size)
        val open = page.threads[0]
        assertEquals("c1", open.id)
        assertEquals("just now", open.whenLabel)
        assertFalse(open.resolved)
        assertTrue(open.mayResolve)
        assertEquals(2, open.said.size)
        assertEquals("Ana", open.said[0].by)
        assertEquals("just now", open.said[0].whenLabel)
        assertEquals("Is this the current price?", open.said[0].text)
        assertEquals("The market sheet says 50.", open.said[1].text)
        val resolved = page.threads[1]
        assertEquals("c2", resolved.id)
        assertEquals("2 min ago", resolved.whenLabel)
        assertTrue(resolved.resolved)
        assertFalse(resolved.mayResolve)
        assertEquals(1, resolved.said.size)
        assertEquals("Ines", resolved.said[0].by)
        assertEquals("This price needs a source.", resolved.said[0].text)
        // The flat comments list is still parsed unchanged and matches the said lines in order.
        assertEquals(2, page.comments.size)
        assertEquals("Is this the current price?", page.comments[0].text)
        assertEquals("The market sheet says 50.", page.comments[1].text)
        assertEquals(page.comments[0].text, open.said[0].text)
    }

    @Test
    fun absentOrEmptyThreadsParseToAnEmptyList() {
        val empty = StateJson.parseAppState(stateJson(",\n\"threads\":[]"))
        assertEquals(emptyList<Any>(), empty.page?.threads)
        assertEquals(2, empty.page?.comments?.size)
        // Older state (or a fixture-shaped page) has no threads member at all: empty, not an error.
        val absent = StateJson.parseAppState(stateJson(""))
        assertEquals(emptyList<Any>(), absent.page?.threads)
        assertEquals("Chioggia", absent.page?.title)
    }

    @Test
    fun threadEventsSerialiseToTheExactContractJson() {
        val comment = JSONObject(AppEvent.PageComment("Where is the source for this price?").toJson())
        assertEquals("pageComment", comment.getString("type"))
        assertEquals("Where is the source for this price?", comment.getString("text"))
        assertEquals(2, comment.length())

        val reply = JSONObject(AppEvent.ThreadReply("c1", "The market sheet says 50.").toJson())
        assertEquals("threadReply", reply.getString("type"))
        assertEquals("c1", reply.getString("thread"))
        assertEquals("The market sheet says 50.", reply.getString("text"))
        assertEquals(2 + 1, reply.length())

        val resolve = JSONObject(AppEvent.ThreadResolve("c1").toJson())
        assertEquals("threadResolve", resolve.getString("type"))
        assertEquals("c1", resolve.getString("thread"))
        assertEquals(2, resolve.length())

        val reopen = JSONObject(AppEvent.ThreadReopen("c1").toJson())
        assertEquals("threadReopen", reopen.getString("type"))
        assertEquals("c1", reopen.getString("thread"))
        assertEquals(2, reopen.length())

        assertEquals("pageComment", AppEvent.PageComment("x").type)
        assertEquals("threadReply", AppEvent.ThreadReply("c1", "x").type)
        assertEquals("threadResolve", AppEvent.ThreadResolve("c1").type)
        assertEquals("threadReopen", AppEvent.ThreadReopen("c1").type)
    }

    @Test
    fun threadEventsRoundTripThroughTheParserAndRejectMissingFields() {
        val comment = AppEvent.PageComment("Where is the source for this price?")
        val reply = AppEvent.ThreadReply("c1", "The market sheet says 50.")
        val resolve = AppEvent.ThreadResolve("c1")
        val reopen = AppEvent.ThreadReopen("c1")
        assertEquals(comment, parseEvent(comment.toJson()))
        assertEquals(reply, parseEvent(reply.toJson()))
        assertEquals(resolve, parseEvent(resolve.toJson()))
        assertEquals(reopen, parseEvent(reopen.toJson()))
        // Malformed thread events are ignored (null), like every other undecodable event.
        assertNull(parseEvent("""{"type":"threadReply","thread":"c1"}"""))
        assertNull(parseEvent("""{"type":"threadResolve"}"""))
        assertNull(parseEvent("""{"type":"threadReopen"}"""))
        assertNull(parseEvent("""{"type":"pageComment"}"""))
    }
}
