package dev.factkeep.mobile.mvp.web

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Round 23 share target mapping: EXTRA_TEXT -> /new#text=<encoded>. Pure JVM tests; the encoder is
 * the equivalent of android.net.Uri.encode (space %20, newline %0A, UTF-8 percent encoding).
 */
class WebShareTest {

    /**
     * Local percent-decoder for the tests. No java.net in test sources: the fixture-only-clean gate
     * reserves network APIs for the web-shell allowlist. '+' stays a literal plus here, matching
     * Uri.encode (which never emits '+' for a space).
     */
    private fun decode(path: String): String {
        val marker = if (path.contains("#text=")) "#text=" else "#text="
        val encoded = path.substringAfter(marker)
        val out = StringBuilder(encoded.length)
        var i = 0
        while (i < encoded.length) {
            if (encoded[i] == '%' && i + 2 < encoded.length) {
                val bytes = ArrayList<Byte>()
                while (i + 2 < encoded.length && encoded[i] == '%') {
                    bytes.add(encoded.substring(i + 1, i + 3).toInt(16).toByte())
                    i += 3
                }
                out.append(String(bytes.toByteArray(), Charsets.UTF_8))
            } else {
                out.append(encoded[i])
                i += 1
            }
        }
        return out.toString()
    }

    @Test
    fun plainTextBecomesTheCapturePath() {
        assertEquals("/new#text=hello", WebShare.pathFor("hello"))
        assertEquals("hello", decode(WebShare.pathFor("hello")!!))
        assertEquals("/new#text=Shared%20from%20Android%3A%20follow%20up", WebShare.pathFor("Shared from Android: follow up"))
        assertEquals("Shared from Android: follow up", decode(WebShare.pathFor("Shared from Android: follow up")!!))
    }

    @Test
    fun spacesArePercent20NotPlus() {
        val path = WebShare.pathFor("a b  c")!!
        assertEquals("/new#text=a%20b%20%20c", path)
        assertFalse(path.contains("+"))
        assertEquals("a b  c", decode(path))
    }

    @Test
    fun newlinesAndTabsAreKeptEncoded() {
        val text = "First line\nSecond line\n\nThird\twith tab"
        val path = WebShare.pathFor(text)!!
        assertEquals("/new#text=First%20line%0ASecond%20line%0A%0AThird%09with%20tab", path)
        assertTrue(path.contains("%0A"))
        assertFalse(path.contains("\n"))
        assertEquals(text, decode(path))
    }

    @Test
    fun queryAndFragmentCharactersAreEncodedInsideTheValue() {
        val text = "a&b?c#d+e%f/g:h=i j"
        val path = WebShare.pathFor(text)!!
        assertEquals("/new#text=a%26b%3Fc%23d%2Be%25f%2Fg%3Ah%3Di%20j", path)
        // round 27: the route's fragment '#' is the only raw '#'; no raw '?' or '&' (all encoded)
        assertEquals(0, path.count { it == '?' })
        assertTrue(path.startsWith("/new#text="))
        assertEquals(1, path.count { it == '#' })
        assertFalse(path.substringAfter("#text=").contains('&'))
        assertEquals(text, decode(path))
    }

    @Test
    fun unicodeIsUtf8PercentEncoded() {
        val text = "café – 日本 😀"
        val path = WebShare.pathFor(text)!!
        assertTrue(path.startsWith("/new#text=caf%C3%A9%20%E2%80%93%20"))
        assertTrue(path.contains("%F0%9F%98%80"))
        assertEquals(text, decode(path))
    }

    @Test
    fun unreservedCharactersStay() {
        assertEquals("/new#text=aZ09-_.!~*'()", WebShare.pathFor("aZ09-_.!~*'()"))
        assertEquals("/new#text=~ok", WebShare.pathFor("~ok"))
    }

    @Test
    fun blankTextIsIgnored() {
        assertNull(WebShare.pathFor(null))
        assertNull(WebShare.pathFor(""))
        assertNull(WebShare.pathFor("   "))
        assertNull(WebShare.pathFor("\n\t  \n"))
    }

    @Test
    fun surroundingWhitespaceIsTrimmedButInnerTextIsKept() {
        assertEquals("Title\nbody", decode(WebShare.pathFor("  Title\nbody  \n")!!))
        assertEquals("/new#text=Title%0Abody", WebShare.pathFor("  Title\nbody  \n"))
    }

    @Test
    fun theTextIsCappedWithoutSplittingASurrogatePair() {
        val long = "a".repeat(WebShare.MAX_TEXT_CHARS + 5000)
        val path = WebShare.pathFor(long)!!
        assertEquals("/new#text=" + "a".repeat(WebShare.MAX_TEXT_CHARS), path)
        // a surrogate pair at the cap boundary is dropped whole, never half
        val boundary = "a".repeat(WebShare.MAX_TEXT_CHARS - 1) + "😀" + "tail"
        val capped = WebShare.pathFor(boundary)!!
        assertEquals("/new#text=" + "a".repeat(WebShare.MAX_TEXT_CHARS - 1), capped)
        // a pair wholly inside the cap survives
        val inside = "a".repeat(10) + "😀" + "b".repeat(WebShare.MAX_TEXT_CHARS)
        val kept = WebShare.pathFor(inside)!!
        assertTrue(kept.contains("%F0%9F%98%80"))
        assertEquals(WebShare.MAX_TEXT_CHARS, decode(kept).length)
    }

    @Test
    fun capturePathsAreRecognisedAndRedactedForLogs() {
        assertTrue(WebShare.isCapturePath("/new#text=secret"))
        assertTrue(WebShare.isCapturePath("/new"))
        assertFalse(WebShare.isCapturePath("/today"))
        assertFalse(WebShare.isCapturePath("/news"))
        assertFalse(WebShare.isCapturePath(null))
        assertEquals("/new#text=…", WebShare.redact("/new#text=secret%20text"))
        assertEquals("http://127.0.0.1:4882/new#text=…", WebShare.redact("http://127.0.0.1:4882/new#text=secret"))
        assertEquals("/pages/notes/chioggia", WebShare.redact("/pages/notes/chioggia"))
        assertEquals("http://127.0.0.1:4882/today", WebShare.redact("http://127.0.0.1:4882/today"))
        // the shared words never survive redaction
        assertFalse(WebShare.redact("/new#text=my%20private%20note").contains("private"))
    }

    @Test
    fun theCapturePathUsesTheFragmentNeverAQuery() {
        // Round 27 (M-03): the shared words travel in the fragment, never in a query sent to the server.
        val path = WebShare.pathFor("Shared from Android: follow up")!!
        assertTrue(path.startsWith("/new#text="))
        assertFalse(path.contains("?text="))
        assertFalse(path.contains("?"))
        // old links are still recognised, and redaction covers both forms
        assertTrue(WebShare.isCapturePath("/new?text=old"))
        assertTrue(WebShare.isCapturePath("/new#text=new"))
        assertTrue(WebShare.isCapturePath("/new#text="))
        assertFalse(WebShare.isCapturePath("/new-page"))
        assertEquals("/new#text=…", WebShare.redact("/new?text=secret"))
        assertEquals("/new#text=…", WebShare.redact("/new#text=secret"))
        assertEquals("https://127.0.0.1:4950/new#text=…", WebShare.redact("https://127.0.0.1:4950/new#text=my%20private%20note"))
        assertFalse(WebShare.redact("https://127.0.0.1:4950/new#text=my%20private%20note").contains("private"))
        assertEquals("/new", WebShare.redact("/new"))
    }

}
