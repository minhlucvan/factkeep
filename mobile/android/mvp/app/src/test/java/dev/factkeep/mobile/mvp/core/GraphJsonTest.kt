package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-9 live Graph contract (no server, no native library):
 * `graph` parsing on the shared AppState (things/lines with every field, order, pageKey/standing/
 * value, behind, total/complete, absent or null -> null) and the exact JSON of the live-only
 * `openGraph` event.
 */
class GraphJsonTest {

    private fun stateJson(screen: String, graphField: String): String = """
        {
          "screen":"$screen","tab":"today",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":[],
          "item":null,"page":null,"toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":0,"tasks":0,"news":0,"pages":0,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$graphField
        }
    """.trimIndent()

    private val graphReady = """,
      "graph":{"things":[
        {"key":"agents/writer","title":"writer","kind":"agent","place":"agents","standing":"","value":"","pageKey":""},
        {"key":"handbook/how-we-work","title":"How we work here","kind":"page","place":"handbook","standing":"waits","value":"","pageKey":"handbook/how-we-work"},
        {"key":"notes/chioggia","title":"Chioggia","kind":"page","place":"notes","standing":"nobody","value":"","pageKey":"notes/chioggia"},
        {"key":"people/ana","title":"ana","kind":"person","place":"people","standing":"","value":"","pageKey":""},
        {"key":"price/chioggia","title":"chioggia","kind":"value","place":"price","standing":"nobody","value":"50","pageKey":""}
      ],"lines":[
        {"id":"handbook/how-we-work|agents/writer|made","sentence":"How we work here was made by writer","kind":"made","fromKey":"handbook/how-we-work","fromTitle":"How we work here","toKey":"agents/writer","toTitle":"writer","behind":false},
        {"id":"notes/chioggia|agents/writer|made","sentence":"Chioggia was made by writer","kind":"made","fromKey":"notes/chioggia","fromTitle":"Chioggia","toKey":"agents/writer","toTitle":"writer","behind":true},
        {"id":"price/chioggia|people/ana|made","sentence":"price/chioggia was made by Ana","kind":"made","fromKey":"price/chioggia","fromTitle":"price/chioggia","toKey":"people/ana","toTitle":"Ana","behind":false}
      ],"total":5,"complete":false}"""

    @Test
    fun parsesGraphThingsAndLinesOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson("graph", graphReady))
        assertEquals("graph", state.screen)
        assertEquals("today", state.tab)
        val graph = state.graph
        assertTrue("graph object must be parsed", graph != null)
        graph!!
        assertEquals(5, graph.things.size)
        assertEquals(3, graph.lines.size)
        assertEquals(5L, graph.total)
        assertFalse(graph.complete)
        // Things keep server order; agent: no standing/value/pageKey.
        val writer = graph.things[0]
        assertEquals("agents/writer", writer.key)
        assertEquals("writer", writer.title)
        assertEquals("agent", writer.kind)
        assertEquals("agents", writer.place)
        assertEquals("", writer.standing)
        assertEquals("", writer.value)
        assertEquals("", writer.pageKey)
        // A page carries its key as pageKey and its raw standing.
        val handbook = graph.things[1]
        assertEquals("handbook/how-we-work", handbook.key)
        assertEquals("How we work here", handbook.title)
        assertEquals("page", handbook.kind)
        assertEquals("handbook", handbook.place)
        assertEquals("waits", handbook.standing)
        assertEquals("", handbook.value)
        assertEquals("handbook/how-we-work", handbook.pageKey)
        // A value carries value "50" and is not tappable.
        val price = graph.things[4]
        assertEquals("price/chioggia", price.key)
        assertEquals("chioggia", price.title)
        assertEquals("value", price.kind)
        assertEquals("price", price.place)
        assertEquals("nobody", price.standing)
        assertEquals("50", price.value)
        assertEquals("", price.pageKey)
        // Lines keep server order and every field, including behind.
        val first = graph.lines[0]
        assertEquals("handbook/how-we-work|agents/writer|made", first.id)
        assertEquals("How we work here was made by writer", first.sentence)
        assertEquals("made", first.kind)
        assertEquals("handbook/how-we-work", first.fromKey)
        assertEquals("How we work here", first.fromTitle)
        assertEquals("agents/writer", first.toKey)
        assertEquals("writer", first.toTitle)
        assertFalse(first.behind)
        val second = graph.lines[1]
        assertEquals("Chioggia was made by writer", second.sentence)
        assertTrue(second.behind)
        val third = graph.lines[2]
        assertEquals("price/chioggia was made by Ana", third.sentence)
        assertEquals("price/chioggia", third.fromTitle)
        assertEquals("Ana", third.toTitle)
        assertFalse(third.behind)
        // The rest of the shared state is intact around it.
        assertNull(state.page)
        assertNull(state.item)
        assertNull(state.search)
        assertNull(state.journal)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun nullOrAbsentGraphParsesToNullAndLeavesOtherStateIntact() {
        val explicitNull = StateJson.parseAppState(stateJson("graph", ""","graph":null"""))
        assertNull(explicitNull.graph)
        assertEquals("graph", explicitNull.screen)
        assertEquals("ready", explicitNull.connection?.status)
        // Older state / fixture-shaped JSON has no graph member at all.
        val absent = StateJson.parseAppState(stateJson("today", ""))
        assertNull(absent.graph)
        assertEquals("today", absent.screen)
        assertNull(absent.page)
    }

    @Test
    fun emptyGraphParsesToNoThingsOrLinesAndKeepsComplete() {
        val empty = StateJson.parseAppState(stateJson("graph", ""","graph":{"things":[],"lines":[],"total":0,"complete":true}"""))
        val graph = empty.graph
        assertTrue(graph != null)
        assertEquals(0, graph!!.things.size)
        assertEquals(0, graph.lines.size)
        assertEquals(0L, graph.total)
        assertTrue(graph.complete)
        // complete=false with rows is still parsed truthfully.
        val partial = StateJson.parseAppState(stateJson("graph", ""","graph":{"things":[],"lines":[],"total":5400,"complete":false}""")).graph
        assertTrue(partial != null)
        assertEquals(5400L, partial!!.total)
        assertFalse(partial.complete)
    }

    @Test
    fun openGraphEventSerialisesToTheExactContractJson() {
        val event = JSONObject(AppEvent.OpenGraph.toJson())
        assertEquals("openGraph", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("openGraph", AppEvent.OpenGraph.type)
        val parsed = JSONObject("""{"type":"openGraph"}""")
        assertEquals("openGraph", parsed.getString("type"))
        assertEquals(1, parsed.length())
    }

    @Test
    fun openGraphEventRoundTripsThroughTheParser() {
        assertEquals(AppEvent.OpenGraph, parseEvent("""{"type":"openGraph"}"""))
        assertEquals(AppEvent.OpenGraph, parseEvent(AppEvent.OpenGraph.toJson()))
        // Unknown / malformed graph-ish events are ignored (null); extra members are tolerated.
        assertNull(parseEvent("""{"type":"graph"}"""))
        assertNull(parseEvent("{\"type\":\"openGraph\""))
        assertEquals(AppEvent.OpenGraph, parseEvent("""{"type":"openGraph","things":[]}"""))
    }
}
