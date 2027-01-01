package dev.factkeep.mobile.mvp.web

/**
 * Round 27 (M-02): the shell never leaves the server's own sign-in page (with its key field) in the
 * WebView. Whenever the web app cannot be opened with a session -- no saved key, a stored key the
 * server refused, a manually entered key that was refused, or an unreachable server -- the shell
 * switches to the native Connect form with one of these notices instead. Pure so the wording and
 * the selection are JVM-testable; the key itself is never part of a notice or a log.
 */
object SignInFallback {
    enum class Why { NO_KEY, STORED_KEY_REFUSED, MANUAL_KEY_REFUSED, UNREACHABLE }

    const val NO_KEY: String = "Sign in with your key to open the web app."
    const val STORED_KEY_REFUSED: String = "The server didn't accept the stored key. Enter it again."
    const val MANUAL_KEY_REFUSED: String = "The server didn't accept that key. Check it and try again."
    const val UNREACHABLE: String = "The server didn't answer. Check the address and whether the server runs, then try again."

    /** The notice shown on the native Connect form for a fallback reason. */
    fun notice(why: Why): String = when (why) {
        Why.NO_KEY -> NO_KEY
        Why.STORED_KEY_REFUSED -> STORED_KEY_REFUSED
        Why.MANUAL_KEY_REFUSED -> MANUAL_KEY_REFUSED
        Why.UNREACHABLE -> UNREACHABLE
    }

    /**
     * Why the server showed its sign-in page when the shell will not retry (no saved key, or the
     * guard refused a retry): no key at all, or a stored key that could not open the app.
     */
    fun whyForSignInPage(hasSavedKey: Boolean): Why =
        if (hasSavedKey) Why.STORED_KEY_REFUSED else Why.NO_KEY

    /** Why a native sign-in attempt's key was refused: a stored key (forgotten) or a typed one. */
    fun whyForAuthFailure(clearSavedOnAuthFailure: Boolean): Why =
        if (clearSavedOnAuthFailure) Why.STORED_KEY_REFUSED else Why.MANUAL_KEY_REFUSED
}
