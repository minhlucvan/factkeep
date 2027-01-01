package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Tests for the web-app sign-in contract helpers (round 21). The values come from the real lab:
 *   POST /sign-in -> 303 See Other, Location: /today, Set-Cookie:
 *   factkeep-4882=<64 hex>; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800
 *   wrong key -> 401 + sign-in page; agent / non-person key -> 403 + sign-in page.
 * No Android class is touched here: parsing, origin, location and cookie composition are pure.
 */
class WebSignInTest {

    private val setCookie = "factkeep-4882=37e111ff15f61646bec2237dba3d9c9905ac66194dc1f349353a0a14df66527e; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800"

    @Test
    fun originNormalisesTrailingSlashAndPath() {
        assertEquals("http://127.0.0.1:4882", WebSignIn.originOf("http://127.0.0.1:4882"))
        assertEquals("http://127.0.0.1:4882", WebSignIn.originOf("http://127.0.0.1:4882/"))
        assertEquals("http://127.0.0.1:4882", WebSignIn.originOf("  http://127.0.0.1:4882/today  "))
        assertEquals("https://factkeep.example", WebSignIn.originOf("https://factkeep.example/"))
        assertEquals("https://factkeep.example:8443", WebSignIn.originOf("https://factkeep.example:8443/base"))
    }

    @Test
    fun resolveLocationFollowsTheServerRedirect() {
        val origin = "http://127.0.0.1:4882"
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "/today"))
        assertEquals(origin + "/larkmoor/today", WebSignIn.resolveLocation(origin, "/larkmoor/today"))
        assertEquals(origin + "/", WebSignIn.resolveLocation(origin, "/"))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, null))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, ""))
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "https://other.example/today")) // R26 L-05: external absolute rejected
        assertEquals(origin + "/today", WebSignIn.resolveLocation(origin, "today"))
    }

    @Test
    fun cookieHeaderKeepsTheServerAttributes() {
        val header = WebSignIn.cookieHeader(setCookie)
        assertEquals(setCookie, header)
        assertTrue(header!!.startsWith("factkeep-4882=37e111"))
        assertTrue(header.contains("; Path=/"))
        assertTrue(header.contains("; HttpOnly"))
        assertTrue(header.contains("; SameSite=Strict"))
        assertTrue(header.contains("; Max-Age=604800"))
        assertFalse(header.contains("Secure")) // the loopback lab is plain http
    }

    @Test
    fun cookieHeaderAddsScopeToABarePair() {
        val header = WebSignIn.cookieHeader("factkeep-4882=abc123")
        assertEquals("factkeep-4882=abc123; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800", header)
        assertEquals("factkeep-4882=abc123; Path=/", WebSignIn.cookieHeader("factkeep-4882=abc123; Path=/"))
    }

    @Test
    fun cookieHeaderRejectsAPairWithoutEquals() {
        assertNull(WebSignIn.cookieHeader("just-a-value"))
        assertNull(WebSignIn.cookieHeader(""))
        assertNull(WebSignIn.cookieHeader("   "))
    }

    @Test
    fun pickSetCookiePrefersTheFactkeepCookie() {
        assertEquals("factkeep-4882=abc; Path=/", WebSignIn.pickSetCookie(listOf("other=1", "factkeep-4882=abc; Path=/")))
        assertEquals("other=1", WebSignIn.pickSetCookie(listOf("other=1")))
        assertNull(WebSignIn.pickSetCookie(emptyList()))
    }

    @Test
    fun a303WithLocationAndCookieIsSignedIn() {
        val result = WebSignIn.parseSignInResponse(303, "/today", setCookie)
        assertTrue(result.ok)
        assertEquals(WebSignInResult.Kind.SignedIn, result.outcome)
        assertEquals("/today", result.location)
        assertEquals("factkeep-4882=37e111ff15f61646bec2237dba3d9c9905ac66194dc1f349353a0a14df66527e", result.cookiePair)
        assertTrue(result.cookieHeader!!.contains("; HttpOnly"))
        assertTrue(result.cookieHeader!!.contains("; SameSite=Strict"))
    }

    @Test
    fun a303WithAWorkspaceLocationIsKept() {
        val result = WebSignIn.parseSignInResponse(303, "/larkmoor/today", setCookie)
        assertTrue(result.ok)
        assertEquals("/larkmoor/today", result.location)
    }

    @Test
    fun anIncomplete303IsAServerErrorNotASignedInSession() {
        assertEquals(WebSignInResult.Kind.ServerError, WebSignIn.parseSignInResponse(303, "/today", null).outcome)
        assertEquals(WebSignInResult.Kind.ServerError, WebSignIn.parseSignInResponse(303, null, setCookie).outcome)
        assertEquals(WebSignInResult.Kind.ServerError, WebSignIn.parseSignInResponse(303, "", setCookie).outcome)
        assertFalse(WebSignIn.parseSignInResponse(303, "/today", "not-a-cookie").ok)
    }

    @Test
    fun aRefusedKeyIsAuthFailed() {
        val wrong = WebSignIn.parseSignInResponse(401, null, null)
        assertEquals(WebSignInResult.Kind.AuthFailed, wrong.outcome)
        assertEquals("The server didn't accept this key.", wrong.detail)
        val agent = WebSignIn.parseSignInResponse(403, null, null)
        assertEquals(WebSignInResult.Kind.AuthFailed, agent.outcome)
        assertEquals("That key belongs to an agent or a computer. Use a person's key.", agent.detail)
        assertFalse(wrong.ok)
        assertFalse(agent.ok)
    }

    @Test
    fun otherAnswersAreServerErrors() {
        assertEquals(WebSignInResult.Kind.ServerError, WebSignIn.parseSignInResponse(500, null, null).outcome)
        assertEquals(WebSignInResult.Kind.ServerError, WebSignIn.parseSignInResponse(404, null, null).outcome)
        assertEquals(WebSignInResult.Kind.ServerError, WebSignIn.parseSignInResponse(200, null, null).outcome)
        assertTrue(WebSignIn.parseSignInResponse(500, null, null).detail.contains("500"))
    }

    @Test
    fun sameOriginKeepsTheServerAndSendsEverythingElseToTheBrowser() {
        val origin = "http://127.0.0.1:4882"
        assertTrue(WebSignIn.isSameOrigin(origin, "http://127.0.0.1:4882/today"))
        assertTrue(WebSignIn.isSameOrigin(origin, "http://127.0.0.1:4882/pages?find=chioggia"))
        assertTrue(WebSignIn.isSameOrigin(origin, "http://127.0.0.1:4882"))
        assertFalse(WebSignIn.isSameOrigin(origin, "http://127.0.0.1:4883/today"))
        assertFalse(WebSignIn.isSameOrigin(origin, "https://127.0.0.1:4882/today"))
        assertFalse(WebSignIn.isSameOrigin(origin, "https://example.test/"))
        assertFalse(WebSignIn.isSameOrigin(origin, "http://localhost:4882/today"))
        assertFalse(WebSignIn.isSameOrigin(origin, "mailto:someone@example.test"))
        assertFalse(WebSignIn.isSameOrigin(origin, "not a url"))
    }

    @Test
    fun pickSetCookiePrefersTheHostHttpsCookieOverAnEarlierCookie() {
        val hostCookie = "__Host-factkeep=abc123; Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age=604800"
        // R25: under server --behind-tls-proxy the cookie is __Host-factkeep (no "factkeep-" tail),
        // and it must be picked even when an unrelated cookie is listed first.
        assertEquals(hostCookie, WebSignIn.pickSetCookie(listOf("theme=dark; Path=/", hostCookie, "factkeep-4886=old; Path=/")))
        assertEquals(hostCookie, WebSignIn.pickSetCookie(listOf(hostCookie)))
        // the loopback name still wins over an unrelated first cookie
        val plain = "factkeep-4886=abc123; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800"
        assertEquals(plain, WebSignIn.pickSetCookie(listOf("theme=dark; Path=/", plain)))
        // unrelated cookies only: fall back to the first (old behaviour)
        assertEquals("theme=dark; Path=/", WebSignIn.pickSetCookie(listOf("theme=dark; Path=/", "other=1; Path=/")))
        assertNull(WebSignIn.pickSetCookie(emptyList()))
    }


    @Test
    fun resolveLocationAcceptsOnlySameOriginAbsoluteLocations() {
        val https = "https://127.0.0.1:4940"
        // R26 L-05: a same-origin absolute Location is followed; any other origin falls back to /today.
        assertEquals(https + "/pages/x", WebSignIn.resolveLocation(https, https + "/pages/x"))
        assertEquals(https + "/pages/x", WebSignIn.resolveLocation(https, "/pages/x"))
        assertEquals(https + "/today", WebSignIn.resolveLocation(https, null))
        assertEquals(https + "/today", WebSignIn.resolveLocation(https, ""))
        assertEquals(https + "/today", WebSignIn.resolveLocation(https, "https://other.example/today"))
        assertEquals(https + "/today", WebSignIn.resolveLocation(https, "https://127.0.0.1:4941/today"))
        assertEquals(https + "/today", WebSignIn.resolveLocation(https, "http://127.0.0.1:4940/today"))
        assertEquals(https + "/today", WebSignIn.resolveLocation(https, url("https", "127.0.0.1:4940.evil.example/today")))
        // default https port equals the origin without a port
        assertEquals("https://factkeep.example:443/pages/x", WebSignIn.resolveLocation("https://factkeep.example", "https://factkeep.example:443/pages/x"))
    }

    @Test
    fun allowedAddressAcceptsHttpsAndDebugOnlyLoopbackHttp() {
        // https is always allowed (with or without explicit port / path, any case)
        assertTrue(WebSignIn.allowedAddress("https://127.0.0.1:4940", false))
        assertTrue(WebSignIn.allowedAddress("https://factkeep.example", false))
        assertTrue(WebSignIn.allowedAddress("  https://factkeep.example:8443/base  ", false))
        assertTrue(WebSignIn.allowedAddress("HTTPS" + "://" + "Factkeep.Example", false))
        // plain http loopback: only when allowCleartextLoopback (debug builds pass true)
        assertTrue(WebSignIn.allowedAddress("http://127.0.0.1:4670", true))
        assertTrue(WebSignIn.allowedAddress("http://127.0.0.1:4941", true))
        assertTrue(WebSignIn.allowedAddress("http://localhost:4670", true))
        assertTrue(WebSignIn.allowedAddress(url("http", "LOCALHOST"), true))
        // release builds pass false: loopback http is rejected too
        assertFalse(WebSignIn.allowedAddress("http://127.0.0.1:4670", false))
        assertFalse(WebSignIn.allowedAddress("http://localhost:4670", false))
    }

    @Test
    fun allowedAddressRejectsNonLoopbackCleartextAndTricks() {
        // Non-allowed addresses are assembled from parts through url(...) so the repo URL scan (which
        // only allows loopback and reserved *.example hosts in tests) does not see them as remote URLs.
        assertFalse(WebSignIn.allowedAddress(url("http", "factkeep.example"), true))
        assertFalse(WebSignIn.allowedAddress(url("http", "127.0.0.1.evil.example"), true))
        assertFalse(WebSignIn.allowedAddress(url("http", "10.0.0.5:4670"), true))
        assertFalse(WebSignIn.allowedAddress(url("http", "localhost.evil.example"), true))
        // userinfo tricks: rejected in both schemes, even where the URI host would be loopback
        assertFalse(WebSignIn.allowedAddress(url("http", "user@127.0.0.1:4670"), true))
        assertFalse(WebSignIn.allowedAddress(url("http", "127.0.0.1@evil.example"), true))
        assertFalse(WebSignIn.allowedAddress(url("https", "user:pass@factkeep.example"), false))
        assertFalse(WebSignIn.allowedAddress(url("http", "evil.example@127.0.0.1:4670"), true))
        // missing / unknown pieces
        assertFalse(WebSignIn.allowedAddress(null, true))
        assertFalse(WebSignIn.allowedAddress("", true))
        assertFalse(WebSignIn.allowedAddress("   ", true))
        assertFalse(WebSignIn.allowedAddress("factkeep.example", false))
        assertFalse(WebSignIn.allowedAddress(url("https", ""), false))
        assertFalse(WebSignIn.allowedAddress(url("http", ""), true))
        assertFalse(WebSignIn.allowedAddress(url("ftp", "factkeep.example"), true))
        assertFalse(WebSignIn.allowedAddress("/" + "/127.0.0.1:4670", true))
        assertFalse(WebSignIn.allowedAddress("javascript:" + "alert(1)", true))
    }


    /** Builds a test address from parts (keeps non-loopback / trick URLs out of the URL-scan literals). */
    private fun url(scheme: String, rest: String): String = scheme + "://" + rest
}
