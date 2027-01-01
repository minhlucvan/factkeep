package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Round 22 deep-link mapping (factkeep:// -> same-origin relative path for {origin}{path}).
 * Pure JVM tests: no Android Uri or Intent is touched.
 */
class DeepLinkTest {

    @Test
    fun theDocumentedLinksMapToTheirWebPaths() {
        assertEquals("/today", DeepLink.pathOf("factkeep://today"))
        assertEquals("/pages/notes/chioggia", DeepLink.pathOf("factkeep://pages/notes/chioggia"))
        assertEquals("/pages?find=chioggia", DeepLink.pathOf("factkeep://pages?find=chioggia"))
        assertEquals("/pages/notes/chioggia#comments", DeepLink.pathOf("factkeep://pages/notes/chioggia#comments"))
        assertEquals("/pages?find=chioggia&view=all", DeepLink.pathOf("factkeep://pages?find=chioggia&view=all"))
        assertEquals("/journal", DeepLink.pathOf("factkeep://journal"))
        assertEquals("/tasks", DeepLink.pathOf("factkeep://tasks"))
        assertEquals("/today", DeepLink.pathOf("factkeep://"))
        assertEquals("/Today", DeepLink.pathOf("  FACTKEEP://Today  "))
        assertEquals("/today", DeepLink.pathOf("factkeep:///"))
    }

    @Test
    fun anEmptyOrRelativeTailStillMapsToTheOriginPath() {
        assertEquals("/pages/notes/chioggia", DeepLink.pathOf("factkeep:///pages/notes/chioggia"))
        assertEquals("/pages/notes/chioggia", DeepLink.pathOf("factkeep:////pages/notes/chioggia"))
        assertEquals("/today", DeepLink.pathOf("factkeep://"))
        assertEquals("/today?x=1", DeepLink.pathOf("factkeep://?x=1"))
        assertEquals("/today?x=1", DeepLink.pathOf("factkeep://today?x=1"))
    }

    @Test
    fun everyResultIsSameOriginRelative() {
        val links = listOf(
            "factkeep://today",
            "factkeep://pages/notes/chioggia",
            "factkeep://pages?find=chioggia",
            "factkeep://host.test/path",
            "factkeep:////evil.test/x",
            "factkeep:///\\evil.test",
            "factkeep://user@host.test/x",
            "factkeep://https://evil.test/x",
            "factkeep://host:8080/x",
            "factkeep://pages/../admin",
            "factkeep://pages/%2e%2e/admin",
            "factkeep://pages/notes/chioggia#frag",
            "factkeep://pages?find=chioggia%20seed",
        )
        for (link in links) {
            val path = DeepLink.pathOf(link) ?: continue
            assertTrue(link + " -> " + path, path.startsWith("/"))
            assertFalse(link + " -> " + path, path.startsWith("//"))
            assertFalse(link + " -> " + path, path.contains("://"))
            assertFalse(link + " -> " + path, path.contains("\\"))
            assertFalse(link + " -> " + path, path.contains(".."))
            // Appending to the origin can only ever address the origin's path.
            val url = "http://127.0.0.1:4882" + path
            assertTrue(link + " -> " + url, WebSignIn.isSameOrigin("http://127.0.0.1:4882", url))
        }
    }

    @Test
    fun hostAndSchemeTricksAreRejected() {
        assertNull(DeepLink.pathOf("https://example.test/pages/notes/chioggia"))
        assertNull(DeepLink.pathOf("http://127.0.0.1:4882/today"))
        assertNull(DeepLink.pathOf("factkeep:today"))
        assertNull(DeepLink.pathOf("factkeep://user@host.test/x"))
        assertNull(DeepLink.pathOf("factkeep://host:8080/x"))
        assertNull(DeepLink.pathOf("factkeep://https://evil.test/x"))
        assertNull(DeepLink.pathOf("factkeep://pages/../admin"))
        assertNull(DeepLink.pathOf("factkeep://pages/.."))
        assertNull(DeepLink.pathOf("factkeep://pages/notes/chioggia?x=a b"))
        assertNull(DeepLink.pathOf("factkeep://pages/notes/chioggia?x=a\tb"))
        assertNull(DeepLink.pathOf("factkeep://pages/notes/chioggia\\x"))
        assertNull(DeepLink.pathOf("factkeep://pages/<script>"))
        assertNull(DeepLink.pathOf("factkeep://pages/notes/chioggia#a b"))
        assertNull(DeepLink.pathOf(""))
        assertNull(DeepLink.pathOf("   "))
        assertNull(DeepLink.pathOf(null))
        assertNull(DeepLink.pathOf("not a link"))
    }

    @Test
    fun aHostLookingSegmentIsOnlyAFirstPathSegment() {
        // factkeep://host.test/x is a path on our origin (/host.test/x), never a navigation to host.test.
        assertEquals("/host.test/x", DeepLink.pathOf("factkeep://host.test/x"))
        // Extra leading slashes collapse; the result is still a single-slash path on our origin.
        assertEquals("/host.test/x", DeepLink.pathOf("factkeep:////host.test/x"))
        assertEquals("/evil.test/x", DeepLink.pathOf("factkeep:////evil.test/x"))
    }

    @Test
    fun relativePathOfRoundTripsSameOriginUrls() {
        val origin = "http://127.0.0.1:4882"
        assertEquals("/today", DeepLink.relativePathOf(origin, origin + "/today"))
        assertEquals("/pages/notes/chioggia", DeepLink.relativePathOf(origin, origin + "/pages/notes/chioggia"))
        assertEquals("/pages?find=chioggia", DeepLink.relativePathOf(origin, origin + "/pages?find=chioggia"))
        assertEquals("/today?go=handbook%2Fhow-we-work", DeepLink.relativePathOf(origin, origin + "/today?go=handbook%2Fhow-we-work"))
        assertEquals("/pages/notes/chioggia#comments", DeepLink.relativePathOf(origin, origin + "/pages/notes/chioggia#comments"))
        assertEquals("/", DeepLink.relativePathOf(origin, origin + "/"))
        assertEquals("/", DeepLink.relativePathOf(origin, origin))
        assertNull(DeepLink.relativePathOf(origin, "http://127.0.0.1:4883/today"))
        assertNull(DeepLink.relativePathOf(origin, "https://example.test/today"))
        assertNull(DeepLink.relativePathOf(origin, "not a url"))
    }

    @Test
    fun signInPathsAreRootOrSignIn() {
        assertTrue(DeepLink.isSignInPath("/"))
        assertTrue(DeepLink.isSignInPath("/sign-in"))
        assertTrue(DeepLink.isSignInPath("/sign-in?to=/today"))
        assertTrue(DeepLink.isSignInPath("/?to=/pages"))
        assertFalse(DeepLink.isSignInPath("/today"))
        assertFalse(DeepLink.isSignInPath("/pages/notes/chioggia"))
        assertFalse(DeepLink.isSignInPath("/sign-in-help"))
        assertFalse(DeepLink.isSignInPath(null))
        assertFalse(DeepLink.isSignInPath(""))
    }
}
