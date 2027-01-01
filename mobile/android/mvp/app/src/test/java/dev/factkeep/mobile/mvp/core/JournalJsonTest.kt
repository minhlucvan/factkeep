package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-8 live Journal contract (no server, no native library):
 * `journal` parsing on the shared AppState (entries/ids/when->whenLabel/day/sentence/act/by/title/
 * pageKey, order, empty strings, complete, absent or null -> null) and the exact JSON of the
 * live-only `openJournal` event.
 */
class JournalJsonTest {

    private fun stateJson(screen: String, journalField: String): String = """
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
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$journalField
        }
    """.trimIndent()

    private val journalReady = """,
      "journal":{"entries":[
        {"id":"2026-12-31T01:47:00.376Z|agents/writer|did|How we work here","when":"1 min ago","day":"Today","sentence":"writer wrote How we work here","act":"did","by":"writer","title":"How we work here","pageKey":"handbook/how-we-work"},
        {"id":"2026-12-31T01:47:00.317Z|people/ana|did|price/chioggia","when":"2 min ago","day":"Today","sentence":"You wrote price/chioggia","act":"did","by":"Ana","title":"price/chioggia","pageKey":"price/chioggia"},
        {"id":"2026-12-30T09:00:00.000Z|agents/writer|learned|Chioggia","when":"","day":"Yesterday","sentence":"writer wrote Chioggia","act":"learned","by":"","title":"Chioggia","pageKey":""}
      ],"complete":false}"""

    @Test
    fun parsesJournalEntriesOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson("journal", journalReady))
        assertEquals("journal", state.screen)
        assertEquals("today", state.tab)
        val journal = state.journal
        assertTrue("journal object must be parsed", journal != null)
        journal!!
        assertEquals(3, journal.entries.size)
        assertFalse(journal.complete)
        val first = journal.entries[0]
        assertEquals("2026-12-31T01:47:00.376Z|agents/writer|did|How we work here", first.id)
        assertEquals("1 min ago", first.whenLabel)
        assertEquals("Today", first.day)
        assertEquals("writer wrote How we work here", first.sentence)
        assertEquals("did", first.act)
        assertEquals("writer", first.by)
        assertEquals("How we work here", first.title)
        assertEquals("handbook/how-we-work", first.pageKey)
        val second = journal.entries[1]
        assertEquals("You wrote price/chioggia", second.sentence)
        assertEquals("price/chioggia", second.pageKey)
        // Empty strings stay empty and server order (newest first) is preserved.
        val third = journal.entries[2]
        assertEquals("Yesterday", third.day)
        assertEquals("writer wrote Chioggia", third.sentence)
        assertEquals("learned", third.act)
        assertEquals("", third.whenLabel)
        assertEquals("", third.by)
        assertEquals("", third.pageKey)
        // The rest of the shared state is intact around it.
        assertNull(state.page)
        assertNull(state.item)
        assertNull(state.search)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun nullOrAbsentJournalParsesToNullAndLeavesOtherStateIntact() {
        val explicitNull = StateJson.parseAppState(stateJson("journal", ""","journal":null"""))
        assertNull(explicitNull.journal)
        assertEquals("journal", explicitNull.screen)
        assertEquals("ready", explicitNull.connection?.status)
        // Older state / fixture-shaped JSON has no journal member at all.
        val absent = StateJson.parseAppState(stateJson("today", ""))
        assertNull(absent.journal)
        assertEquals("today", absent.screen)
        assertNull(absent.page)
    }

    @Test
    fun emptyJournalParsesToNoEntriesAndKeepsComplete() {
        val empty = StateJson.parseAppState(stateJson("journal", ""","journal":{"entries":[],"complete":true}"""))
        val journal = empty.journal
        assertTrue(journal != null)
        assertEquals(0, journal!!.entries.size)
        assertTrue(journal.complete)
        // complete=false with no entries is still a truthful empty list.
        val partial = StateJson.parseAppState(stateJson("journal", ""","journal":{"entries":[],"complete":false}""")).journal
        assertTrue(partial != null)
        assertEquals(0, partial!!.entries.size)
        assertFalse(partial.complete)
    }

    @Test
    fun openJournalEventSerialisesToTheExactContractJson() {
        val event = JSONObject(AppEvent.OpenJournal.toJson())
        assertEquals("openJournal", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("openJournal", AppEvent.OpenJournal.type)
        val parsed = JSONObject("""{"type":"openJournal"}""")
        assertEquals("openJournal", parsed.getString("type"))
        assertEquals(1, parsed.length())
    }

    @Test
    fun openJournalEventRoundTripsThroughTheParser() {
        assertEquals(AppEvent.OpenJournal, parseEvent("""{"type":"openJournal"}"""))
        assertEquals(AppEvent.OpenJournal, parseEvent(AppEvent.OpenJournal.toJson()))
        // Unknown / malformed journal-ish events are ignored (null), like every undecodable event.
        assertNull(parseEvent("""{"type":"journal"}"""))
        assertNull(parseEvent("""{"type":"openJournal"""))
        // Extra members are tolerated (the Rust core ignores unknown fields too).
        assertEquals(AppEvent.OpenJournal, parseEvent("""{"type":"openJournal","entries":[]}"""))
    }
}
