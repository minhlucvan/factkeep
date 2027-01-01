package dev.factkeep.mobile.mvp.state

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Cheap JVM tests for the live in-flight guard used by AppViewModel (no Android, no native library):
 * one live call at a time (no double-send), and stale results are rejected after a disconnect.
 */
class LiveCallGateTest {

    @Test
    fun onlyOneLiveCallCanBeInFlight() {
        val gate = LiveCallGate()
        val first = gate.begin()
        assertNotNull("first call gets a token", first)
        assertTrue(gate.isInFlight)
        assertNull("a second live call must be refused while the first is in flight", gate.begin())
        assertTrue("finishing the in-flight call succeeds", gate.finish(first!!))
        assertFalse(gate.isInFlight)
    }

    @Test
    fun finishCurrentTokenAllowsTheNextCall() {
        val gate = LiveCallGate()
        val first = gate.begin()!!
        assertTrue(gate.finish(first))
        assertFalse(gate.isInFlight)
        val second = gate.begin()
        assertNotNull("a new call is allowed after the first finished", second)
        assertEquals("the epoch is unchanged by a normal finish", first, second)
    }

    @Test
    fun disconnectInvalidatesALateResultAndLetsTheNextSessionStart() {
        val gate = LiveCallGate()
        val inFlight = gate.begin()!!
        gate.invalidate() // Disconnect while the call is still on Dispatchers.IO
        assertFalse("the old token is no longer current", gate.isCurrent(inFlight))
        assertFalse("a late result must be dropped, not applied", gate.finish(inFlight))
        assertFalse(gate.isInFlight)
        val next = gate.begin()
        assertNotNull("a new connection can start after Disconnect", next)
        assertTrue("the new token is current and advanced past the stale one", next!! > inFlight && gate.isCurrent(next))
        assertTrue(gate.finish(next))
    }

    @Test
    fun staleTokenNeverClearsANewerInFlightCall() {
        val gate = LiveCallGate()
        val old = gate.begin()!!
        gate.invalidate()
        val fresh = gate.begin()!!
        assertFalse("the old call's completion cannot finish the new call", gate.finish(old))
        assertTrue("the newer call is still in flight", gate.isInFlight)
        assertNull("and still blocks a third call", gate.begin())
        assertTrue(gate.finish(fresh))
    }
}
