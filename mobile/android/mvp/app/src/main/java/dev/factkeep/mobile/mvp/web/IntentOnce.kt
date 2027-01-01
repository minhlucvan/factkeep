package dev.factkeep.mobile.mvp.web

import java.security.MessageDigest

/**
 * Round 25: handle a launch intent once, not on every Activity recreation.
 *
 * Android redelivers the Activity's last intent to onCreate after a configuration change (rotation,
 * font scale, dark mode, multi-window) and after process/state restoration; after process death
 * the Activity may come back with the task's BASE intent (an old share/deep link), not the last
 * one. R24 found that calling handleIntent(intent) unconditionally in onCreate therefore re-ran a
 * share capture (creating a duplicate page per rotation) and re-opened a retained deep link.
 *
 * MainActivity keeps a small list of fingerprints of the intents it has already handled, saves it
 * in onSaveInstanceState, and in onCreate handles the current intent only when its fingerprint is
 * not in that list. onNewIntent keeps handling warm intents and adds them. This skips any
 * already-handled intent (rotation, recreation, the retained base intent after process death) while
 * a genuinely NEW intent after state restoration is still handled.
 *
 * The signature is a pure function so it can be unit-tested without Android:
 *   - ACTION_SEND:  "send|" + mime type + "|" + EXTRA_TEXT text
 *   - ACTION_VIEW:  "view|" + dataString
 *   - anything else (launcher, gallery/ui_tree extras only): "" (nothing to replay)
 * Fingerprints are SHA-256 hex so saved instance state stays tiny even for 20,000-char shares
 * (the signature itself is never persisted and never logged).
 */
object IntentOnce {
    const val ACTION_SEND = "android.intent.action.SEND"
    const val ACTION_VIEW = "android.intent.action.VIEW"

    /** How many handled-intent fingerprints are remembered across recreation (most recent kept). */
    const val REMEMBER = 32

    /** The signature of one launch/warm intent; "" when it carries no share or deep link. */
    fun signature(action: String?, data: String?, type: String?, text: CharSequence?): String =
        when (action) {
            ACTION_SEND -> "send|" + type.orEmpty() + "|" + (text?.toString() ?: "")
            ACTION_VIEW -> "view|" + data.orEmpty()
            else -> ""
        }

    /** Bounded fingerprint of a signature for saved instance state; "" for an empty signature. */
    fun fingerprint(signature: String): String {
        if (signature.isEmpty()) return ""
        val digest = MessageDigest.getInstance("SHA-256").digest(signature.toByteArray(Charsets.UTF_8))
        return digest.joinToString("") { (it.toInt() and 0xFF).toString(16).padStart(2, '0') }
    }

    /**
     * True when onCreate should handle the current intent: only when it is a real share/deep link
     * and none of the already-handled intents has this fingerprint. A null list means first start.
     */
    fun shouldHandleOnCreate(handled: Collection<String>?, currentFingerprint: String): Boolean =
        currentFingerprint.isNotEmpty() && (handled == null || currentFingerprint !in handled)

    /** Adds a handled fingerprint (if new), keeping the most recent [REMEMBER] entries. */
    fun remember(handled: MutableList<String>, currentFingerprint: String): MutableList<String> {
        if (currentFingerprint.isNotEmpty() && currentFingerprint !in handled) {
            handled.add(currentFingerprint)
            while (handled.size > REMEMBER) handled.removeAt(0)
        }
        return handled
    }
}
