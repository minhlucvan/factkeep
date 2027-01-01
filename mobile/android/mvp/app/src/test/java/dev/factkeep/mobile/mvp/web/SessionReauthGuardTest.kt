package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Round 22 session-expiry guard: at most one automatic re-sign-in per navigation/epoch, only with
 * a stored Keystore key, no loop after a successful re-auth when the sign-in page is shown again,
 * and no auto-retry after a failed attempt (the server sign-in page stays for the user).
 */
class SessionReauthGuardTest {

    @Test
    fun withoutAStoredKeyTheServerSignInPageIsLeftAlone() {
        val guard = SessionReauthGuard()
        assertFalse(guard.onSignInPage("/today", hasSavedKey = false))
        assertFalse(guard.onSignInPage("/", hasSavedKey = false))
        assertFalse(guard.onSignInPage(null, hasSavedKey = true))
    }

    @Test
    fun oneAttemptPerSignInPageAndNeverWhileInFlight() {
        val guard = SessionReauthGuard()
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
        guard.started()
        assertFalse("in flight", guard.onSignInPage("/today", hasSavedKey = true))
        guard.finished(succeeded = false, path = "/today")
        // a later navigation/reload may try again (failed attempts do not loop on their own)
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
    }

    @Test
    fun aSuccessfulReauthExpectsOneReloadAndSkipsItsSignInPage() {
        val guard = SessionReauthGuard()
        assertTrue(guard.onSignInPage("/pages/notes/chioggia", hasSavedKey = true))
        guard.started()
        guard.finished(succeeded = true, path = "/pages/notes/chioggia")
        // the reload of the intended path still shows the sign-in page -> skipped, no loop
        assertFalse(guard.onSignInPage("/pages/notes/chioggia", hasSavedKey = true))
        // a later user reload is allowed to try once again
        assertTrue(guard.onSignInPage("/pages/notes/chioggia", hasSavedKey = true))
    }

    @Test
    fun theIntendedPathIsKeptPerPath() {
        val guard = SessionReauthGuard()
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
        guard.started()
        guard.finished(succeeded = true, path = "/today")
        // a sign-in page for another path is not the expected reload: it may be attempted once
        assertTrue(guard.onSignInPage("/pages/notes/chioggia", hasSavedKey = true))
    }

    @Test
    fun anAppPageClearsTheReloadExpectation() {
        val guard = SessionReauthGuard()
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
        guard.started()
        guard.finished(succeeded = true, path = "/today")
        guard.onAppPage()
        // a later session expiry on a new navigation re-auths once again
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
    }

    @Test
    fun aDeliberatelyShownSignInPageIsSuppressedOnce() {
        val guard = SessionReauthGuard()
        guard.suppressOnce("/")
        assertFalse(guard.onSignInPage("/", hasSavedKey = true))
        // after that, a user reload of the sign-in page may attempt a re-auth
        assertTrue(guard.onSignInPage("/", hasSavedKey = true))
    }

    @Test
    fun resetClearsBothTheFlightAndTheExpectation() {
        val guard = SessionReauthGuard()
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
        guard.started()
        guard.finished(succeeded = true, path = "/today")
        guard.reset()
        assertFalse(guard.inFlight)
        assertTrue(guard.onSignInPage("/today", hasSavedKey = true))
    }
}
