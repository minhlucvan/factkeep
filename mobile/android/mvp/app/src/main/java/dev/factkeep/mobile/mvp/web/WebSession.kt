package dev.factkeep.mobile.mvp.web

import android.webkit.CookieManager
import android.webkit.WebStorage

/**
 * The WebView side of the web-app session: installs the session cookie obtained by the native
 * POST /sign-in and clears the browser session on sign-out / disconnect / change server.
 *
 * Cookies are first-party only (see WebAppScreen: acceptThirdPartyCookies = false). The session
 * cookie is HttpOnly and SameSite=Strict on the server; CookieManager.setCookie receives the
 * server's full Set-Cookie value (name=value; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800).
 * Call on the main thread (ViewModel applies results there); this file holds no key material.
 */
object WebSession {

    /** Installs the session cookie for origin. Returns true when a cookie was handed to WebView. */
    fun installCookie(origin: String, cookieHeader: String?): Boolean {
        if (cookieHeader.isNullOrBlank()) return false
        return try {
            val manager = CookieManager.getInstance()
            manager.setAcceptCookie(true)
            manager.setCookie(origin, cookieHeader)
            manager.flush()
            true
        } catch (error: Exception) {
            false
        }
    }

    /** Persists WebView cookies to disk so a cookie-only sign-in survives a relaunch. */
    fun flushCookies() {
        runCatching { CookieManager.getInstance().flush() }
    }

    /** Clears every WebView cookie and the web app's DOM storage (sign-out, disconnect, change server). */
    fun clearCookies() {
        try {
            val manager = CookieManager.getInstance()
            manager.removeAllCookies(null)
            manager.flush()
        } catch (error: Exception) {
            // A WebView provider that is not ready has no cookies to clear.
        }
        runCatching { WebStorage.getInstance().deleteAllData() }
    }

    /** The cookie pair currently stored for origin (name=value), for diagnostics only; never logged with values. */
    fun hasSession(origin: String): Boolean = try {
        !CookieManager.getInstance().getCookie(origin).isNullOrBlank()
    } catch (error: Exception) {
        false
    }
}
