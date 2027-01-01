package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.AppState

/**
 * The one boundary the UI depends on. It mirrors the Rust C ABI in
 * mobile/core/include/factkeep_mobile.h (`fk_app_init`, `fk_app_dispatch`, `fk_app_state`),
 * with the returned JSON already decoded into [AppState].
 *
 * Active implementation: [RustCore], the real shared core (mobile/core) through the
 * UniFFI-generated Kotlin bindings and the native library packaged from scripts/build-rust.sh.
 * There is no Kotlin mirror of the state machine.
 */
interface FactkeepCore {
    /** Shown in Settings > About so the demo never pretends to be a live server. */
    val engineName: String

    /** Initialise from the fixture JSON (the Rust core's `fk_app_init`). */
    fun init(fixtureJson: String): AppState

    /** Dispatch one contract event JSON; returns the state after the event (`fk_app_dispatch`). */
    fun dispatch(eventJson: String): AppState

    /** Current state, or null before init (`fk_app_state`). */
    fun state(): AppState?

    /**
     * The core's UiTree JSON for the current screen (contextJson "{}"); null when the core does not
     * expose a tree. Additive phase-2 FFI: screens that are not migrated answer with the legacy
     * marker, which the decoder treats as "fall back to the legacy screen".
     */
    fun uiJson(contextJson: String = "{}"): String? = null

    /** Install (or clear) the UiTree change listener; the callback carries the new core revision. */
    fun setUiListener(listener: ((Long) -> Unit)?) {}

    /** Current UiTree revision (0 when the core does not expose one). */
    fun revision(): Long = 0L

    /** Ask the core to reload: AppHandle is a no-op, LiveApp runs a worker and wakes the listener. */
    fun refreshAsync() {}

    /** Release any native resources. */
    fun close() {}
}

/**
 * Chooses the engine. The app runs [RustCore] (shared Rust core over UniFFI); nothing else in the
 * UI depends on the concrete implementation.
 */
object FactkeepCoreFactory {
    fun create(): FactkeepCore = RustCore()
}
