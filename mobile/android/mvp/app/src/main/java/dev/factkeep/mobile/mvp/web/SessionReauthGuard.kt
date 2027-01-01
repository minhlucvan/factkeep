package dev.factkeep.mobile.mvp.web

/**
 * Decides when a server sign-in page shown in the WebView may trigger ONE automatic native
 * re-sign-in from the stored Keystore key (session expiry after a server restart).
 *
 *  - Only with a stored key: cookie-only sessions leave the server sign-in page alone (the user
 *    signs in there; no re-auth, no loop).
 *  - Never while an attempt is in flight.
 *  - After a successful re-auth the shell reloads the intended path once. If that reload still
 *    shows the sign-in page (the new cookie was not accepted) the guard skips that one page, so
 *    there is no automatic loop; a later reload/navigation may try once again.
 *  - A failed attempt does not auto-reload; the server sign-in page stays visible for the user.
 *  - Seeing any app page (not a sign-in page) clears the expectation.
 * The guard is pure (no Android/IO) and unit-tested; the ViewModel owns one instance and resets it
 * on sign-out, change-server, disconnect and every new sign-in.
 */
class SessionReauthGuard {
    var inFlight: Boolean = false
        private set
    private var expectReloadFor: String? = null

    /** True when the caller should start a native re-sign-in for this sign-in page. */
    fun onSignInPage(path: String?, hasSavedKey: Boolean): Boolean {
        if (path.isNullOrEmpty() || !hasSavedKey || inFlight) return false
        if (expectReloadFor == path) {
            // This is the reload of the intended path after a successful re-auth: let it stand
            // (if it is a sign-in page again, show it; do not loop).
            expectReloadFor = null
            return false
        }
        return true
    }

    /** Suppress the next sign-in page for path (used when the shell deliberately shows it). */
    fun suppressOnce(path: String?) {
        if (!path.isNullOrEmpty()) expectReloadFor = path
    }

    fun started() {
        inFlight = true
    }

    fun finished(succeeded: Boolean, path: String?) {
        inFlight = false
        if (succeeded && !path.isNullOrEmpty()) expectReloadFor = path
    }

    /** A normal app page (not a sign-in page) loaded: clear the reload expectation. */
    fun onAppPage() {
        expectReloadFor = null
    }

    fun reset() {
        inFlight = false
        expectReloadFor = null
    }
}
