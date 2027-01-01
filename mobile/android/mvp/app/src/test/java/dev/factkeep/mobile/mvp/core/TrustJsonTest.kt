package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the round-11 live Trust contract (no server, no native library):
 * `trust` parsing on the shared AppState (approvers, policies with standsLabel/approvedBy/onlyFor/
 * when->whenLabel, waiting with sentence/newer/trashed, rules with about/aboutName/aboutSays/sentence,
 * more/complete, order, absent/null -> null, empty trust) and the exact JSON of the live-only
 * `openTrust` event.
 */
class TrustJsonTest {

    private fun stateJson(screen: String, trustField: String): String = """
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
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":0,"lastSync":"just now"}$trustField
        }
    """.trimIndent()

    private val trustReady = """,
      "trust":{"approvers":["Ana","Ben"],
        "policies":[
          {"key":"policies/tips","title":"Tips","stands":"now","standsLabel":"Holds now","approvedBy":"Ana","when":"3 min ago","onlyFor":[]},
          {"key":"policies/keys","title":"Keys","stands":"later","standsLabel":"Begins later","approvedBy":"","when":"","onlyFor":["Ana","Ben"]}
        ],
        "waiting":[
          {"key":"policies/tips","title":"Tips","sentence":"Ana suggests this policy","when":"2 min ago","newer":false,"trashed":false},
          {"key":"policies/keys","title":"Keys","sentence":"You suggest a newer version of this policy","when":"1 min ago","newer":true,"trashed":false},
          {"key":"policies/old","title":"Old","sentence":"Someone wants this policy in the trash","when":"","newer":false,"trashed":true}
        ],
        "rules":[
          {"about":"rules","aboutName":"The rules we work by","aboutSays":"The handbook, policies, playbooks and how we work","words":"moving something into or out of the handbook","needs":"a person who may approve","sentence":"Moving something into or out of the handbook needs a person who may approve."},
          {"about":"rules","aboutName":"The rules we work by","aboutSays":"The handbook, policies, playbooks and how we work","words":"moving a tip","needs":"a person who may approve","sentence":"Moving a tip needs a person who may approve."},
          {"about":"agents","aboutName":"What an agent is and may do","aboutSays":"Its handbook, skills, tools and places","words":"deciding who is in the team","needs":"a person who may approve","sentence":"Deciding who is in the team needs a person who may approve."},
          {"about":"rights","aboutName":"What gives rights","aboutSays":"Mandates, plugins and keys","words":"moving a plugin","needs":"a person who may approve","sentence":"Moving a plugin needs a person who may approve."},
          {"about":"decided","aboutName":"Approving, and moving what a person approved","aboutSays":"An agent can suggest a newer version. It counts only after a yes","words":"approving or refusing a version","needs":"a person who may approve","sentence":"Approving or refusing a version needs a person who may approve."},
          {"about":"waits","aboutName":"Work that waits for a person","aboutSays":"Answering it, skipping a step, or stopping a run","words":"stopping a run","needs":"a person who may write","sentence":"Stopping a run needs a person who may write."}
        ],
        "more":2,"complete":false}"""

    @Test
    fun parsesTrustOnTheSharedState() {
        val state = StateJson.parseAppState(stateJson("trust", trustReady))
        assertEquals("trust", state.screen)
        assertEquals("today", state.tab)
        val trust = state.trust
        assertTrue("trust object must be parsed", trust != null)
        trust!!
        // Approvers keep server order.
        assertEquals(listOf("Ana", "Ben"), trust.approvers)
        // Policies: every field, order kept, onlyFor as given.
        assertEquals(2, trust.policies.size)
        val tips = trust.policies[0]
        assertEquals("policies/tips", tips.key)
        assertEquals("Tips", tips.title)
        assertEquals("now", tips.stands)
        assertEquals("Holds now", tips.standsLabel)
        assertEquals("Ana", tips.approvedBy)
        assertEquals("3 min ago", tips.whenLabel)
        assertEquals(emptyList<String>(), tips.onlyFor)
        val keys = trust.policies[1]
        assertEquals("policies/keys", keys.key)
        assertEquals("Begins later", keys.standsLabel)
        assertEquals("", keys.approvedBy)
        assertEquals("", keys.whenLabel)
        assertEquals(listOf("Ana", "Ben"), keys.onlyFor)
        // Waiting: sentence/newer/trashed and order kept.
        assertEquals(3, trust.waiting.size)
        val first = trust.waiting[0]
        assertEquals("policies/tips", first.key)
        assertEquals("Tips", first.title)
        assertEquals("Ana suggests this policy", first.sentence)
        assertEquals("2 min ago", first.whenLabel)
        assertFalse(first.newer)
        assertFalse(first.trashed)
        val second = trust.waiting[1]
        assertEquals("You suggest a newer version of this policy", second.sentence)
        assertTrue(second.newer)
        assertFalse(second.trashed)
        val third = trust.waiting[2]
        assertEquals("Someone wants this policy in the trash", third.sentence)
        assertEquals("", third.whenLabel)
        assertFalse(third.newer)
        assertTrue(third.trashed)
        // Rules: all fields, order kept (rules, rules, agents, rights, decided, waits).
        assertEquals(6, trust.rules.size)
        val rule = trust.rules[0]
        assertEquals("rules", rule.about)
        assertEquals("The rules we work by", rule.aboutName)
        assertEquals("The handbook, policies, playbooks and how we work", rule.aboutSays)
        assertEquals("moving something into or out of the handbook", rule.words)
        assertEquals("a person who may approve", rule.needs)
        assertEquals("Moving something into or out of the handbook needs a person who may approve.", rule.sentence)
        assertEquals(listOf("rules", "rules", "agents", "rights", "decided", "waits"), trust.rules.map { it.about })
        assertEquals("Stopping a run needs a person who may write.", trust.rules[5].sentence)
        assertEquals(2L, trust.more)
        assertFalse(trust.complete)
        // The rest of the shared state is intact around it.
        assertNull(state.members)
        assertNull(state.graph)
        assertNull(state.journal)
        assertNull(state.search)
        assertNull(state.page)
        assertEquals("ready", state.connection?.status)
    }

    @Test
    fun nullOrAbsentTrustParsesToNullAndLeavesOtherStateIntact() {
        val explicitNull = StateJson.parseAppState(stateJson("trust", ""","trust":null"""))
        assertNull(explicitNull.trust)
        assertEquals("trust", explicitNull.screen)
        assertEquals("ready", explicitNull.connection?.status)
        // Older state / fixture-shaped JSON has no trust member at all.
        val absent = StateJson.parseAppState(stateJson("today", ""))
        assertNull(absent.trust)
        assertEquals("today", absent.screen)
        assertNull(absent.page)
    }

    @Test
    fun emptyTrustParsesToEmptyListsAndKeepsMoreAndComplete() {
        val empty = StateJson.parseAppState(stateJson("trust", ""","trust":{"approvers":[],"policies":[],"waiting":[],"rules":[],"more":0,"complete":true}"""))
        val trust = empty.trust
        assertTrue(trust != null)
        assertEquals(0, trust!!.approvers.size)
        assertEquals(0, trust.policies.size)
        assertEquals(0, trust.waiting.size)
        assertEquals(0, trust.rules.size)
        assertEquals(0L, trust.more)
        assertTrue(trust.complete)
        val partial = StateJson.parseAppState(stateJson("trust", ""","trust":{"approvers":[],"policies":[],"waiting":[],"rules":[],"more":7,"complete":false}""")).trust
        assertTrue(partial != null)
        assertEquals(7L, partial!!.more)
        assertFalse(partial.complete)
    }

    @Test
    fun openTrustEventSerialisesToTheExactContractJson() {
        val event = JSONObject(AppEvent.OpenTrust.toJson())
        assertEquals("openTrust", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("openTrust", AppEvent.OpenTrust.type)
        val parsed = JSONObject("""{"type":"openTrust"}""")
        assertEquals("openTrust", parsed.getString("type"))
        assertEquals(1, parsed.length())
    }

    @Test
    fun openTrustEventRoundTripsThroughTheParser() {
        assertEquals(AppEvent.OpenTrust, parseEvent("""{"type":"openTrust"}"""))
        assertEquals(AppEvent.OpenTrust, parseEvent(AppEvent.OpenTrust.toJson()))
        // Unknown / malformed trust-ish events are ignored (null); extra members are tolerated.
        assertNull(parseEvent("""{"type":"trust"}"""))
        assertNull(parseEvent("{\"type\":\"openTrust\""))
        assertEquals(AppEvent.OpenTrust, parseEvent("""{"type":"openTrust","rules":[]}"""))
    }
}
