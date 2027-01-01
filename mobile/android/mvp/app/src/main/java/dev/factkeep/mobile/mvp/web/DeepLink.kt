package dev.factkeep.mobile.mvp.web

import java.net.URI

/**
 * Maps a factkeep:// deep link to a same-origin relative path ("/...") that is appended to the
 * known server origin: {origin}{path}. Only the factkeep scheme is accepted.
 *
 * The first segment after "://" is the web app's first path segment, not a host:
 *   factkeep://today                    -> /today
 *   factkeep://pages/notes/chioggia     -> /pages/notes/chioggia
 *   factkeep://pages?find=chioggia      -> /pages?find=chioggia
 *   factkeep://pages/notes/chioggia#c   -> /pages/notes/chioggia#c
 *   factkeep://                         -> /today
 *   factkeep:///pages/notes/chioggia    -> /pages/notes/chioggia
 *
 * Safety: the result always begins with exactly one "/", never carries a scheme, userinfo, port,
 * backslash, dot segment or protocol-relative prefix, and query/fragment are kept in their already
 * encoded form after validation. So a link can only ever address a path on the configured server
 * origin; anything that looks like a host/scheme trick is rejected (null) and the link is ignored.
 */
object DeepLink {
    const val SCHEME = "factkeep"
    const val DEFAULT_PATH = "/today"

    // No '$' (avoid template/escape ambiguity), no quotes, no backslash, no whitespace/control.
    private val PATH_OK = Regex("^/[A-Za-z0-9._~!&'()*+,;=:@%/\\-]*$")
    private val TAIL_OK = Regex("^[A-Za-z0-9._~!&'()*+,;=:@%/?#\\-]*$")

    /** Returns the same-origin relative path for a factkeep:// link, or null when not a safe link. */
    fun pathOf(raw: String?): String? {
        val text = raw?.trim().orEmpty()
        if (text.isEmpty()) return null
        val prefix = SCHEME + "://"
        if (!text.startsWith(prefix, ignoreCase = true)) return null
        var rest = text.substring(prefix.length)

        var fragment: String? = null
        val hash = rest.indexOf('#')
        if (hash >= 0) {
            fragment = rest.substring(hash + 1)
            rest = rest.substring(0, hash)
        }
        var query: String? = null
        val qm = rest.indexOf('?')
        if (qm >= 0) {
            query = rest.substring(qm + 1)
            rest = rest.substring(0, qm)
        }
        if (rest.contains('\\')) return null
        val slash = rest.indexOf('/')
        val authority = if (slash >= 0) rest.substring(0, slash) else rest
        val tail = if (slash >= 0) rest.substring(slash) else ""
        // The authority is a path segment on our origin. Reject anything shaped like userinfo, a
        // port, an IPv6 literal or a nested scheme (e.g. factkeep://https://evil.test).
        if (authority.contains('@') || authority.contains(':') || authority.contains('[') ||
            authority.contains(']') || authority.contains('%')
        ) {
            return null
        }
        if (!PATH_OK.matches("/" + authority + tail)) return null
        var path = ("/" + authority + tail).replace(Regex("/{2,}"), "/")
        if (path.contains("..") || path.contains("//")) return null
        if (!path.startsWith("/")) path = "/" + path
        // "/" is the web app's home: the default Today.
        if (path == "/") path = DEFAULT_PATH
        if (query != null && !TAIL_OK.matches(query)) return null
        if (fragment != null && !TAIL_OK.matches(fragment)) return null
        return path + (if (query != null) "?" + query else "") + (if (fragment != null) "#" + fragment else "")
    }

    /**
     * The path+query+fragment of a same-origin URL (for the session-expiry re-auth: reload the
     * intended path that was in the WebView when the server showed its sign-in page).
     */
    fun relativePathOf(origin: String, url: String): String? {
        if (!WebSignIn.isSameOrigin(origin, url)) return null
        return try {
            val uri = URI(url)
            val path = uri.rawPath?.takeIf { it.isNotEmpty() } ?: "/"
            val q = uri.rawQuery
            val f = uri.rawFragment
            path + (if (q != null) "?" + q else "") + (if (f != null) "#" + f else "")
        } catch (error: Exception) {
            null
        }
    }

    /** True for the server's sign-in pages: "/" or "/sign-in" (with or without query/fragment). */
    fun isSignInPath(path: String?): Boolean {
        if (path.isNullOrEmpty()) return false
        val clean = path.substringBefore('?').substringBefore('#')
        return clean == "/" || clean == "/sign-in"
    }
}
