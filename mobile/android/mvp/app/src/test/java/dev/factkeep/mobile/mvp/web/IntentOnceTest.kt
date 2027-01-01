package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Round 25: intent signatures + handled-intent fingerprints used to handle a launch intent once
 * instead of on every Activity recreation. Pure JVM tests; no Android classes.
 */
class IntentOnceTest {

    private val send = IntentOnce.ACTION_SEND
    private val view = IntentOnce.ACTION_VIEW

    @Test
    fun sameIntentGivesTheSameSignature() {
        val a = IntentOnce.signature(send, null, "text/plain", "Shared from Android: follow up")
        val b = IntentOnce.signature(send, null, "text/plain", "Shared from Android: follow up")
        assertEquals(a, b)
        val c = IntentOnce.signature(view, "factkeep://pages/notes/chioggia", null, null)
        val d = IntentOnce.signature(view, "factkeep://pages/notes/chioggia", null, null)
        assertEquals(c, d)
    }

    @Test
    fun differentTextDataOrActionGiveDifferentSignatures() {
        val one = IntentOnce.signature(send, null, "text/plain", "first note")
        val two = IntentOnce.signature(send, null, "text/plain", "second note")
        val type = IntentOnce.signature(send, null, "text/html", "first note")
        assertNotEquals(one, two)
        assertNotEquals(one, type)
        val pageA = IntentOnce.signature(view, "factkeep://pages/notes/chioggia", null, null)
        val pageB = IntentOnce.signature(view, "factkeep://today", null, null)
        assertNotEquals(pageA, pageB)
        assertNotEquals(
            IntentOnce.signature(send, "factkeep://today", "text/plain", "x"),
            IntentOnce.signature(view, "factkeep://today", null, null),
        )
    }

    @Test
    fun newlinesAndUnicodeAreKeptWhole() {
        val text = "line one\nline two\ncaf\u00e9 \u2013 \u65e5\u672c \ud83d\ude00"
        val sig = IntentOnce.signature(send, null, "text/plain", text)
        assertTrue(sig.startsWith("send|text/plain|line one\nline two\n"))
        assertTrue(sig.endsWith("\ud83d\ude00"))
    }

    @Test
    fun nullAndAbsentPartsAreEmpty() {
        assertEquals("", IntentOnce.signature(null, null, null, null))
        assertEquals("", IntentOnce.signature("android.intent.action.MAIN", null, null, null))
        assertEquals("", IntentOnce.signature(null, "factkeep://today", null, null))
        assertEquals("send||", IntentOnce.signature(send, null, null, null))
        assertEquals("view|", IntentOnce.signature(view, null, null, null))
        assertEquals("view|factkeep://today", IntentOnce.signature(view, "factkeep://today", null, null))
    }

    @Test
    fun fingerprintsAreBoundedStableAndDistinct() {
        val a = IntentOnce.signature(send, null, "text/plain", "one")
        val b = IntentOnce.signature(send, null, "text/plain", "two")
        val fa = IntentOnce.fingerprint(a)
        assertEquals(64, fa.length)
        assertEquals(fa, IntentOnce.fingerprint(a))
        assertNotEquals(fa, IntentOnce.fingerprint(b))
        assertTrue(fa.all { it in "0123456789abcdef" })
        assertEquals("", IntentOnce.fingerprint(""))
        // a 20,000-char share still yields a fixed 64-char fingerprint (saved state stays small)
        assertEquals(64, IntentOnce.fingerprint("send|text/plain|" + "x".repeat(20000)).length)
    }

    @Test
    fun shouldHandleOnCreateOnlyForAnIntentNotYetHandled() {
        val share = IntentOnce.fingerprint(IntentOnce.signature(send, null, "text/plain", "hello"))
        val viewToday = IntentOnce.fingerprint(IntentOnce.signature(view, "factkeep://today", null, null))
        // first start (no saved list): handle a real intent, never an empty one
        assertTrue(IntentOnce.shouldHandleOnCreate(null, share))
        assertTrue(IntentOnce.shouldHandleOnCreate(null, viewToday))
        assertFalse(IntentOnce.shouldHandleOnCreate(null, ""))
        // rotation / recreation: the retained intent is already in the handled list -> skip (R24 bug)
        assertFalse(IntentOnce.shouldHandleOnCreate(listOf(share), share))
        assertFalse(IntentOnce.shouldHandleOnCreate(listOf(viewToday, share), share))
        // launcher / gallery / ui_tree only: nothing to replay
        assertFalse(IntentOnce.shouldHandleOnCreate(emptyList(), ""))
        assertFalse(IntentOnce.shouldHandleOnCreate(listOf(share), ""))
        // state restored + a NEW intent (e.g. a new share after process death) -> handle
        assertTrue(IntentOnce.shouldHandleOnCreate(listOf(share), viewToday))
        assertTrue(IntentOnce.shouldHandleOnCreate(listOf(viewToday, share), IntentOnce.fingerprint(IntentOnce.signature(send, null, "text/plain", "new"))))
        // the task's BASE intent (handled long ago, still in the list) after process death -> skip,
        // even when other intents were handled since (R25 extra finding)
        assertFalse(IntentOnce.shouldHandleOnCreate(listOf(share, viewToday), share))
    }

    @Test
    fun rememberAddsOnceAndKeepsTheMostRecentBoundedList() {
        val list = mutableListOf<String>()
        IntentOnce.remember(list, "a")
        IntentOnce.remember(list, "b")
        IntentOnce.remember(list, "a")
        IntentOnce.remember(list, "")
        assertEquals(listOf("a", "b"), list)
        for (i in 0 until IntentOnce.REMEMBER + 5) IntentOnce.remember(list, "f" + i)
        assertEquals(IntentOnce.REMEMBER, list.size)
        assertEquals("f5", list.first())
        assertEquals("f" + (IntentOnce.REMEMBER + 4), list.last())
    }
}
