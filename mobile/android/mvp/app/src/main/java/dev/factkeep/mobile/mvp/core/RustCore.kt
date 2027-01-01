package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.StateJson
import uniffi.factkeep_mobile_uniffi.AppHandle
import uniffi.factkeep_mobile_uniffi.FkException
import uniffi.factkeep_mobile_uniffi.UiListener

/**
 * The real shared core: `mobile/core` through the UniFFI-generated Kotlin bindings.
 *
 * The native libraries (`libfactkeep_mobile_uniffi.so` per ABI) are built from `mobile/uniffi`
 * by `scripts/build-rust.sh` and packaged from `app/target/jniLibs`. `AppHandle` is an opaque
 * Rust object behind a mutex: this class holds one per session, dispatches the same 12 contract
 * events JSON as the fixture, and decodes the returned state JSON. No state machine lives in Kotlin.
 *
 * If the native library is missing or the Rust core refuses the fixture, the view model turns the
 * `IllegalStateException` into the blocking startup error screen; the app never falls back to a
 * Kotlin mirror of the core.
 */
class RustCore : FactkeepCore {
    override val engineName: String = "Rust core (UniFFI)"

    private var handle: AppHandle? = null

    /** Strong reference to the generated callback object so it is not collected while installed. */
    private var listenerRef: UiListener? = null

    override fun init(fixtureJson: String): AppState {
        close()
        val app = try {
            AppHandle(fixtureJson)
        } catch (error: FkException) {
            throw IllegalStateException(error.message ?: "The Rust core refused the fixture.")
        }
        handle = app
        // A listener installed before init (ui_tree flag) is attached as soon as the handle exists.
        listenerRef?.let { app.setListener(it) }
        return StateJson.parseAppState(app.stateJson())
    }

    override fun dispatch(eventJson: String): AppState {
        val app = handle ?: throw IllegalStateException("The Rust core is not initialised.")
        // A malformed or unknown event is refused by the generated layer before Rust runs; the
        // view model shows that as the host error instead of leaving an impossible state on screen.
        return StateJson.parseAppState(app.dispatch(eventJson))
    }

    override fun state(): AppState? = handle?.let { StateJson.parseAppState(it.stateJson()) }

    override fun uiJson(contextJson: String): String? = handle?.uiJson(contextJson)

    override fun setUiListener(listener: ((Long) -> Unit)?) {
        listenerRef = listener?.let { cb ->
            object : UiListener {
                override fun onUiChanged(revision: ULong) {
                    cb(revision.toLong())
                }
            }
        }
        handle?.setListener(listenerRef)
    }

    override fun revision(): Long = handle?.revision()?.toLong() ?: 0L

    override fun refreshAsync() {
        handle?.refreshAsync()
    }

    override fun close() {
        handle?.let { app ->
            app.setListener(null)
            app.close()
        }
        handle = null
    }
}
