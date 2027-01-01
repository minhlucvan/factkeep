package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.StateJson
import uniffi.factkeep_mobile_uniffi.FkException
import uniffi.factkeep_mobile_uniffi.LiveApp
import uniffi.factkeep_mobile_uniffi.UiListener

/** A typed connect failure from the live core (FkException.Live), decoded for the UI. */
class LiveConnectError(
    val kind: String,
    val code: String?,
    val detail: String,
    val retryable: Boolean,
) : Exception(detail)

/**
 * The live, server-backed core: a thin wrapper over the UniFFI-generated LiveApp from
 * mobile/uniffi. One LiveApp is one signed-in workspace; its key stays inside the Rust object and is
 * never in AppState, a log, or this class's fields.
 *
 * Nothing here mirrors the state machine: every AppState comes from Rust, and the live state JSON
 * carries the same AppState shape plus a connection object. After construction, server failures
 * are data (connection.status / connection.error), not exceptions; only a poisoned lock throws.
 */
class LiveEngine {
    val engineName: String = "Rust core (UniFFI) · Live server"

    private var app: LiveApp? = null

    /** Strong reference to the generated callback object so it is not collected while installed. */
    private var listenerRef: UiListener? = null

    /**
     * Build a LiveApp for address and key; the constructor loads the workspace once. A bad
     * address, a wrong key (signedOut) or an unreachable server is a LiveConnectError with the
     * kind/code/detail/retryable the core produced. offsetMinutes is the device's UTC offset.
     */
    fun connect(address: String, key: String, offsetMinutes: Int): AppState {
        close()
        val created = try {
            LiveApp(address.trim(), key, offsetMinutes)
        } catch (error: FkException.Live) {
            throw LiveConnectError(error.kind, error.code, error.detail, error.retryable)
        } catch (error: FkException) {
            throw LiveConnectError("invalid", null, error.message ?: "The live core refused the address or key.", false)
        } catch (error: RuntimeException) {
            throw LiveConnectError("invalid", null, error.message ?: "The live core could not start.", false)
        }
        app = created
        // A listener installed before connect (ui_tree flag) is attached as soon as the LiveApp exists.
        listenerRef?.let { created.setListener(it) }
        return StateJson.parseAppState(created.stateJson())
    }

    /** Ask the server again; a failed refresh returns state with connection.status and last data. */
    fun refresh(): AppState {
        val live = app ?: throw IllegalStateException("The live core is not connected.")
        return StateJson.parseAppState(live.refresh())
    }

    /** Dispatch one shared/live event JSON (the 12 contract events plus refresh and refuse+reason). */
    fun dispatch(eventJson: String): AppState {
        val live = app ?: throw IllegalStateException("The live core is not connected.")
        return StateJson.parseAppState(live.dispatch(eventJson))
    }

    /** Typed live refusal path; dispatch also accepts the same refusal as event JSON. */
    fun refuseWithReason(id: String, reason: String): AppState {
        val live = app ?: throw IllegalStateException("The live core is not connected.")
        return StateJson.parseAppState(live.refuseWithReason(id, reason))
    }

    fun state(): AppState? = app?.let { StateJson.parseAppState(it.stateJson()) }

    /** The current state JSON read fresh from the app (listener wake re-read). */
    fun stateJson(): AppState? = state()

    /** The core's UiTree JSON for the current screen ("{}" context); null when not connected. */
    fun uiJson(contextJson: String = "{}"): String? = app?.uiJson(contextJson)

    /** Install (or clear) the generated UiListener; the app keeps the callback object alive. */
    fun setUiListener(listener: ((Long) -> Unit)?) {
        listenerRef = listener?.let { cb ->
            object : UiListener {
                override fun onUiChanged(revision: ULong) {
                    cb(revision.toLong())
                }
            }
        }
        app?.setListener(listenerRef)
    }

    /** Current UiTree revision (0 when not connected). */
    fun revision(): Long = app?.revision()?.toLong() ?: 0L

    /** Start a reload on the LiveApp worker; the listener wakes when the tree changes. */
    fun refreshAsync() {
        app?.refreshAsync()
    }

    fun close() {
        val current = app
        app = null
        current?.let { live ->
            runCatching { live.setListener(null) }
            live.close()
        }
    }
}
