package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-7 live Search contract (no server, no native library):
 * `search` parsing on the shared AppState (results/keys/title/line/by/when->whenLabel/total/complete,
 * order, absent or null -> null) and the exact JSON of the live-only `openSearch` / `find` events.
 */
class SearchJsonTest {

    private fun stateJson(screen: String, searchField: String): String = """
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
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$searchField
        }
    """.trimIndent()

    private val searchReady = """,
      "search":{"query":"chioggia","results":[
        {"key":"notes/chioggia","title":"Chioggia","line":"The price of a kilo of Chioggia is 50.","by":"Ana","when":"just now"},
        {"key":"notes/other","title":"Other page","line":"","by":"","when":""}
      ],"total":8,"complete":false}"""

    @Test
    fun parsesSearchResultsOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson("search", searchReady))
        assertEquals("search", state.screen)
        assertEquals("today", state.tab)
        val search = state.search
        assertTrue("search object must be parsed", search != null)
        search!!
        assertEquals("chioggia", search.query)
        assertEquals(2, search.results.size)
        val first = search.results[0]
        assertEquals("notes/chioggia", first.key)
        assertEquals("Chioggia", first.title)
        assertEquals("The price of a kilo of Chioggia is 50.", first.line)
        assertEquals("Ana", first.by)
        assertEquals("just now", first.whenLabel)
        // Empty strings stay empty (line/by/when may be empty), and order is server order.
        val second = search.results[1]
        assertEquals("notes/other", second.key)
        assertEquals("Other page", second.title)
        assertEquals("", second.line)
        assertEquals("", second.by)
        assertEquals("", second.whenLabel)
        assertEquals(8L, search.total)
        assertFalse(search.complete)
        // The rest of the shared state is intact around it.
        assertNull(state.page)
        assertNull(state.item)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun nullOrAbsentSearchParsesToNullAndLeavesOtherStateIntact() {
        val explicitNull = StateJson.parseAppState(stateJson("today", ""","search":null"""))
        assertNull(explicitNull.search)
        assertEquals("today", explicitNull.screen)
        assertEquals("ready", explicitNull.connection?.status)
        // Older state / fixture-shaped JSON has no search member at all.
        val absent = StateJson.parseAppState(stateJson("today", ""))
        assertNull(absent.search)
        assertEquals("today", absent.screen)
        assertNull(absent.page)
    }

    @Test
    fun searchEventsSerialiseToTheExactContractJson() {
        val open = JSONObject(AppEvent.OpenSearch.toJson())
        assertEquals("openSearch", open.getString("type"))
        assertEquals(1, open.length())
        val find = JSONObject(AppEvent.Find("where is the source").toJson())
        assertEquals("find", find.getString("type"))
        assertEquals("where is the source", find.getString("query"))
        assertEquals(2, find.length())
        // The shell sends the trimmed query; the event itself keeps the string it is given.
        val padded = JSONObject(AppEvent.Find("  price  ").toJson())
        assertEquals("find", padded.getString("type"))
        assertEquals("  price  ", padded.getString("query"))
        assertEquals("openSearch", AppEvent.OpenSearch.type)
        assertEquals("find", AppEvent.Find("x").type)
    }

    @Test
    fun searchEventsRoundTripThroughTheParserAndRejectMissingFields() {
        assertEquals(AppEvent.OpenSearch, parseEvent("""{"type":"openSearch"}"""))
        assertEquals(AppEvent.OpenSearch, parseEvent(AppEvent.OpenSearch.toJson()))
        assertEquals(AppEvent.Find("chioggia"), parseEvent("""{"type":"find","query":"chioggia"}"""))
        assertEquals(AppEvent.Find("The price"), parseEvent(AppEvent.Find("The price").toJson()))
        // Malformed search events are ignored (null), like every other undecodable event.
        assertNull(parseEvent("""{"type":"find"}"""))
        assertNull(parseEvent("""{"type":"find","query":5}"""))
    }
}
