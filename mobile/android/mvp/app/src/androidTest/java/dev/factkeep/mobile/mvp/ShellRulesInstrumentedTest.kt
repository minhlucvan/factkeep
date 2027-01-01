package dev.factkeep.mobile.mvp

import androidx.test.ext.junit.runners.AndroidJUnit4
import dev.factkeep.mobile.mvp.web.SignInFallback
import dev.factkeep.mobile.mvp.web.WebShare
import dev.factkeep.mobile.mvp.web.WebSignIn
import dev.factkeep.mobile.mvp.web.WebTextZoom
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Round 28 (L-08): on-device assertions for the pure web-shell security rules that the R25 review
 * said only had JVM coverage. Plain JUnit4, no Compose rule, no server and no WebView: they run on
 * the Android runtime inside the debug test APK via :app:connectedDebugAndroidTest.
 *
 * Sign-out cache/history clearing is a WebView platform call (clearCache/clearHistory/clearFormData).
 * It stays a manual measurement (R26) rather than a test-only WebView assertion with no server.
 */
@RunWith(AndroidJUnit4::class)
class ShellRulesInstrumentedTest {
    private val origin = "https://127.0.0.1:4950"

    @Test
    fun externalAbsoluteLocationIsRejectedAndFallsBackToToday() {
        // R26 L-05: another origin (host, port or scheme) must never load inside the shell.
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "https://evil.example/today"))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "https://127.0.0.1:4951/today"))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "http://127.0.0.1:4950/today"))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "https://127.0.0.1.evil.example/today"))
    }

    @Test
    fun sameOriginAbsoluteLocationIsAccepted() {
        assertEquals(origin + "/pages/notes/chioggia", WebSignIn.resolveLocation(origin, origin + "/pages/notes/chioggia"))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, origin + "/today"))
        assertEquals(origin + "/", WebSignIn.resolveLocation(origin, origin + "/"))
    }

    @Test
    fun relativeLocationIsResolvedAgainstTheOrigin() {
        assertEquals(origin + "/pages/x", WebSignIn.resolveLocation(origin, "/pages/x"))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, null))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, ""))
    }

    @Test
    fun pickSetCookiePrefersHostHttpsCookieThenPortCookie() {
        val host = "__Host-factkeep=abc123; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=604800"
        assertEquals(host, WebSignIn.pickSetCookie(listOf("theme=dark; Path=/", host, "factkeep-4950=old; Path=/")))
        val port = "factkeep-4950=abc123; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800"
        assertEquals(port, WebSignIn.pickSetCookie(listOf("theme=dark; Path=/", port)))
        assertEquals("theme=dark; Path=/", WebSignIn.pickSetCookie(listOf("theme=dark; Path=/")))
        assertNull(WebSignIn.pickSetCookie(emptyList()))
    }

    @Test
    fun sharePathUsesTheFragmentNeverTheQuery() {
        val path = WebShare.pathFor("R28 shared note")
        assertTrue(path!!.startsWith("/new#text="))
        assertFalse(path.contains("?text="))
        assertFalse(path.contains("?"))
        assertTrue(WebShare.isCapturePath(path))
        assertTrue(WebShare.isCapturePath("/new?text=old"))
        assertNull(WebShare.pathFor("   "))
    }

    @Test
    fun redactHidesSharedAndCaptureText() {
        assertEquals("/new#text=…", WebShare.redact("/new#text=private%20words"))
        assertEquals("/new#text=…", WebShare.redact("/new?text=private%20words"))
        assertFalse(WebShare.redact("/new#text=private%20words").contains("private"))
        assertFalse(WebShare.redact("https://127.0.0.1:4950/new#text=private%20words").contains("private"))
        assertEquals("/pages/notes/chioggia", WebShare.redact("/pages/notes/chioggia"))
    }

    @Test
    fun aRefusedStoredKeyNoticeIsShownOnTheNativeConnectForm() {
        assertEquals(
            "The server didn't accept the stored key. Enter it again.",
            SignInFallback.notice(SignInFallback.Why.STORED_KEY_REFUSED),
        )
        assertEquals(SignInFallback.Why.STORED_KEY_REFUSED, SignInFallback.whyForSignInPage(hasSavedKey = true))
        assertEquals(SignInFallback.Why.NO_KEY, SignInFallback.whyForSignInPage(hasSavedKey = false))
        assertTrue(SignInFallback.Why.entries.all { SignInFallback.notice(it).isNotBlank() })
    }

    @Test
    fun webTextZoomFollowsTheSystemFontScale() {
        assertEquals(200, WebTextZoom.zoomFor(2.0f))
        assertEquals(100, WebTextZoom.zoomFor(1.0f))
        assertEquals(100, WebTextZoom.zoomFor(Float.NaN))
    }
}
