package dev.factkeep.mobile.mvp.state

/**
 * Pure gate for the live engine's one-call-at-a-time rule and stale-result rejection.
 *
 * begin() returns a token only when no live call is in flight, so a double tap cannot start a second
 * request (the UI also disables the controls). invalidate() advances the epoch — Disconnect / process
 * clear calls it — so a result that arrives after the engine was closed is not current and must be
 * ignored. finish(token) clears the in-flight flag only when the token is still current.
 *
 * Not thread-safe by design: the ViewModel calls it on the main thread; the blocking JNA call itself
 * runs on Dispatchers.IO.
 */
class LiveCallGate {
    private var epoch: Long = 0L
    private var inFlight: Boolean = false

    /** Start one call and return its token, or null when another live call is already in flight. */
    fun begin(): Long? {
        if (inFlight) return null
        inFlight = true
        return epoch
    }

    /** True while a live call is in flight (mirrors AppUiState.Content.busy). */
    val isInFlight: Boolean get() = inFlight

    fun isCurrent(token: Long): Boolean = token == epoch

    /** Mark the call done. Returns false when the token went stale (a disconnect happened meanwhile). */
    fun finish(token: Long): Boolean {
        if (token != epoch) return false
        inFlight = false
        return true
    }

    /** Disconnect / clear: cancel the epoch so late results are ignored and the next call can begin. */
    fun invalidate() {
        epoch += 1
        inFlight = false
    }
}
