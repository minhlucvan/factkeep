package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Round 27 (M-02): notices shown on the native Connect form when the shell refuses in-page key entry. */
class SignInFallbackTest {
    @Test
    fun eachReasonHasItsOwnClearNotice() {
        assertEquals("Sign in with your key to open the web app.", SignInFallback.notice(SignInFallback.Why.NO_KEY))
        assertEquals("The server didn't accept the stored key. Enter it again.", SignInFallback.notice(SignInFallback.Why.STORED_KEY_REFUSED))
        assertEquals("The server didn't accept that key. Check it and try again.", SignInFallback.notice(SignInFallback.Why.MANUAL_KEY_REFUSED))
        assertEquals(
            "The server didn't answer. Check the address and whether the server runs, then try again.",
            SignInFallback.notice(SignInFallback.Why.UNREACHABLE),
        )
        val all = SignInFallback.Why.entries.map { SignInFallback.notice(it) }
        assertEquals(4, all.toSet().size)
        all.forEach { assertTrue(it.isNotBlank()) }
    }

    @Test
    fun whyForSignInPageDistinguishesNoKeyFromAStoredKey() {
        assertEquals(SignInFallback.Why.NO_KEY, SignInFallback.whyForSignInPage(hasSavedKey = false))
        assertEquals(SignInFallback.Why.STORED_KEY_REFUSED, SignInFallback.whyForSignInPage(hasSavedKey = true))
        assertNotEquals(SignInFallback.whyForSignInPage(false), SignInFallback.whyForSignInPage(true))
    }

    @Test
    fun whyForAuthFailureDistinguishesStoredFromTypedKeys() {
        assertEquals(SignInFallback.Why.STORED_KEY_REFUSED, SignInFallback.whyForAuthFailure(clearSavedOnAuthFailure = true))
        assertEquals(SignInFallback.Why.MANUAL_KEY_REFUSED, SignInFallback.whyForAuthFailure(clearSavedOnAuthFailure = false))
    }
}
