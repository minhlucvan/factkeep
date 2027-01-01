package dev.factkeep.mobile.mvp.web

import kotlin.math.roundToInt

/**
 * Round 27 (200% web text): Android WebView ignores the system font_scale by default (it only
 * scales the native Compose UI), so the shell maps the system font scale onto WebView.textZoom.
 * 1.0 -> 100 (default), 2.0 -> 200; clamped to 50..200 so an extreme or odd setting cannot make
 * the web app unreadable. Pure so it is JVM-testable; WebAppScreen applies it on creation and on
 * every configuration change.
 */
object WebTextZoom {
    const val MIN = 50
    const val MAX = 200
    const val DEFAULT = 100

    /** WebView textZoom percent for a system font scale (e.g. 1.0 -> 100, 2.0 -> 200). */
    fun zoomFor(fontScale: Float): Int {
        if (fontScale.isNaN() || fontScale <= 0f) return DEFAULT
        return (fontScale * 100f).roundToInt().coerceIn(MIN, MAX)
    }
}
