package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-10 live Members contract (no server, no native library):
 * `members` parsing on the shared AppState (every field incl. byHand/you/heard, order, complete,
 * absent or null -> null, empty members) and the exact JSON of the live-only `openMembers` event.
 */
class MembersJsonTest {

    private fun stateJson(screen: String, membersField: String): String = """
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
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$membersField
        }
    """.trimIndent()

    private val membersReady = """,
      "members":{"members":[
        {"key":"people/ana","name":"Ana","kind":"person","role":"manage","may":"looks after it","you":true,"stands":"","place":"","quiet":false,"byHand":false,"heard":""},
        {"key":"agents/writer","name":"writer","kind":"agent","role":"work","may":"writes","you":false,"stands":"team","place":"writes","quiet":false,"byHand":true,"heard":"3 min ago"},
        {"key":"agents/scout","name":"scout","kind":"agent","role":"read","may":"sees","you":false,"stands":"out","place":"sees","quiet":true,"byHand":false,"heard":"2 hours ago"}
      ],"complete":false}"""

    @Test
    fun parsesMembersOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson("members", membersReady))
        assertEquals("members", state.screen)
        assertEquals("today", state.tab)
        val members = state.members
        assertTrue("members object must be parsed", members != null)
        members!!
        assertEquals(3, members.members.size)
        assertFalse(members.complete)
        // Order is kept exactly as the core gives it (people first, then agents).
        val ana = members.members[0]
        assertEquals("people/ana", ana.key)
        assertEquals("Ana", ana.name)
        assertEquals("person", ana.kind)
        assertEquals("manage", ana.role)
        assertEquals("looks after it", ana.may)
        assertTrue(ana.you)
        assertEquals("", ana.stands)
        assertEquals("", ana.place)
        assertFalse(ana.quiet)
        assertFalse(ana.byHand)
        assertEquals("", ana.heard)
        val writer = members.members[1]
        assertEquals("agents/writer", writer.key)
        assertEquals("writer", writer.name)
        assertEquals("agent", writer.kind)
        assertEquals("work", writer.role)
        assertEquals("writes", writer.may)
        assertFalse(writer.you)
        assertEquals("team", writer.stands)
        assertEquals("writes", writer.place)
        assertFalse(writer.quiet)
        assertTrue(writer.byHand)
        assertEquals("3 min ago", writer.heard)
        // A quiet agent that has been let go keeps its raw stands/quiet/heard.
        val scout = members.members[2]
        assertEquals("agents/scout", scout.key)
        assertEquals("scout", scout.name)
        assertEquals("agent", scout.kind)
        assertEquals("read", scout.role)
        assertEquals("sees", scout.may)
        assertEquals("out", scout.stands)
        assertEquals("sees", scout.place)
        assertTrue(scout.quiet)
        assertFalse(scout.byHand)
        assertEquals("2 hours ago", scout.heard)
        // The rest of the shared state is intact around it.
        assertNull(state.graph)
        assertNull(state.journal)
        assertNull(state.search)
        assertNull(state.page)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun nullOrAbsentMembersParsesToNullAndLeavesOtherStateIntact() {
        val explicitNull = StateJson.parseAppState(stateJson("members", ""","members":null"""))
        assertNull(explicitNull.members)
        assertEquals("members", explicitNull.screen)
        assertEquals("ready", explicitNull.connection?.status)
        // Older state / fixture-shaped JSON has no members member at all.
        val absent = StateJson.parseAppState(stateJson("today", ""))
        assertNull(absent.members)
        assertEquals("today", absent.screen)
        assertNull(absent.page)
    }

    @Test
    fun emptyMembersParsesToNoRowsAndKeepsComplete() {
        val empty = StateJson.parseAppState(stateJson("members", ""","members":{"members":[],"complete":true}"""))
        val members = empty.members
        assertTrue(members != null)
        assertEquals(0, members!!.members.size)
        assertTrue(members.complete)
        // complete=false with no rows is still parsed truthfully.
        val partial = StateJson.parseAppState(stateJson("members", ""","members":{"members":[],"complete":false}""")).members
        assertTrue(partial != null)
        assertEquals(0, partial!!.members.size)
        assertFalse(partial.complete)
    }

    @Test
    fun openMembersEventSerialisesToTheExactContractJson() {
        val event = JSONObject(AppEvent.OpenMembers.toJson())
        assertEquals("openMembers", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("openMembers", AppEvent.OpenMembers.type)
        val parsed = JSONObject("""{"type":"openMembers"}""")
        assertEquals("openMembers", parsed.getString("type"))
        assertEquals(1, parsed.length())
    }

    @Test
    fun openMembersEventRoundTripsThroughTheParser() {
        assertEquals(AppEvent.OpenMembers, parseEvent("""{"type":"openMembers"}"""))
        assertEquals(AppEvent.OpenMembers, parseEvent(AppEvent.OpenMembers.toJson()))
        // Unknown / malformed members-ish events are ignored (null); extra members are tolerated.
        assertNull(parseEvent("""{"type":"member"}"""))
        assertNull(parseEvent("{\"type\":\"openMembers\""))
        assertEquals(AppEvent.OpenMembers, parseEvent("""{"type":"openMembers","members":[]}"""))
    }
}
