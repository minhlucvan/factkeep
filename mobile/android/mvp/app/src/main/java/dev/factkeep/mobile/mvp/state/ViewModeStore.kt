package dev.factkeep.mobile.mvp.state

import android.content.Context

/**
 * Which UI a live workspace opens in: the web app inside the WebView shell (default) or the
 * existing native Compose screens (kept reachable through the shell menu). Persisted in its own
 * SharedPreferences. Fixture mode is always native regardless of this choice.
 */
enum class ViewMode { Web, Native }

class ViewModeStore(context: Context) {
    private val prefs = context.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** Default for live is the web app; fixture mode never consults this. */
    fun load(): ViewMode = if (prefs.getString(KEY_MODE, "web") == "native") ViewMode.Native else ViewMode.Web

    fun save(mode: ViewMode) {
        prefs.edit().putString(KEY_MODE, if (mode == ViewMode.Native) "native" else "web").apply()
    }

    /**
     * The last web-app origin a page was actually loaded from (cookie-only sessions, e.g. a sign-in
     * made inside the WebView's own form, have no Keystore key). Null after sign-out/disconnect, so
     * the next launch is the native fixture again.
     */
    fun loadLastOrigin(): String? = prefs.getString(KEY_ORIGIN, null)?.trim()?.takeIf { it.isNotEmpty() }

    fun saveLastOrigin(origin: String?) {
        prefs.edit().apply {
            if (origin.isNullOrBlank()) remove(KEY_ORIGIN) else putString(KEY_ORIGIN, origin)
        }.apply()
    }

    private companion object {
        const val PREFS = "factkeep.view"
        const val KEY_MODE = "mode"
        const val KEY_ORIGIN = "last_origin"
    }
}
