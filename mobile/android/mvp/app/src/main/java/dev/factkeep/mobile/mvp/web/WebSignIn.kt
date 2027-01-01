package dev.factkeep.mobile.mvp.web

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URI
import java.net.URL
import java.net.URLEncoder

/**
 * Result of the native POST /sign-in used to obtain a browser session for the WebView web app.
 * The key never appears in this result; only the server's cookie pair (the session token) and
 * redirect location do. kind tells the ViewModel whether to open the web app, show the server's
 * sign-in page, or show a native error with Retry.
 */
data class WebSignInResult(
    val outcome: Kind,
    val location: String? = null,
    val cookiePair: String? = null,
    val cookieHeader: String? = null,
    val detail: String = "",
) {
    enum class Kind { SignedIn, AuthFailed, Unreachable, ServerError }
    val ok: Boolean get() = outcome == Kind.SignedIn
}

/**
 * The web-app sign-in contract (verified against crates/server/src/page.rs and the lab):
 *   POST {origin}/sign-in  Origin: {origin}  Accept: text/html  Content-Type: x-www-form-urlencoded
 *   body key=<key>  ->  303 See Other + Location (/today or /{space}/today) + Set-Cookie:
 *   factkeep-<port>=<token>; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800
 *   Behind the TLS proxy (server --behind-tls-proxy, https origin) the cookie name is the
 *   host-scoped __Host-factkeep instead (Secure; no Domain): __Host-factkeep=<token>; Path=/;
 *   Secure; HttpOnly; SameSite=Strict; Max-Age=604800 — pickSetCookie recognises both names.
 *   wrong key -> 401 + sign-in page; agent/non-person key -> 403 + sign-in page.
 * The same XML form posts to /sign-in inside the WebView when we open {origin}/ for a manual sign-in.
 */
object WebSignIn {

    /** "http://127.0.0.1:4882/" and "http://127.0.0.1:4882" both become "http://127.0.0.1:4882". */
    fun originOf(address: String): String {
        val clean = address.trim().trimEnd('/')
        return try {
            val uri = URI(clean)
            val scheme = uri.scheme?.lowercase() ?: return clean
            val host = uri.host ?: return clean
            val port = if (uri.port >= 0) ":" + uri.port else ""
            scheme + "://" + host + port
        } catch (error: Exception) {
            clean
        }
    }

    /**
     * Client-side address policy (round 26, M-01): an https address is allowed; plain http only when
     * [allowCleartextLoopback] is true (debug builds) and the host is loopback (127.0.0.1 or
     * localhost). Anything else — no scheme, no host, unknown scheme, a non-loopback http host or
     * any userinfo in the authority (user@host / user:pass@host / @host tricks) — is rejected.
     * Release builds pass false, so the Connect form and auto sign-in accept HTTPS only (the
     * release network security config also forbids cleartext at the platform level).
     */
    fun allowedAddress(address: String?, allowCleartextLoopback: Boolean): Boolean {
        val clean = address?.trim().orEmpty()
        if (clean.isEmpty()) return false
        val afterScheme = clean.substringAfter("://", "")
        if (afterScheme.isEmpty()) return false
        // Reject userinfo in any form before URI parsing: a URI host could still be loopback while
        // the text looks like another host (evil@127.0.0.1 / 127.0.0.1@evil).
        val authority = afterScheme.substringBefore('/').substringBefore('?').substringBefore('#')
        if (authority.contains('@')) return false
        val uri = try {
            URI(clean)
        } catch (error: Exception) {
            return false
        }
        val scheme = uri.scheme?.lowercase() ?: return false
        val host = uri.host?.lowercase() ?: return false
        if (host.isBlank()) return false
        if (scheme == "https") return true
        if (scheme != "http") return false
        if (!allowCleartextLoopback) return false
        return host == "127.0.0.1" || host == "localhost"
    }

    /** True when url stays on the server origin (the WebView keeps it); anything else opens a browser. */
    fun isSameOrigin(origin: String, url: String): Boolean = try {
        val a = URI(origin)
        val b = URI(url)
        a.scheme.equals(b.scheme, ignoreCase = true) &&
            a.host.equals(b.host, ignoreCase = true) &&
            effectivePort(a) == effectivePort(b)
    } catch (error: Exception) {
        false
    }

    private fun effectivePort(uri: URI): Int = when {
        uri.port >= 0 -> uri.port
        uri.scheme.equals("https", ignoreCase = true) -> 443
        else -> 80
    }

    /**
     * Absolute URL for the WebView: follows the server's Location, defaulting to /today. An
     * absolute http(s) Location is accepted only when it is same-origin as [origin] (scheme, host
     * and effective port — round 26, L-05); an external absolute Location falls back to
     * origin/today so a compromised server cannot show another origin inside the shell.
     */
    fun resolveLocation(origin: String, location: String?): String {
        val target = location?.trim().orEmpty()
        return when {
            target.isEmpty() -> origin + "/today"
            target.startsWith("http://", ignoreCase = true) || target.startsWith("https://", ignoreCase = true) ->
                if (isSameOrigin(origin, target)) target else origin + "/today"
            target.startsWith("/") -> origin + target
            else -> origin + "/" + target
        }
    }

    /**
     * The Set-Cookie value to hand to WebView's CookieManager: the server's name=value pair with its
     * attributes (Path=/; HttpOnly; SameSite=Strict; Max-Age=604800) kept verbatim; a bare pair gets
     * the same attributes appended so a hand-written cookie still scopes to the whole origin.
     */
    fun cookieHeader(setCookie: String): String? {
        val clean = setCookie.trim().trimEnd(';').trim()
        val pair = clean.substringBefore(';').trim()
        if (!pair.contains('=')) return null
        return if (clean.contains(';')) clean else pair + "; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800"
    }

    /**
     * Picks the Factkeep session cookie from one response's Set-Cookie values: the loopback name
     * factkeep-<port> or the HTTPS / TLS-proxy name __Host-factkeep (which does not contain
     * "factkeep-", so it is matched explicitly). Either wins over an unrelated cookie; the first
     * cookie is only a fallback for an unexpected name.
     */
    fun pickSetCookie(setCookies: List<String>): String? =
        setCookies.firstOrNull {
            it.trim().substringBefore('=').trim() == "__Host-factkeep" || it.contains("factkeep-")
        } ?: setCookies.firstOrNull()

    /** Pure decision from the HTTP answer (unit-tested with the real lab values). */
    fun parseSignInResponse(code: Int, location: String?, setCookie: String?): WebSignInResult {
        if (code in 300..399) {
            val cookie = setCookie?.let { cookieHeader(it) }
            if (location.isNullOrBlank() || cookie == null) {
                return WebSignInResult(
                    WebSignInResult.Kind.ServerError,
                    detail = "The server's sign-in answer was incomplete. Try again.",
                )
            }
            return WebSignInResult(
                WebSignInResult.Kind.SignedIn,
                location = location.trim(),
                cookiePair = cookie.substringBefore(';').trim(),
                cookieHeader = cookie,
            )
        }
        if (code == 401) {
            return WebSignInResult(WebSignInResult.Kind.AuthFailed, detail = "The server didn't accept this key.")
        }
        if (code == 403) {
            return WebSignInResult(
                WebSignInResult.Kind.AuthFailed,
                detail = "That key belongs to an agent or a computer. Use a person's key.",
            )
        }
        return WebSignInResult(WebSignInResult.Kind.ServerError, detail = "The server answered " + code + ".")
    }

    /**
     * Signs this device in to the web app on the calling (IO) thread. HttpURLConnection, no
     * redirect following (the 303 + Set-Cookie is the answer we need), short timeouts. The key is
     * sent only in the form body to the server origin and never logged or persisted here.
     */
    fun post(origin: String, key: String, connectTimeoutMs: Int = 5000, readTimeoutMs: Int = 8000): WebSignInResult {
        val clean = key.trim()
        if (clean.isEmpty()) return WebSignInResult(WebSignInResult.Kind.AuthFailed, detail = "Enter a key.")
        var connection: HttpURLConnection? = null
        return try {
            connection = (URL(origin + "/sign-in").openConnection() as HttpURLConnection).apply {
                requestMethod = "POST"
                instanceFollowRedirects = false
                connectTimeout = connectTimeoutMs
                readTimeout = readTimeoutMs
                doOutput = true
                setRequestProperty("Accept", "text/html")
                setRequestProperty("Origin", origin)
                setRequestProperty("Content-Type", "application/x-www-form-urlencoded")
            }
            val body = "key=" + URLEncoder.encode(clean, "UTF-8")
            connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
            val code = connection.responseCode
            val location = connection.getHeaderField("Location")
            val setCookies = connection.headerFields
                .filterKeys { it != null && it.equals("Set-Cookie", ignoreCase = true) }
                .values
                .flatten()
            val setCookie = pickSetCookie(setCookies)
            // Drain the small answer so the connection closes cleanly (the page never reaches the UI).
            runCatching {
                val stream = if (code in 200..299) connection.inputStream else connection.errorStream
                stream?.use { it.readBytes() }
            }
            parseSignInResponse(code, location, setCookie)
        } catch (error: IOException) {
            // Friendly copy only: the raw socket/okhttp message (internal class names) is not shown.
            WebSignInResult(
                WebSignInResult.Kind.Unreachable,
                detail = "The server didn't answer. Check the address and whether the server runs, then try again.",
            )
        } catch (error: Exception) {
            WebSignInResult(
                WebSignInResult.Kind.ServerError,
                detail = error.message ?: "The sign-in call failed.",
            )
        } finally {
            connection?.disconnect()
        }
    }
}
