package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * Cheap JVM tests for the round-17 Devices contract (no server, no native library): the devices
 * object on the shared AppState (keys/yours/complete, every DeviceKeyItem field, screen devices,
 * absent/null -> null, tolerant missing fields, ended/inactive keys, empty list) and the bundled
 * fixture carrying no devices key.
 */
class DevicesJsonTest {

    private fun stateJson(screen: String, extra: String): String = """
        {
          "screen":"$screen","tab":"settings",
          "demo":{"workspace":"Larkmoor Seeds","person":"Ana","server":"Demo fixture","note":"n"},
          "greeting":"Good morning, Ana","dateLabel":"Thursday 31 December",
          "selectedDayIndex":0,
          "days":[{"weekday":"Thu","day":"31","label":"Thursday 31 December","selected":true}],
          "waiting":[],"waitingCount":0,"tasks":[],"news":[],"pages":[],"item":null,"page":null,
          "toast":null,
          "savedStory":{"approved":0,"refused":0,"added":0,"note":""},
          "stats":{"waiting":0,"tasks":0,"news":0,"pages":0,"approved":0,"refused":0,"added":0},
          "connection":{"mode":"live","status":"ready","address":"loopback-lab","user":"Ana","workspace":"Larkmoor","role":"manage","pending":false,"error":null,"retryable":false,"upto":3,"lastSync":"just now"}$extra
        }
    """.trimIndent()

    private val devicesJson = """
        ,
        "devices":{
          "keys":[
            {"id":"c484cccd","name":"Ana","role":"manage","kind":"hand","made":"5 min ago","ends":"","ended":"","you":true,"active":true},
            {"id":"18a47f47","name":"writer","role":"work","kind":"hand","made":"5 min ago","ends":"in 30 days","ended":"","you":false,"active":true}
          ],
          "yours":"c484cccd","complete":true
        }
    """.trimIndent()

    @Test
    fun parsesDevicesOnTheSharedStateAndKeepsEveryField() {
        val state = StateJson.parseAppState(stateJson("devices", devicesJson))
        assertEquals("devices", state.screen)
        val devices = state.devices
        assertTrue("devices must be parsed", devices != null)
        devices!!
        assertEquals("c484cccd", devices.yours)
        assertTrue(devices.complete)
        assertEquals(2, devices.keys.size)
        val you = devices.keys[0]
        assertEquals("c484cccd", you.id)
        assertEquals("Ana", you.name)
        assertEquals("manage", you.role)
        assertEquals("hand", you.kind)
        assertEquals("5 min ago", you.made)
        assertEquals("", you.ends)
        assertEquals("", you.ended)
        assertTrue(you.you)
        assertTrue(you.active)
        val other = devices.keys[1]
        assertEquals("18a47f47", other.id)
        assertEquals("writer", other.name)
        assertEquals("work", other.role)
        assertEquals("in 30 days", other.ends)
        assertFalse(other.you)
        // The rest of the shared state parses alongside it; no other live route is set.
        assertNull(state.edit)
        assertNull(state.task)
        assertNull(state.page)
    }

    @Test
    fun toleratesMissingDeviceFieldsAndDefaults() {
        val extra = """
            ,
            "devices":{"keys":[{"id":"12345678"}],"yours":"12345678"}
        """.trimIndent()
        val devices = StateJson.parseAppState(stateJson("devices", extra)).devices
        assertTrue(devices != null)
        devices!!
        assertEquals("12345678", devices.yours)
        assertTrue("complete defaults to true when absent", devices.complete)
        val key = devices.keys.single()
        assertEquals("12345678", key.id)
        assertEquals("", key.name)
        assertEquals("", key.role)
        assertEquals("", key.kind)
        assertEquals("", key.made)
        assertEquals("", key.ends)
        assertEquals("", key.ended)
        assertFalse("you defaults to false", key.you)
        assertFalse("active defaults to false", key.active)
    }

    @Test
    fun absentOrNullDevicesParsesToNull() {
        assertNull("absent devices -> null", StateJson.parseAppState(stateJson("settings", "")).devices)
        val extra = ""","devices":null""".trimIndent()
        assertNull("null devices -> null", StateJson.parseAppState(stateJson("settings", extra)).devices)
    }

    @Test
    fun endedKeyAndEmptyListParseAsGiven() {
        val extra = """
            ,
            "devices":{
              "keys":[
                {"id":"aaaaaaaa","name":"writer","role":"work","kind":"hand","made":"1 h ago","ends":"","ended":"2 min ago","you":false,"active":false}
              ],
              "yours":"bbbbbbbb","complete":false
            }
        """.trimIndent()
        val devices = StateJson.parseAppState(stateJson("devices", extra)).devices
        assertTrue(devices != null)
        devices!!
        assertFalse(devices.complete)
        assertEquals("bbbbbbbb", devices.yours)
        val ended = devices.keys.single()
        assertEquals("2 min ago", ended.ended)
        assertFalse(ended.active)
        assertFalse(ended.you)
        val empty = """
            ,
            "devices":{"keys":[],"yours":"","complete":true}
        """.trimIndent()
        val none = StateJson.parseAppState(stateJson("devices", empty)).devices
        assertTrue(none != null && none.keys.isEmpty())
    }

    @Test
    fun fixtureJsonHasNoDevicesAndTheFixtureShapesParseToNull() {
        val file = listOf(
            File("src/main/assets/fixture.json"),
            File("app/src/main/assets/fixture.json"),
            File("mobile/android/mvp/app/src/main/assets/fixture.json"),
        ).firstOrNull { it.isFile }
        requireNotNull(file) { "fixture.json not found from " + File(".").absolutePath }
        val raw = file.readText()
        assertFalse("the bundled fixture must not carry a devices key", JSONObject(raw).has("devices"))
        val fixture = StateJson.parseFixture(raw)
        assertTrue("the fixture still parses", fixture.days.isNotEmpty())
        // A fixture-shaped AppState (no devices key at all) parses with devices == null.
        assertNull(StateJson.parseAppState(stateJson("today", "")).devices)
    }
}
