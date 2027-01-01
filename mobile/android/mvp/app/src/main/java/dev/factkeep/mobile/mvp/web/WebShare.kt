package dev.factkeep.mobile.mvp.web

/**
 * Round 23: Android share target -> the web app's capture route.
 *
 * Round 27 (M-03): a shared text becomes the relative path /new#text=<encoded> — in the FRAGMENT,
 * which the browser never sends to the server or a proxy access log (the web app reads it, clears
 * it from the address and replaces the history entry so Back/Reload cannot replay the capture).
 * The web app's capture route creates a page from the text and opens it in the Tiptap editor. The
 * path goes through the same pending / deep-link machinery as a factkeep:// link: loaded in the
 * WebView when signed in, held as pending across sign-in/connect otherwise.
 *
 * Text handling: trimmed; blank (or whitespace only) is ignored (null); capped at
 * [MAX_TEXT_CHARS] characters without splitting a surrogate pair; internal newlines are kept.
 * Encoding is the pure equivalent of android.net.Uri.encode (RFC 2396): letters, digits and
 * -_.!~*'() stay as they are; a space becomes %20 (never +), newline %0A, CR %0D, & ? # + % / : =
 * and every other byte become UTF-8 percent-encoded with upper-case hex digits. Keeping it pure
 * makes the mapping JVM-testable; the emulator walk confirms the server decodes the text exactly.
 * The shared text is never logged (logs redact the query to /new?text=…).
 */
object WebShare {
    /** Shared text above this many characters is cut (the fragment stays in the WebView URL). */
    const val MAX_TEXT_CHARS = 20_000
    const val CAPTURE_PATH = "/new"
    const val PARAM = "text"
    private const val SAFE = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.!~*'()"
    private val SAFE_SET: Set<Char> = SAFE.toSet()

    /** The capture path for a shared text, or null for blank/empty text (nothing to capture). */
    fun pathFor(text: String?): String? {
        val trimmed = text?.trim().orEmpty()
        if (trimmed.isEmpty()) return null
        var capped = trimmed
        if (capped.length > MAX_TEXT_CHARS) {
            var end = MAX_TEXT_CHARS
            // Never cut a UTF-16 surrogate pair in half.
            if (Character.isHighSurrogate(capped[end - 1])) end -= 1
            capped = capped.substring(0, end).trimEnd()
        }
        if (capped.isEmpty()) return null
        return CAPTURE_PATH + "#" + PARAM + "=" + encode(capped)
    }

    /** Pure equivalent of android.net.Uri.encode: unreserved characters stay, the rest is UTF-8 %XX. */
    fun encode(text: String): String {
        val out = StringBuilder(text.length + 16)
        var i = 0
        while (i < text.length) {
            val cp = text.codePointAt(i)
            val count = Character.charCount(cp)
            if (cp < 0x80 && SAFE_SET.contains(cp.toChar())) {
                out.append(cp.toChar())
            } else {
                val bytes = String(Character.toChars(cp)).toByteArray(Charsets.UTF_8)
                for (b in bytes) {
                    val v = b.toInt() and 0xFF
                    out.append('%')
                    out.append(HEX[v ushr 4])
                    out.append(HEX[v and 0x0F])
                }
            }
            i += count
        }
        return out.toString()
    }

    private const val HEX = "0123456789ABCDEF"

    /** True when a (relative) path is the capture route (with or without #text= or the old ?text=). */
    fun isCapturePath(path: String?): Boolean {
        if (path == null) return false
        val clean = path.substringBefore('#')
        return clean == CAPTURE_PATH || clean.startsWith(CAPTURE_PATH + "?")
    }

    /**
     * For logs: the shared text is user content and must not be written to logcat. A capture path or
     * URL becomes /new#text=… — the fragment form (round 27) and the older ?text= form are both
     * redacted; anything else is returned unchanged.
     */
    fun redact(value: String): String {
        val query = value.indexOf(CAPTURE_PATH + "?" + PARAM + "=")
        val hash = value.indexOf(CAPTURE_PATH + "#" + PARAM + "=")
        val at = listOf(query, hash).filter { it >= 0 }.minOrNull() ?: return value
        return value.substring(0, at) + CAPTURE_PATH + "#" + PARAM + "=…"
    }
}
