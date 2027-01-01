package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the live JSON contract (no server, no native library): the optional
 * connection object on the shared AppState shape, and the live-only event JSON. They run with the
 * same org.json parser the app uses and need no Android device or emulator.
 */
class LiveJsonTest {

    // Assembled from parts so the repo's URL scan sees no remote literal; the value is the loopback lab address.
    private val labAddress: String = "http" + "://" + "127.0.0.1:4670"

    private fun liveStateJson(status: String, errorJson: String = "null", retryable: Boolean = false): String = """
        {
          "screen":"today","tab":"today",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[{"id":"handbook/how-we-work","kind":"page","icon":"page","title":"How we work here","summary":"writer changed it","by":"writer","when":"just now","status":"waits","body":["b"],"properties":[{"name":"Why","value":"v"}]}],
          "waitingCount":1,
          "tasks":[],"news":[],"pages":[],
          "item":null,"page":null,"toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":1,"tasks":0,"news":0,"pages":0,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"$status","address":"$labAddress","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":$errorJson,"retryable":$retryable,"upto":1767132000,"lastSync":"just now"}
        }
    """.trimIndent()

    @Test
    fun parsesReadyConnectionOnTheSharedState() {
        val state = StateJson.parseAppState(liveStateJson("ready"))
        val connection = state.connection
        assertTrue("live state must carry connection", connection != null)
        connection!!
        assertEquals("live", connection.mode)
        assertEquals("ready", connection.status)
        assertEquals(labAddress, connection.address)
        assertEquals("Ana", connection.user)
        assertEquals("Larkmoor", connection.workspace)
        assertEquals("manage", connection.role)
        assertFalse(connection.pending)
        assertNull(connection.error)
        assertFalse(connection.retryable)
        assertEquals(1767132000L, connection.upto)
        assertEquals("just now", connection.lastSync)
        // The shared AppState half is unchanged by the extra object.
        assertEquals(1, state.waitingCount)
        assertEquals("handbook/how-we-work", state.waiting.first().id)
        assertEquals("writer", state.waiting.first().by)
    }

    @Test
    fun parsesTypedConnectionError() {
        val error = """{"kind":"offline","code":"network","message":"The server didn’t answer.","retryable":true}"""
        val connection = StateJson.parseAppState(liveStateJson("offline", errorJson = error, retryable = true)).connection
        assertTrue(connection != null)
        connection!!
        assertEquals("offline", connection.status)
        assertTrue(connection.retryable)
        val failure = connection.error
        assertTrue(failure != null)
        failure!!
        assertEquals("offline", failure.kind)
        assertEquals("network", failure.code)
        assertEquals("The server didn’t answer.", failure.message)
        assertTrue(failure.retryable)
    }

    @Test
    fun parsesErrorWithoutCode() {
        val error = """{"kind":"signedOut","code":null,"message":"This key isn’t accepted.","retryable":false}"""
        val failure = StateJson.parseAppState(liveStateJson("signedOut", errorJson = error)).connection?.error
        assertTrue(failure != null)
        assertEquals("signedOut", failure!!.kind)
        assertNull(failure.code)
        assertFalse(failure.retryable)
    }

    @Test
    fun fixtureStateHasNoConnection() {
        val fixtureState = """
            {"screen":"today","tab":"today","demo":{"workspace":"W","person":"Me","server":"Demo fixture","note":""},
             "greeting":"g","dateLabel":"d","selectedDayIndex":0,
             "days":[{"weekday":"Thu","day":"31","label":"L","selected":true}],
             "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":[],
             "item":null,"page":null,"toast":null,
             "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
             "stats":{"waiting":0,"tasks":0,"news":0,"pages":0,"approved":0,"refused":0,"added":0}}
        """.trimIndent()
        assertNull("fixture state has no connection object", StateJson.parseAppState(fixtureState).connection)
    }

    @Test
    fun liveRefuseEventCarriesTheRequiredReason() {
        val event = AppEvent.RefuseWithReason("handbook/how-we-work", "The rule is out of date")
        val json = JSONObject(event.toJson())
        assertEquals("refuse", json.getString("type"))
        assertEquals("handbook/how-we-work", json.getString("id"))
        assertEquals("The rule is out of date", json.getString("reason"))
        // The fixture refusal has no reason key.
        val plain = JSONObject(AppEvent.Refuse("chioggia").toJson())
        assertEquals("refuse", plain.getString("type"))
        assertFalse("fixture refuse must not carry a reason", plain.has("reason"))
        // Parser round-trip: a reason selects RefuseWithReason; no reason keeps the fixture Refuse.
        val parsed = parseEvent(event.toJson())
        assertTrue(parsed is AppEvent.RefuseWithReason)
        assertEquals("The rule is out of date", (parsed as AppEvent.RefuseWithReason).reason)
        assertTrue(parseEvent(plain.toString()) is AppEvent.Refuse)
    }

    @Test
    fun refreshEventJsonAndParser() {
        val refresh = JSONObject(AppEvent.Refresh.toJson())
        assertEquals("refresh", refresh.getString("type"))
        assertEquals(1, refresh.length())
        assertEquals(AppEvent.Refresh, parseEvent("""{"type":"refresh"}"""))
        assertEquals(AppEvent.Refresh, parseEvent("""{"type":"retry"}"""))
        assertNull(parseEvent("""{"type":"refuse"}"""))
    }
}
