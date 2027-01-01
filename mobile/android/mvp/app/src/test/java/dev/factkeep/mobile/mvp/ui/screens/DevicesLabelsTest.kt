package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.core.parseEvent
import dev.factkeep.mobile.mvp.model.DeviceKeyItem
import dev.factkeep.mobile.mvp.model.DevicesState
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM tests for the round-17 Devices screen copy and pure helpers: count text, other-keys heading,
 * device meta/row label, this-device vs other-keys split, the sign-out/end-key confirm copy and the
 * exact openDevices / endKey event JSON with parser round-trips.
 */
class DevicesLabelsTest {

    private fun key(
        id: String,
        name: String,
        role: String,
        you: Boolean = false,
        active: Boolean = true,
        made: String = "5 min ago",
        ends: String = "",
        ended: String = "",
    ) = DeviceKeyItem(id = id, name = name, role = role, kind = "hand", made = made, ends = ends, ended = ended, you = you, active = active)

    private val ana = key("c484cccd", "Ana", "manage", you = true)
    private val writer = key("18a47f47", "writer", "work")

    @Test
    fun countTextAndOtherKeysHeading() {
        assertEquals("No keys", devicesCountText(0))
        assertEquals("1 key", devicesCountText(1))
        assertEquals("2 keys", devicesCountText(2))
        assertEquals("Other keys (0)", otherKeysHeading(0))
        assertEquals("Other keys (1)", otherKeysHeading(1))
        assertEquals("Other keys (3)", otherKeysHeading(3))
    }

    @Test
    fun deviceMetaJoinsMadeEndsAndEnded() {
        assertEquals("made 5 min ago", deviceMeta(writer))
        assertEquals("made 5 min ago · ends in 30 days", deviceMeta(key("a", "writer", "work", ends = "in 30 days")))
        assertEquals("made 5 min ago · ended 2 min ago", deviceMeta(key("a", "writer", "work", active = false, ended = "2 min ago")))
        assertEquals("", deviceMeta(key("a", "", "", made = "")))
    }

    @Test
    fun rowLabelForThisDeviceAndOtherKeys() {
        // This device: name, role, This device, Key id, made (ends/ended when present).
        assertEquals("Ana. manage. This device. Key c484cccd. made 5 min ago.", deviceRowLabel(ana))
        assertEquals("writer. work. made 5 min ago.", deviceRowLabel(writer))
        // An ended other key carries its ended label; the Ended chip is drawn separately.
        val ended = key("a", "writer", "work", active = false, ended = "2 min ago")
        assertEquals("writer. work. made 5 min ago · ended 2 min ago.", deviceRowLabel(ended))
        // Tolerant empty key still has a label.
        assertEquals("Key.", deviceRowLabel(key("", "", "", made = "")))
    }

    @Test
    fun youKeyAndOtherKeysSplit() {
        val devices = DevicesState(keys = listOf(ana, writer, key("b", "writer", "work", active = false, ended = "1 min ago")), yours = "c484cccd", complete = true)
        assertEquals(ana, youDeviceKey(devices))
        val others = otherDeviceKeys(devices)
        assertEquals(2, others.size)
        assertTrue(others.none { it.you })
        assertEquals(listOf("18a47f47", "b"), others.map { it.id })
        // Fallback to the yours id when no row is flagged you, and the yours id is never in Others.
        val noFlag = DevicesState(keys = listOf(key("c484cccd", "Ana", "manage", you = false), writer), yours = "c484cccd", complete = true)
        assertEquals("c484cccd", youDeviceKey(noFlag)?.id)
        assertEquals(listOf("18a47f47"), otherDeviceKeys(noFlag).map { it.id })
        assertNull(youDeviceKey(DevicesState(keys = listOf(writer), yours = "c484cccd", complete = true)))
    }

    @Test
    fun confirmCopyAndNotes() {
        assertEquals(
            "Signing out forgets this key on this device. The server does not end the key you are signed in with — end it from another key that may manage.",
            DEVICE_YOURS_NOTE,
        )
        assertEquals("No other keys.", OTHER_KEYS_EMPTY)
        assertEquals("This device", THIS_DEVICE_CHIP)
        assertEquals("Ended", ENDED_CHIP)
        assertEquals("Sign out on this device", SIGN_OUT_DEVICE_BUTTON)
        assertEquals("Sign out on this device?", SIGN_OUT_DEVICE_TITLE)
        assertEquals("This device forgets its key and returns to the demo. The key stays valid on the server.", SIGN_OUT_DEVICE_BODY)
        assertEquals("Sign out", SIGN_OUT_DEVICE_CONFIRM)
        // End confirm: End "name"'s key? / That key will stop working. [End key] [Cancel]
        assertEquals("End “writer”'s key?", endKeyConfirmTitle("writer"))
        assertEquals("That key will stop working.", END_KEY_BODY)
        assertEquals("End key", END_KEY_CONFIRM)
        assertEquals("No devices here.", DEVICES_EMPTY_TITLE)
        assertEquals("Go back to Settings and choose Devices & keys.", DEVICES_EMPTY_BODY)
    }

    @Test
    fun openDevicesAndEndKeyEventsSerialiseAndRoundTrip() {
        assertEquals("""{"type":"openDevices"}""", AppEvent.OpenDevices.toJson())
        assertEquals(AppEvent.OpenDevices, parseEvent("""{"type":"openDevices"}"""))
        // Extra members are tolerated on openDevices.
        assertEquals(AppEvent.OpenDevices, parseEvent("""{"type":"openDevices","extra":true}"""))

        val sent = AppEvent.EndKey("18a47f47").toJson()
        val obj = JSONObject(sent)
        assertEquals("endKey", obj.getString("type"))
        assertEquals("18a47f47", obj.getString("id"))
        assertEquals(AppEvent.EndKey("18a47f47"), parseEvent(sent))
        // A full id with the workspace prefix round-trips too.
        val fullId = "wrk/2026-12-31/abcdef"
        assertEquals(AppEvent.EndKey(fullId), parseEvent(AppEvent.EndKey(fullId).toJson()))

        assertNull("endKey without an id is ignored", parseEvent("""{"type":"endKey"}"""))
        assertNull("an unknown type is ignored", parseEvent("""{"type":"devices"}"""))
        assertNull("malformed JSON is ignored", parseEvent("not json"))
    }
}
