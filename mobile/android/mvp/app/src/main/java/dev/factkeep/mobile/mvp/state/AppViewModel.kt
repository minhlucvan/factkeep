package dev.factkeep.mobile.mvp.state

import android.app.Application
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.factkeep.mobile.mvp.BuildConfig
import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.core.FactkeepCore
import dev.factkeep.mobile.mvp.core.FactkeepCoreFactory
import dev.factkeep.mobile.mvp.core.LiveConnectError
import dev.factkeep.mobile.mvp.core.LiveEngine
import dev.factkeep.mobile.mvp.model.AppState
import dev.factkeep.mobile.mvp.model.Connection
import dev.factkeep.mobile.mvp.model.ConnectionError
import dev.factkeep.mobile.mvp.ui.tree.UiAction
import dev.factkeep.mobile.mvp.ui.tree.UiTreeJson
import dev.factkeep.mobile.mvp.ui.tree.UiTreeSnapshot
import dev.factkeep.mobile.mvp.web.DeepLink
import dev.factkeep.mobile.mvp.web.SessionReauthGuard
import dev.factkeep.mobile.mvp.web.SignInFallback
import dev.factkeep.mobile.mvp.web.WebSession
import dev.factkeep.mobile.mvp.web.WebShare
import dev.factkeep.mobile.mvp.web.WebSignIn
import dev.factkeep.mobile.mvp.web.WebSignInResult
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.util.TimeZone

/** Text held by the Capture tab. It survives tab switches and clears after a successful save or Reset demo. */
data class CaptureDraft(val title: String = "", val body: String = "")

/**
 * Default live-server address. Debug builds keep the loopback lab default (adb reverse tcp:4670
 * tcp:4670, loopback only); release builds start empty so the Connect form requires an explicit
 * https:// address (round 26, M-01). Kept as a raw-string line so the repo's URL scan sees the
 * complete loopback literal and nothing else (no remote URL exists anywhere in the app).
 */
val DEFAULT_LIVE_ADDRESS: String = if (BuildConfig.DEBUG) {
    """
    http://127.0.0.1:4670
    """.trimIndent()
} else {
    ""
}

/**
 * The Settings > Live server form. The key is held only while it is being typed, cleared when a
 * connect attempt starts, and never copied into AppState, a log or a screenshot. connecting is true
 * while the off-main LiveApp constructor runs (Connect shows "Connecting..." and is disabled).
 */
data class ConnectForm(
    val address: String = DEFAULT_LIVE_ADDRESS,
    val key: String = "",
    val error: ConnectionError? = null,
    val connecting: Boolean = false,
    /** Address the saved on-device sign-in belongs to; null when there is none. */
    val savedFor: String? = null,
    /** Soft message shown when a saved key was cleared (e.g. it ended); null otherwise. */
    val notice: String? = null,
) {
    /** True when the key field may stay empty: a saved key exists for this same address. */
    val hasSavedKey: Boolean get() = savedFor != null && address.trim() == savedFor
    /**
     * Address policy (round 26, M-01): HTTPS always; plain http only on loopback and only in a
     * debug build. Release builds accept https:// addresses only (the release network security
     * config also forbids cleartext at the platform level).
     */
    val addressAllowed: Boolean get() = WebSignIn.allowedAddress(address, allowCleartextLoopback = BuildConfig.DEBUG)
    val canConnect: Boolean get() = address.isNotBlank() && addressAllowed && (key.isNotBlank() || hasSavedKey) && !connecting
}

/** Soft notice shown when a saved key was cleared because the server rejected it or it ended. */
const val SAVED_KEY_ENDED_NOTICE: String = "Your saved key has ended. Sign in again."

sealed interface AppUiState {
    /** Reserved for an async transport; the fixture path is synchronous and never leaves this on screen. */
    data object Loading : AppUiState

    /**
     * state is either fixture state (connection == null) or live state (connection != null). live is
     * true while the LiveApp engine is connected; busy is true while one live call is in flight on
     * Dispatchers.IO (the UI disables actions so nothing double-sends). The key is never held here.
     */
    data class Content(
        val state: AppState,
        val capture: CaptureDraft = CaptureDraft(),
        val connect: ConnectForm = ConnectForm(),
        val live: Boolean = false,
        val busy: Boolean = false,
        /**
         * UiTree for the current screen when the debug ui_tree flag is on; null otherwise (or when
         * the core answers with the legacy marker / a failed read). Read from the same core as state
         * and refreshed on listener wake, so state and tree stay consistent.
         */
        val tree: UiTreeSnapshot? = null,
    ) : AppUiState

    /**
     * Web-app mode (round 21): the live workspace is shown by the current web app inside a WebView.
     * origin is the server origin; url is the absolute URL the WebView loads (/today after a native
     * sign-in, / for the server's own sign-in page); url == null with signingIn is the native loading
     * state; url == null with error is the native error state with Retry. generation identifies the
     * session so a retry or another server always starts a fresh host.
     */
    data class Web(
        val origin: String,
        val url: String? = null,
        val error: String? = null,
        val signingIn: Boolean = false,
        val generation: Long = 0L,
    ) : AppUiState

    /** Host-level blocking error: the fixture could not be read or an engine failed unexpectedly. */
    data class Error(val message: String) : AppUiState
}

/**
 * Holds the engines and exposes one immutable UI state. Fixture mode (the default) uses the shared
 * Rust core through AppHandle synchronously. Live mode uses the same Rust crate's LiveApp through
 * [LiveEngine]: every live call runs on Dispatchers.IO (viewModelScope), one at a time, guarded by
 * [LiveCallGate]; results are applied on the main dispatcher. Navigation, counts, connection status
 * and toasts always come from the Rust state JSON; this class only owns the Capture draft, the
 * connect form, the in-flight flag and the engine switch.
 *
 * While a live call is in flight, further live events are ignored (the gate refuses a second call and
 * the UI disables the action buttons); Disconnect is always allowed: it invalidates the gate, cancels
 * the job and closes the LiveApp, so a late result is discarded. Fixture events stay synchronous so
 * the instrumented UI tests remain deterministic.
 */
class AppViewModel(application: Application) : AndroidViewModel(application) {

    private val fixtureCore: FactkeepCore = FactkeepCoreFactory.create()
    private val liveCore = LiveEngine()
    private val liveGate = LiveCallGate()
    private var liveJob: Job? = null
    private val signInStore = SignInStore(application)
    private var savedSignIn: SavedSignIn? = null

    // Web-app mode (round 21): the live workspace opens in the web app inside the WebView shell by
    // default; the native screens stay reachable and the choice is persisted (ViewModeStore).
    private val viewModeStore = ViewModeStore(application)
    private var viewMode: ViewMode = ViewMode.Web
    private var webSignInJob: Job? = null
    private var webGeneration: Long = 0L
    private var webOrigin: String? = null
    /** Held in memory only while a native web sign-in can be retried; never logged or persisted here. */
    private var webSessionKey: String? = null
    private var webSessionAddress: String? = null
    private var webRetrySave: Boolean = false
    /** Round 22: a factkeep:// path waiting for the next successful web sign-in (native or in-page). */
    private var pendingDeepLink: String? = null
    /** Round 22: at most one automatic re-sign-in per navigation/epoch when a session expires. */
    private val reauthGuard = SessionReauthGuard()
    /** True while the WebView shows the server's sign-in page (probed), so deep links wait for it. */
    private var webAtSignInPage = false
    /** Round 23: the pending path is a shared text capture (changes the Connect notice wording). */
    private var pendingIsShare = false

    private val _uiState = MutableStateFlow<AppUiState>(AppUiState.Loading)
    val uiState: StateFlow<AppUiState> = _uiState.asStateFlow()

    val engineName: String
        get() = if ((_uiState.value as? AppUiState.Content)?.live == true) liveCore.engineName else fixtureCore.engineName

    init {
        viewMode = viewModeStore.load()
        // Auto sign-in when this device already has a saved sign-in (Android Keystore, see SignInStore).
        // Web app (default): native POST /sign-in -> cookie -> load the web app. Native screens: the
        // existing LiveApp auto sign-in. No saved sign-in: fixture mode, always native.
        val loaded = signInStore.load()
        // Round 26 (M-01): a saved sign-in for an address this build does not allow (e.g. a plain
        // http loopback address saved by a debug build) is not used; forget it instead.
        val saved = loaded?.takeIf { WebSignIn.allowedAddress(it.address, allowCleartextLoopback = BuildConfig.DEBUG) }
        if (loaded != null && saved == null) signInStore.clear()
        savedSignIn = saved
        if (saved != null) {
            if (viewMode == ViewMode.Web) {
                launchWebSignIn(
                    address = saved.address,
                    origin = WebSignIn.originOf(saved.address),
                    key = saved.key,
                    saveOnSuccess = false,
                    clearSavedOnAuthFailure = true,
                    holdKey = false,
                )
            } else {
                autoConnect(saved)
            }
        } else {
            // No saved key. If a web session was used before (e.g. a sign-in inside the WebView's own
            // form, which stores no Keystore key), reopen the web app at that origin; the server shows
            // its own sign-in page when the session cookie has ended. Otherwise the native fixture.
            val lastOrigin = if (viewMode == ViewMode.Web) viewModeStore.loadLastOrigin() else null
            if (lastOrigin != null) {
                webOrigin = lastOrigin
                webGeneration += 1
                _uiState.value = AppUiState.Web(origin = lastOrigin, url = lastOrigin + "/today", generation = webGeneration)
            } else {
                start()
            }
        }
    }

    // ------------------------------------------------------------------ deep links + session expiry (round 22)

    /**
     * Entry for a factkeep:// deep link (cold or warm). Only same-origin relative paths ever come
     * out of DeepLink.pathOf; the path is held as pending until the web app is shown, then applied.
     */
    fun openDeepLink(raw: String?) {
        if (raw.isNullOrBlank()) return
        val path = DeepLink.pathOf(raw)
        if (path == null) {
            Log.i(TAG_WEB, "deep link ignored (not a factkeep:// link or rejected as unsafe)")
            return
        }
        pendingIsShare = false
        pendingDeepLink = path
        Log.i(TAG_WEB, "deep link: " + WebShare.redact(path))
        routeDeepLink()
    }

    /**
     * Round 23: an Android share (ACTION_SEND text/plain). The shared text becomes the web app's
     * capture path /new?text=<encoded> (WebShare.pathFor; blank ignored) and then follows exactly
     * the deep-link route: signed-in web mode loads it immediately (generation-aware, so a share
     * while already on a web page navigates to the capture route); cold start, native mode, a
     * signed-out state or the fixture hold it as pending and apply it after the next successful
     * sign-in / connect / native-to-web switch. The shared text is never logged.
     */
    fun shareText(text: String?) {
        val path = WebShare.pathFor(text)
        if (path == null) {
            Log.i(TAG_WEB, "share ignored (blank text)")
            return
        }
        pendingIsShare = true
        pendingDeepLink = path
        Log.i(TAG_WEB, "share: pending capture (" + text.orEmpty().trim().length.coerceAtMost(WebShare.MAX_TEXT_CHARS) + " chars)")
        routeDeepLink()
    }

    /**
     * Applies the pending deep link when the shell can: a signed-in web app loads {origin}{path}
     * immediately; a stored sign-in switches to web mode and signs in (path applied on success);
     * fixture / signed-out / no key keeps the path and opens the Connect form (applied after the
     * next native connect or in-page sign-in).
     */
    private fun routeDeepLink() {
        val path = pendingDeepLink ?: return
        val what = if (pendingIsShare) "share" else "deep link"
        when (val state = _uiState.value) {
            is AppUiState.Web -> {
                if (state.signingIn || state.error != null || state.url == null) return
                // The stored URL can still be the sign-in page after an in-page sign-in; the probe
                // callback is the source of truth for whether the web app (not sign-in) is showing.
                if (webAtSignInPage) return // wait for native or in-page sign-in
                pendingDeepLink = null
                pendingIsShare = false
                webGeneration += 1
                _uiState.value = state.copy(url = state.origin + path, generation = webGeneration)
                Log.i(TAG_WEB, what + ": loading " + WebShare.redact(state.origin + path))
            }
            is AppUiState.Content -> {
                val saved = savedSignIn
                if (saved != null) {
                    // native screens (or a fixture screen with a stored key): switch to web and load
                    liveGate.invalidate()
                    liveJob?.cancel()
                    liveJob = null
                    liveCore.close()
                    viewMode = ViewMode.Web
                    viewModeStore.save(ViewMode.Web)
                    launchWebSignIn(
                        address = saved.address,
                        origin = WebSignIn.originOf(saved.address),
                        key = saved.key,
                        saveOnSuccess = false,
                        clearSavedOnAuthFailure = true,
                        holdKey = false,
                    )
                } else {
                    // fixture / signed out / no key: keep the pending path, open the Connect form.
                    val address = state.connect.address.takeIf { it.isNotBlank() }
                        ?: state.state.connection?.address?.takeIf { it.isNotBlank() }
                        ?: DEFAULT_LIVE_ADDRESS
                    viewMode = ViewMode.Web
                    viewModeStore.save(ViewMode.Web)
                    _uiState.value = try {
                        withTree(AppUiState.Content(
                            state = fixtureOnSettings(),
                            connect = ConnectForm(
                                address = address,
                                notice = if (pendingIsShare) "Sign in to capture what you shared." else "Sign in to open the link.",
                            ),
                            live = false,
                        ))
                    } catch (error: Throwable) {
                        AppUiState.Error(error.message ?: "The fixture didn't load.")
                    }
                    Log.i(TAG_WEB, what + " pending until sign-in: " + WebShare.redact(path))
                }
            }
            else -> Unit
        }
    }

    /**
     * Called when the WebView has loaded a same-origin APP page (not the server's sign-in page):
     * remember the origin, persist cookies, and apply a pending deep link once the web app is up.
     */
    fun onWebPageSeen(origin: String, url: String) {
        val path = DeepLink.relativePathOf(origin, url)
        webAtSignInPage = false
        webOrigin = origin
        if (viewMode == ViewMode.Web) viewModeStore.saveLastOrigin(origin)
        WebSession.flushCookies()
        reauthGuard.onAppPage()
        val pending = pendingDeepLink
        if (pending != null && !DeepLink.isSignInPath(path)) {
            val what = if (pendingIsShare) "share" else "deep link"
            pendingDeepLink = null
            pendingIsShare = false
            webGeneration += 1
            val web = _uiState.value as? AppUiState.Web
            _uiState.value = if (web != null && web.origin == origin) {
                web.copy(url = origin + pending, generation = webGeneration)
            } else {
                AppUiState.Web(origin = origin, url = origin + pending, generation = webGeneration)
            }
            Log.i(TAG_WEB, what + ": applying pending " + WebShare.redact(pending) + " after sign-in")
        }
    }

    /**
     * Round 23: the WebView reports the URL it actually ended up at (on page finish and when the
     * host is recreated, e.g. rotation). Keeping state.url in step means a recreated WebView reloads
     * the page that is open — a share capture ends on /pages/<key>, so rotation reloads that page
     * instead of replaying /new?text=… and creating a second page. Same-origin only; a plain URL
     * observation never bumps generation, so nothing reloads because of it.
     */
    fun onWebLocation(url: String?) {
        if (url == null) return
        val web = _uiState.value as? AppUiState.Web ?: return
        if (DeepLink.relativePathOf(web.origin, url) == null) return
        webOrigin = web.origin
        if (web.url != url) _uiState.value = web.copy(url = url)
    }

    /**
     * Round 22 session expiry: the server keeps sessions in memory, so a server restart makes the
     * WebView receive the sign-in page (at the same URL, e.g. /today or /pages/notes/chioggia) even
     * though the session looked valid. When a Keystore key is stored the shell re-signs in natively
     * ONCE for this navigation, installs the fresh cookie and reloads the intended path. With no
     * stored key (cookie-only session) or after a failed attempt the server's sign-in page stays so
     * the user can sign in there; the guard prevents loops and the intended path is never lost.
     */
    fun onSignInPageSeen(origin: String, url: String) {
        val path = DeepLink.relativePathOf(origin, url) ?: return
        webAtSignInPage = true
        val saved = savedSignIn
        // An attempt is already running: its result decides (SignedIn reloads; a failure falls back).
        if (saved != null && reauthGuard.inFlight) return
        if (!reauthGuard.onSignInPage(path, saved != null)) {
            // Round 27 (M-02): the shell never leaves the server's sign-in page (no in-page key entry)
            // in the WebView; switch to the native Connect form with a notice instead.
            val why = SignInFallback.whyForSignInPage(saved != null)
            Log.i(
                TAG_WEB,
                "session expired: sign-in page at " + WebShare.redact(path) + "; " +
                    (if (saved != null) "stored key not retried" else "no stored key") +
                    " -- opening native Connect (no in-page sign-in)",
            )
            showConnectFallback(origin = origin, address = saved?.address ?: origin, notice = SignInFallback.notice(why), pendingPath = path)
            return
        }
        if (saved == null) return
        reauthGuard.started()
        Log.i(TAG_WEB, "session expired: sign-in page at " + WebShare.redact(path) + "; re-signing in once")
        viewModelScope.launch {
            val result = withContext(Dispatchers.IO) { WebSignIn.post(origin, saved.key) }
            if (savedSignIn?.key != saved.key) {
                reauthGuard.finished(false, path)
                return@launch
            }
            when (result.outcome) {
                WebSignInResult.Kind.SignedIn -> {
                    WebSession.installCookie(origin, result.cookieHeader)
                    reauthGuard.finished(true, path)
                    val pending = pendingDeepLink
                    val target = if (pending != null) {
                        pendingDeepLink = null
                        pendingIsShare = false
                        origin + pending
                    } else {
                        url
                    }
                    webGeneration += 1
                    val web = _uiState.value as? AppUiState.Web
                    _uiState.value = if (web != null && web.origin == origin) {
                        web.copy(url = target, error = null, signingIn = false, generation = webGeneration)
                    } else {
                        AppUiState.Web(origin = origin, url = target, generation = webGeneration)
                    }
                    Log.i(TAG_WEB, "session re-auth ok; reloading " + WebShare.redact(target))
                }
                WebSignInResult.Kind.AuthFailed -> {
                    // Round 27 (M-02): a refused stored key is forgotten and the native Connect form
                    // opens (no in-page key entry); the pending deep link/share stays and is applied
                    // after the next successful Connect.
                    signInStore.clear()
                    savedSignIn = null
                    reauthGuard.finished(false, path)
                    Log.i(TAG_WEB, "session re-auth refused (key not accepted); opening native Connect (no in-page sign-in)")
                    showConnectFallback(origin = origin, address = saved.address, notice = SignInFallback.notice(SignInFallback.Why.STORED_KEY_REFUSED), pendingPath = path)
                }
                WebSignInResult.Kind.Unreachable, WebSignInResult.Kind.ServerError -> {
                    reauthGuard.finished(false, path)
                    Log.w(TAG_WEB, "session re-auth failed (" + result.outcome + "); opening native Connect (no in-page sign-in)")
                    showConnectFallback(origin = origin, address = saved.address, notice = SignInFallback.notice(SignInFallback.Why.UNREACHABLE), pendingPath = path)
                }
            }
        }
    }

    /**
     * Round 27 (M-02): leave the web screen for the native Connect form without ever showing the
     * server's sign-in page. Cookies are cleared (no stale session), the re-auth guard reset, the
     * pending deep link/share kept for the next successful Connect. A still-valid stored key for the
     * same address can be reused from the form (savedFor); after a refused key it is already gone.
     */
    private fun showConnectFallback(origin: String, address: String, notice: String, pendingPath: String? = null) {
        reauthGuard.reset()
        webAtSignInPage = false
        WebSession.clearCookies()
        // Keep the intended page for the next successful Connect: a deep link load consumed the
        // pending path before the server answered with its sign-in page, so put it back here.
        if (pendingPath != null && pendingDeepLink == null && !DeepLink.isSignInPath(pendingPath)) {
            pendingDeepLink = pendingPath
            pendingIsShare = false
        }
        webGeneration += 1
        viewMode = ViewMode.Web
        viewModeStore.save(ViewMode.Web)
        val saved = savedSignIn
        val cleanAddress = address.takeIf { WebSignIn.allowedAddress(it, allowCleartextLoopback = BuildConfig.DEBUG) }
            ?: origin.takeIf { WebSignIn.allowedAddress(it, allowCleartextLoopback = BuildConfig.DEBUG) }
            ?: ""
        // With no stored key the remembered origin is forgotten too, so a relaunch does not reopen a
        // sign-in page; with a stored key it stays for the next auto sign-in attempt.
        viewModeStore.saveLastOrigin(if (saved != null) origin else null)
        _uiState.value = try {
            withTree(AppUiState.Content(
                state = fixtureOnSettings(),
                connect = ConnectForm(
                    address = cleanAddress,
                    notice = notice,
                    savedFor = saved?.address?.takeIf { it == cleanAddress },
                ),
                live = false,
            ))
        } catch (error: Throwable) {
            AppUiState.Error(error.message ?: "The fixture didn't load.")
        }
    }

    private fun fixtureJson(): String = getApplication<Application>().assets.open(FIXTURE_ASSET)
        .bufferedReader(Charsets.UTF_8).use { it.readText() }

    /** Loads the bundled fixture once and starts the fixture core. Fixture mode is the default. */
    private fun start() {
        _uiState.value = AppUiState.Loading
        _uiState.value = try {
            withTree(AppUiState.Content(state = fixtureCore.init(fixtureJson())))
        } catch (error: Throwable) {
            AppUiState.Error(error.message ?: "The fixture didn't load.")
        }
    }

    /** Re-read the bundled fixture after a host-level error. */
    fun retry() = start()

    // ------------------------------------------------------------------ web-app mode (round 21)

    /**
     * Launch a native POST /sign-in off the main thread, then either install the returned session
     * cookie and open the web app at the server's Location, show the server's own sign-in page
     * (auth failure), or show the native error state with Retry (unreachable / server error). The
     * key stays in memory only for a retryable manual attempt ([holdKey]); it is never logged.
     */
    private fun launchWebSignIn(
        address: String,
        origin: String,
        key: String,
        saveOnSuccess: Boolean,
        clearSavedOnAuthFailure: Boolean,
        holdKey: Boolean,
    ) {
        webSignInJob?.cancel()
        reauthGuard.reset()
        webAtSignInPage = false
        webGeneration += 1
        val generation = webGeneration
        webOrigin = origin
        viewMode = ViewMode.Web
        viewModeStore.save(ViewMode.Web)
        _uiState.value = AppUiState.Web(origin = origin, url = null, signingIn = true, generation = generation)
        webSignInJob = viewModelScope.launch {
            val result = withContext(Dispatchers.IO) { WebSignIn.post(origin, key) }
            if (webGeneration != generation) return@launch
            when (result.outcome) {
                WebSignInResult.Kind.SignedIn -> {
                    WebSession.installCookie(origin, result.cookieHeader)
                    if (saveOnSuccess) {
                        val savedOk = signInStore.save(address, key)
                        savedSignIn = if (savedOk) SavedSignIn(address, key) else null
                    }
                    webSessionKey = null
                    webSessionAddress = null
                    webRetrySave = false
                    val pending = pendingDeepLink
                    val url = if (pending != null) {
                        pendingDeepLink = null
                        pendingIsShare = false
                        origin + pending
                    } else {
                        WebSignIn.resolveLocation(origin, result.location)
                    }
                    viewModeStore.saveLastOrigin(origin)
                    _uiState.value = AppUiState.Web(origin = origin, url = url, generation = generation)
                    Log.i(TAG_WEB, "web sign-in: signed in, opening " + WebShare.redact(url))
                }
                WebSignInResult.Kind.AuthFailed -> {
                    // Round 27 (M-02): the key is refused (401/403). The shell never shows the server's
                    // sign-in page (no in-page key entry): fall back to the native Connect form with a
                    // notice. A rejected saved key is forgotten (as in native mode); a refused typed key
                    // is not held. Any pending deep link/share stays for the next successful Connect.
                    if (clearSavedOnAuthFailure) {
                        signInStore.clear()
                        savedSignIn = null
                    }
                    webSessionKey = null
                    webSessionAddress = null
                    webRetrySave = false
                    WebSession.clearCookies()
                    reauthGuard.reset()
                    val why = SignInFallback.whyForAuthFailure(clearSavedOnAuthFailure)
                    Log.i(TAG_WEB, "web sign-in: key refused; opening native Connect (no in-page sign-in)")
                    showConnectFallback(origin = origin, address = address, notice = SignInFallback.notice(why))
                }
                WebSignInResult.Kind.Unreachable, WebSignInResult.Kind.ServerError -> {
                    if (holdKey) {
                        webSessionKey = key
                        webSessionAddress = address
                        webRetrySave = saveOnSuccess
                    }
                    _uiState.value = AppUiState.Web(
                        origin = origin,
                        url = null,
                        error = result.detail.ifBlank { "The server didn't answer." },
                        generation = generation,
                    )
                    Log.w(TAG_WEB, "web sign-in failed (" + result.outcome + "): " + result.detail)
                }
            }
        }
    }

    /** Retry the native web sign-in from the native error state (held key, else the saved key). */
    fun retryWeb() {
        val web = _uiState.value as? AppUiState.Web ?: return
        val origin = web.origin
        val heldKey = webSessionKey
        if (heldKey != null) {
            val address = webSessionAddress ?: savedSignIn?.address ?: origin
            launchWebSignIn(
                address = address,
                origin = origin,
                key = heldKey,
                saveOnSuccess = webRetrySave,
                clearSavedOnAuthFailure = true,
                holdKey = true,
            )
            return
        }
        val saved = savedSignIn
        if (saved != null) {
            launchWebSignIn(
                address = saved.address,
                origin = origin,
                key = saved.key,
                saveOnSuccess = false,
                clearSavedOnAuthFailure = true,
                holdKey = false,
            )
        } else {
            webGeneration += 1
            _uiState.value = AppUiState.Web(origin = origin, url = origin + "/", generation = webGeneration)
        }
    }

    /**
     * Open the web app from the native live screens (Settings > Live session > Open web app):
     * close the native live session, sign in to the web app with the saved key (or show the
     * server's sign-in page when no key is stored), and persist web as the preferred view.
     */
    fun openWebApp() {
        val content = _uiState.value as? AppUiState.Content
        val saved = savedSignIn
        val address = saved?.address
            ?: content?.connect?.address?.takeIf { it.isNotBlank() }
            ?: content?.state?.connection?.address?.takeIf { it.isNotBlank() }
            ?: DEFAULT_LIVE_ADDRESS
        val origin = WebSignIn.originOf(address)
        liveGate.invalidate()
        liveJob?.cancel()
        liveJob = null
        liveCore.close()
        if (saved != null) {
            launchWebSignIn(
                address = saved.address,
                origin = origin,
                key = saved.key,
                saveOnSuccess = false,
                clearSavedOnAuthFailure = true,
                holdKey = false,
            )
        } else {
            cancelWebSignIn()
            reauthGuard.reset()
            webAtSignInPage = false
            webGeneration += 1
            webOrigin = origin
            viewMode = ViewMode.Web
            viewModeStore.save(ViewMode.Web)
            viewModeStore.saveLastOrigin(origin)
            _uiState.value = AppUiState.Web(origin = origin, url = origin + "/", generation = webGeneration)
        }
    }

    /**
     * Native screens (shell menu): persist the native view and open the existing native live UI
     * with the saved key (LiveApp auto sign-in). Without a stored key (e.g. a sign-in made inside
     * the WebView's own form) the native Connect form opens with a notice.
     */
    fun openNativeScreens() {
        cancelWebSignIn()
        pendingDeepLink = null
        pendingIsShare = false
        reauthGuard.reset()
        viewMode = ViewMode.Native
        viewModeStore.save(ViewMode.Native)
        val saved = savedSignIn
        if (saved != null) {
            autoConnect(saved)
        } else {
            _uiState.value = try {
                withTree(AppUiState.Content(
                    state = fixtureOnSettings(),
                    connect = ConnectForm(
                        address = webOrigin ?: DEFAULT_LIVE_ADDRESS,
                        notice = "Sign in here to use the native screens.",
                    ),
                    live = false,
                ))
            } catch (error: Throwable) {
                AppUiState.Error(error.message ?: "The fixture didn't load.")
            }
        }
    }

    /**
     * Sign out on this device from the web shell menu: clear the WebView cookies + web storage and
     * the stored key, then show the existing signed-out block (no workspace data; Back to demo).
     */
    fun signOutWeb() {
        val web = _uiState.value as? AppUiState.Web
        val origin = web?.origin ?: webOrigin
            ?: savedSignIn?.let { WebSignIn.originOf(it.address) }
            ?: DEFAULT_LIVE_ADDRESS
        signOutWebSession(origin)
        _uiState.value = try {
            signedOutContent(origin)
        } catch (error: Throwable) {
            AppUiState.Error(error.message ?: "The fixture didn't load.")
        }
    }

    /** Change server (Connect) from the web shell menu: forget the session/key and open the Connect form. */
    fun changeServerFromWeb() {
        val web = _uiState.value as? AppUiState.Web
        val origin = web?.origin ?: webOrigin
            ?: savedSignIn?.let { WebSignIn.originOf(it.address) }
            ?: DEFAULT_LIVE_ADDRESS
        signOutWebSession(origin)
        viewMode = ViewMode.Web
        viewModeStore.save(ViewMode.Web)
        _uiState.value = try {
            withTree(AppUiState.Content(
                state = fixtureOnSettings(),
                connect = ConnectForm(address = origin),
                live = false,
            ))
        } catch (error: Throwable) {
            AppUiState.Error(error.message ?: "The fixture didn't load.")
        }
    }

    /** Shared web-session teardown: cancel pending sign-in, clear cookies/storage/key, close native live. */
    private fun signOutWebSession(origin: String) {
        cancelWebSignIn()
        pendingDeepLink = null
        pendingIsShare = false
        reauthGuard.reset()
        WebSession.clearCookies()
        signInStore.clear()
        savedSignIn = null
        webOrigin = origin
        viewModeStore.saveLastOrigin(null)
        liveGate.invalidate()
        liveJob?.cancel()
        liveJob = null
        liveCore.close()
    }

    private fun cancelWebSignIn() {
        webSignInJob?.cancel()
        webSignInJob = null
        webSessionKey = null
        webSessionAddress = null
        webRetrySave = false
    }

    /** The existing signed-out block (FkLiveBlockScreen) for a web-mode sign-out: no workspace data. */
    private fun signedOutContent(origin: String): AppUiState.Content {
        val fixture = fixtureCore.init(fixtureJson())
        val signedOut = Connection(
            mode = "live",
            status = "signedOut",
            address = origin,
            user = null,
            workspace = null,
            role = null,
            pending = false,
            error = null,
            retryable = false,
            upto = 0L,
            lastSync = null,
        )
        return withTree(AppUiState.Content(
            state = fixture.copy(connection = signedOut),
            connect = ConnectForm(address = origin, key = ""),
            live = false,
        ))
    }

    // ------------------------------------------------------------------ UiTree (debug ui_tree flag)

    private val mainHandler = Handler(Looper.getMainLooper())
    private var uiTreeEnabled = false
    private var wakeJob: Job? = null
    private var wakeAgain = false
    private var treeRefreshPending = false
    private var refreshFallback: Job? = null

    /** Tree revision last reported by the core listener (kept for the walking-skeleton proof log). */
    var lastTreeRevision: Long = 0L
        private set

    /**
     * Enable/disable the phase-2a UiTree walking skeleton (Today + Devices rendered from uiJson).
     * Called by MainActivity before the first frame when the debug-only ui_tree extra is present.
     * With the flag off none of this runs: legacy screens and the 97-entry baseline are unchanged.
     */
    fun prepareUiTree(enabled: Boolean) {
        if (enabled == uiTreeEnabled) {
            if (enabled) syncTreeIntoCurrent()
            return
        }
        uiTreeEnabled = enabled
        if (enabled) {
            fixtureCore.setUiListener(::onCoreUiChanged)
            liveCore.setUiListener(::onCoreUiChanged)
            syncTreeIntoCurrent()
            Log.i(TAG, "ui_tree on: Today + Devices render from uiJson")
        } else {
            fixtureCore.setUiListener(null)
            liveCore.setUiListener(null)
            wakeJob?.cancel()
            refreshFallback?.cancel()
            wakeJob = null
            refreshFallback = null
            treeRefreshPending = false
            val now = _uiState.value
            if (now is AppUiState.Content) _uiState.value = now.copy(tree = null)
        }
    }

    /** Attach the tree for the content's engine when the flag is on; identity when it is off. */
    private fun withTree(content: AppUiState.Content): AppUiState.Content {
        if (!uiTreeEnabled) return content
        return content.copy(tree = readTreeSnapshot(content.live))
    }

    private fun readTreeSnapshot(live: Boolean): UiTreeSnapshot? = try {
        val json = if (live) liveCore.uiJson("{}") else fixtureCore.uiJson("{}")
        val parsed = json?.let { UiTreeJson.parse(it) }
        val revision = if (live) liveCore.revision() else fixtureCore.revision()
        parsed?.let { UiTreeSnapshot(it, revision) }
    } catch (error: Throwable) {
        Log.w(TAG, "uiJson read failed: " + (error.message ?: error.javaClass.simpleName))
        null
    }

    private fun syncTreeIntoCurrent() {
        val now = _uiState.value as? AppUiState.Content ?: return
        _uiState.value = withTree(now)
    }

    /** Core listener callback (any thread): marshal to the main looper; never read or dispatch re-entrantly. */
    private fun onCoreUiChanged(revision: Long) {
        mainHandler.post { onUiRevision(revision) }
    }

    /**
     * Main-thread listener wake: track the revision and re-read stateJson + uiJson off the main
     * thread (coalesced; no dispatch is issued from the callback). The tree-path refresh relies on it.
     */
    private fun onUiRevision(revision: Long) {
        if (!uiTreeEnabled) return
        lastTreeRevision = revision
        Log.i(TAG, "listener onUiChanged revision=" + revision)
        if (wakeJob?.isActive == true) {
            wakeAgain = true
            return
        }
        wakeJob = viewModelScope.launch { wakeAndRead(revision) }
    }

    private suspend fun wakeAndRead(listenerRevision: Long) {
        val before = _uiState.value as? AppUiState.Content ?: return
        val live = before.live
        val read: Triple<AppState?, String?, Long> = try {
            withContext(Dispatchers.IO) {
                if (live) {
                    Triple(liveCore.stateJson(), liveCore.uiJson("{}"), liveCore.revision())
                } else {
                    Triple(fixtureCore.state(), fixtureCore.uiJson("{}"), fixtureCore.revision())
                }
            }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Throwable) {
            Log.w(TAG, "wake re-read failed: " + (error.message ?: error.javaClass.simpleName))
            if (treeRefreshPending) {
                treeRefreshPending = false
                refreshFallback?.cancel()
                val stale = _uiState.value as? AppUiState.Content
                if (stale != null && stale.live == live) _uiState.value = stale.copy(busy = false)
            }
            return
        }
        val now = _uiState.value as? AppUiState.Content ?: return
        if (now.live != live) return
        val next = read.first
        var connect = now.connect
        if (next != null && next.connection?.status == "signedOut" && now.live) {
            val hadSaved = savedSignIn != null
            if (hadSaved) {
                signInStore.clear()
                savedSignIn = null
            }
            connect = now.connect.copy(
                savedFor = null,
                notice = if (hadSaved) SAVED_KEY_ENDED_NOTICE else now.connect.notice,
            )
        }
        val tree = read.second?.let { UiTreeJson.parse(it) }?.let { UiTreeSnapshot(it, read.third) }
        val wasRefresh = treeRefreshPending
        treeRefreshPending = false
        refreshFallback?.cancel()
        refreshFallback = null
        _uiState.value = now.copy(
            state = next ?: now.state,
            tree = if (uiTreeEnabled) tree else null,
            busy = if (wasRefresh) false else now.busy,
            connect = connect,
        )
        Log.i(
            TAG,
            "wake re-read: listenerRevision=" + listenerRevision +
                " revision=" + read.third +
                " screen=" + (next?.screen ?: now.state.screen) +
                " tree=" + (tree?.tree?.screen ?: "none") +
                " refresh=" + wasRefresh,
        )
        if (wakeAgain) {
            wakeAgain = false
            wakeJob = viewModelScope.launch { wakeAndRead(read.third) }
        }
    }

    /**
     * One tree action from the UiTree renderer. Maps the core's action vocabulary onto the existing
     * AppEvent flows (tab, selectDay, openItem, openPage, back, open routes, endKey, signOut,
     * clearToast, reset).
     * Dialog intents (requestEndKey/requestSignOut/requestReset) are handled by the shell host before
     * this method; overlay dialog actions are ignored. refresh uses refreshAsync() and the listener
     * wakes the UI. Unknown actions and missing params are ignored and logged, never dispatched.
     */
    fun onTreeAction(action: UiAction) {
        when (action.id) {
            "refresh" -> onTreeRefresh()
            "tab" -> action.string("tab")?.let { onEvent(AppEvent.Tab(it)) } ?: logBadAction(action)
            "selectDay" -> action.int("index")?.let { onEvent(AppEvent.SelectDay(it)) } ?: logBadAction(action)
            "openItem" -> action.string("id")?.let { onEvent(AppEvent.OpenItem(it)) } ?: logBadAction(action)
            "openPage" -> action.string("id")?.let { onEvent(AppEvent.OpenPage(it)) } ?: logBadAction(action)
            "back" -> onEvent(AppEvent.Back)
            "openDevices" -> onEvent(AppEvent.OpenDevices)
            "openSearch" -> onEvent(AppEvent.OpenSearch)
            "openJournal" -> onEvent(AppEvent.OpenJournal)
            "openGraph" -> onEvent(AppEvent.OpenGraph)
            "openMembers" -> onEvent(AppEvent.OpenMembers)
            "openTrust" -> onEvent(AppEvent.OpenTrust)
            "openTasks" -> onEvent(AppEvent.OpenTasks)
            "openTask" -> action.string("task")?.let { onEvent(AppEvent.OpenTask(it)) } ?: logBadAction(action)
            "endKey" -> action.string("id")?.let { onEvent(AppEvent.EndKey(it)) } ?: logBadAction(action)
            "signOut" -> onEvent(AppEvent.SignOut)
            "clearToast" -> onEvent(AppEvent.ClearToast)
            "reset" -> onEvent(AppEvent.Reset)
            "requestEndKey", "requestSignOut", "requestReset" ->
                Log.i(TAG, "tree dialog intent " + action.id + " (the shell host opens the native dialog)")
            "confirmDialog", "cancelDialog" ->
                Log.i(TAG, "tree overlay dialog action " + action.id + " ignored (overlay is shell-owned)")
            else -> Log.w(TAG, "ignored tree action " + action.id + " params=" + action.params)
        }
    }

    private fun logBadAction(action: UiAction) {
        Log.w(TAG, "ignored tree action with missing params " + action.id + " params=" + action.params)
    }

    /**
     * Tree-path refresh: LiveApp.refreshAsync() runs the reload on the core worker; the UiTree
     * listener then wakes the UI, which re-reads stateJson + uiJson. AppHandle.refreshAsync is a
     * no-op by contract (fixture trees carry no refresh action). A 2 s fallback re-read only fires
     * if no listener wake arrived; it always logs so the listener proof stays visible in logcat.
     */
    private fun onTreeRefresh() {
        val content = _uiState.value as? AppUiState.Content ?: return
        if (!uiTreeEnabled) {
            onEvent(AppEvent.Refresh)
            return
        }
        if (content.busy) return
        if (!content.live) {
            fixtureCore.refreshAsync()
            Log.i(TAG, "tree refresh -> AppHandle.refreshAsync() (no-op)")
            return
        }
        Log.i(TAG, "tree refresh -> refreshAsync()")
        treeRefreshPending = true
        _uiState.value = content.copy(busy = true)
        try {
            liveCore.refreshAsync()
        } catch (error: Throwable) {
            treeRefreshPending = false
            _uiState.value = content
            Log.w(TAG, "refreshAsync failed: " + (error.message ?: error.javaClass.simpleName))
            return
        }
        refreshFallback?.cancel()
        refreshFallback = viewModelScope.launch {
            delay(2000)
            if (treeRefreshPending) {
                Log.w(TAG, "refreshAsync: no listener wake within 2 s; fallback re-read")
                wakeJob = viewModelScope.launch { wakeAndRead(liveCore.revision()) }
            }
        }
    }

    // ------------------------------------------------------------------ saved sign-in / auto sign-in

    /**
     * On app start with a saved sign-in: connect to its address with the stored key before the user
     * types anything (same LiveApp path as Connect, one gate token, no double-connect). The fixture
     * Settings screen shows while it runs. Success goes to the live state (Today); on failure the
     * fixture Settings screen stays with the saved address prefilled and the connect error shown. A
     * rejected key (signedOut / forbidden) is cleared and a notice explains it; any other failure
     * keeps the saved key so Connect can reuse it without retyping.
     */
    private fun autoConnect(saved: SavedSignIn) {
        val token = liveGate.begin() ?: return
        val fixture = try {
            fixtureOnSettings()
        } catch (error: Throwable) {
            liveGate.finish(token)
            _uiState.value = AppUiState.Error(error.message ?: "The fixture didn't load.")
            return
        }
        _uiState.value = AppUiState.Content(
            state = fixture,
            connect = ConnectForm(address = saved.address, key = "", connecting = true, savedFor = saved.address),
            live = false,
            busy = false,
        )
        val offsetMinutes = TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000
        liveJob = viewModelScope.launch {
            val result: Result<AppState> = try {
                Result.success(withContext(Dispatchers.IO) { liveCore.connect(saved.address, saved.key, offsetMinutes) })
            } catch (error: CancellationException) {
                throw error
            } catch (error: LiveConnectError) {
                Result.failure(error)
            } catch (error: Throwable) {
                Result.failure(LiveConnectError("invalid", null, error.message ?: "The live core could not start.", false))
            }
            if (!liveGate.finish(token)) return@launch
            val now = _uiState.value as? AppUiState.Content ?: return@launch
            if (now.live) return@launch
            result.onSuccess { state ->
                val kept = savedSignIn?.address == saved.address
                _uiState.value = withTree(AppUiState.Content(
                    state = state,
                    connect = ConnectForm(address = saved.address, key = "", savedFor = if (kept) saved.address else null),
                    live = true,
                    busy = false,
                ))
            }.onFailure { error ->
                val parsed = connectionError(error)
                val cleared = clearSavedIfRejected(parsed)
                _uiState.value = withTree(now.copy(
                    connect = ConnectForm(
                        address = saved.address,
                        key = "",
                        error = parsed,
                        connecting = false,
                        savedFor = if (cleared) null else saved.address,
                        notice = if (cleared) SAVED_KEY_ENDED_NOTICE else null,
                    ),
                ))
            }
        }
    }

    /** The bundled fixture on the Settings screen (where an auto sign-in failure lands). */
    private fun fixtureOnSettings(): AppState {
        fixtureCore.init(fixtureJson())
        return fixtureCore.dispatch(AppEvent.Tab("settings").toJson())
    }

    private fun connectionError(error: Throwable): ConnectionError {
        val typed = error as? LiveConnectError
        return if (typed != null) {
            ConnectionError(typed.kind, typed.code, typed.detail, typed.retryable)
        } else {
            ConnectionError("invalid", null, error.message ?: "The live core could not start.", false)
        }
    }

    /**
     * A rejected key (signedOut / forbidden) can never work again: clear the saved sign-in and return
     * true so the connect form shows [SAVED_KEY_ENDED_NOTICE]. Retryable/offline/other failures keep it.
     */
    private fun clearSavedIfRejected(error: ConnectionError): Boolean {
        if (error.kind != "signedOut" && error.kind != "forbidden") return false
        val had = savedSignIn != null
        if (had) {
            signInStore.clear()
            savedSignIn = null
        }
        return had
    }

    // ------------------------------------------------------------------ live connection

    fun onConnectAddressChange(value: String) = updateConnect { it.copy(address = value, error = null) }

    fun onConnectKeyChange(value: String) = updateConnect { it.copy(key = value, error = null, notice = null) }

    private fun updateConnect(transform: (ConnectForm) -> ConnectForm) {
        val content = _uiState.value as? AppUiState.Content ?: return
        if (content.live || content.connect.connecting) return
        _uiState.value = content.copy(connect = transform(content.connect))
    }

    /**
     * Connect to a live server on Dispatchers.IO. The form shows Connecting... and is disabled while
     * the LiveApp constructor loads the workspace. On success the app switches to live state and the
     * key is already cleared; a typed refusal (bad address, signedOut, offline, ...) keeps fixture
     * mode on screen and shows kind/code/detail in the form.
     */
    fun connect() {
        val content = _uiState.value as? AppUiState.Content ?: return
        if (content.live || content.connect.connecting) return
        val form = content.connect
        if (!form.canConnect) return
        val address = form.address.trim()
        // A typed key wins; an empty key field reuses the saved key only for the saved address.
        val key = form.key.ifBlank { savedSignIn?.takeIf { it.address == address }?.key.orEmpty() }
        if (key.isBlank()) return
        if (viewMode == ViewMode.Web) {
            // Web app (default): the Connect form signs in natively, mints the session cookie, and
            // opens the web app. No native LiveApp is created in this mode.
            launchWebSignIn(
                address = address,
                origin = WebSignIn.originOf(address),
                key = key,
                saveOnSuccess = true,
                clearSavedOnAuthFailure = false,
                holdKey = true,
            )
            return
        }
        val token = liveGate.begin() ?: return
        val offsetMinutes = TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000
        // Clear the key at once and show the in-flight state before leaving the main thread.
        _uiState.value = content.copy(connect = form.copy(key = "", connecting = true, error = null, notice = null))
        liveJob = viewModelScope.launch {
            val result: Result<AppState> = try {
                Result.success(withContext(Dispatchers.IO) { liveCore.connect(address, key, offsetMinutes) })
            } catch (error: CancellationException) {
                throw error
            } catch (error: LiveConnectError) {
                Result.failure(error)
            } catch (error: Throwable) {
                Result.failure(LiveConnectError("invalid", null, error.message ?: "The live core could not start.", false))
            }
            if (!liveGate.finish(token)) return@launch
            val now = _uiState.value as? AppUiState.Content ?: return@launch
            if (now.live) return@launch
            result.onSuccess { state ->
                // Save only after a successful connect; the Android Keystore encrypts the key.
                val savedOk = signInStore.save(address, key)
                savedSignIn = if (savedOk) SavedSignIn(address, key) else null
                _uiState.value = withTree(AppUiState.Content(
                    state = state,
                    capture = now.capture,
                    connect = ConnectForm(address = address, key = "", savedFor = if (savedOk) address else null),
                    live = true,
                    busy = false,
                ))
            }.onFailure { error ->
                val parsed = connectionError(error)
                val cleared = clearSavedIfRejected(parsed)
                val kept = savedSignIn?.address == address
                _uiState.value = withTree(now.copy(
                    connect = now.connect.copy(
                        connecting = false,
                        error = parsed,
                        savedFor = if (kept) savedSignIn?.address else null,
                        notice = if (cleared) SAVED_KEY_ENDED_NOTICE else null,
                    ),
                ))
            }
        }
    }

    /** Live: ask the server again off the main thread. A failed refresh keeps the last data. */
    fun reloadLive() {
        if ((_uiState.value as? AppUiState.Content)?.live == true) onEvent(AppEvent.Refresh)
    }

    /**
     * Live: close the LiveApp and return to the bundled fixture mode. Any in-flight call is cancelled
     * and its epoch invalidated; a late result from it is ignored by the gate and never applied.
     */
    fun disconnect() {
        val current = _uiState.value as? AppUiState.Content
        val lastAddress = current?.connect?.address?.takeIf { it.isNotBlank() }
            ?: current?.state?.connection?.address?.takeIf { it.isNotBlank() }
            ?: DEFAULT_LIVE_ADDRESS
        val notice = current?.connect?.notice
        // Back to demo forgets the saved sign-in as well (the key is only kept for auto sign-in),
        // and clears any web-app session (cookies + DOM storage) left in the WebView.
        cancelWebSignIn()
        pendingDeepLink = null
        pendingIsShare = false
        reauthGuard.reset()
        WebSession.clearCookies()
        signInStore.clear()
        savedSignIn = null
        viewModeStore.saveLastOrigin(null)
        liveGate.invalidate()
        liveJob?.cancel()
        liveJob = null
        liveCore.close()
        _uiState.value = try {
            withTree(AppUiState.Content(
                state = fixtureCore.init(fixtureJson()),
                connect = ConnectForm(address = lastAddress, notice = notice),
                live = false,
            ))
        } catch (error: Throwable) {
            AppUiState.Error(error.message ?: "The fixture didn't load.")
        }
    }

    // ------------------------------------------------------------------ events

    /**
     * Fixture events run synchronously (deterministic for the instrumented tests). Live events run
     * one at a time on Dispatchers.IO: the gate blocks a second call, the UI shows busy and disables
     * the actions, and only a current result is applied on the main dispatcher.
     */
    fun onEvent(event: AppEvent) {
        val content = _uiState.value as? AppUiState.Content ?: return
        if (!content.live) {
            // Live-only events never reach the fixture core: refresh, refuse-with-reason and the page
            // thread actions (comment, reply, resolve, reopen). Fixture pages have threads = [] and no
            // thread controls, so these can only come from a live page.
            if (event is AppEvent.Refresh || event is AppEvent.RefuseWithReason ||
                event is AppEvent.PageComment || event is AppEvent.ThreadReply ||
                event is AppEvent.ThreadResolve || event is AppEvent.ThreadReopen ||
                event is AppEvent.OpenSearch || event is AppEvent.Find ||
                event is AppEvent.OpenJournal || event is AppEvent.OpenGraph ||
                event is AppEvent.OpenMembers || event is AppEvent.OpenTrust ||
                event is AppEvent.OpenTasks || event is AppEvent.OpenTask ||
                event is AppEvent.EditPage || event is AppEvent.SaveEdit || event is AppEvent.CancelEdit ||
                event is AppEvent.OpenDevices || event is AppEvent.EndKey
            ) return
            if (event is AppEvent.SignOut) {
                signInStore.clear()
                savedSignIn = null
            }
            _uiState.value = try {
                val next = fixtureCore.dispatch(event.toJson())
                when (event) {
                    // Fixture Reset returns to Today with the bundled fixture; drop the Capture draft as well.
                    AppEvent.Reset -> withTree(AppUiState.Content(state = next))
                    else -> withTree(content.copy(state = next))
                }
            } catch (error: Throwable) {
                AppUiState.Error(error.message ?: "The core couldn't continue.")
            }
            return
        }
        if (content.busy) return
        val token = liveGate.begin() ?: return
        _uiState.value = content.copy(busy = true)
        liveJob = viewModelScope.launch {
            val next = try {
                withContext(Dispatchers.IO) {
                    if (event is AppEvent.Refresh) liveCore.refresh() else liveCore.dispatch(event.toJson())
                }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Throwable) {
                if (liveGate.finish(token)) {
                    _uiState.value = AppUiState.Error(error.message ?: "The live core couldn't continue.")
                }
                return@launch
            }
            // Stale (Disconnect happened while this call ran): drop the result; the engine is closed.
            if (!liveGate.finish(token)) return@launch
            val now = _uiState.value as? AppUiState.Content ?: return@launch
            if (!now.live) return@launch
            // Any transition to signedOut (Sign out, or a key that ended/was revoked and is found on a
            // call or Refresh) clears the saved sign-in. An explicit Sign out does not need the
            // "ended" notice; a key the server rejected does.
            val signedOut = next.connection?.status == "signedOut"
            var connect = now.connect
            if (signedOut) {
                val hadSaved = savedSignIn != null
                if (hadSaved) {
                    signInStore.clear()
                    savedSignIn = null
                }
                connect = now.connect.copy(
                    savedFor = null,
                    notice = if (hadSaved && event !is AppEvent.SignOut) SAVED_KEY_ENDED_NOTICE else now.connect.notice,
                )
            }
            _uiState.value = withTree(now.copy(state = next, busy = false, connect = connect))
        }
    }

    fun onTitleChange(value: String) {
        val content = _uiState.value as? AppUiState.Content ?: return
        _uiState.value = content.copy(capture = content.capture.copy(title = value))
    }

    fun onBodyChange(value: String) {
        val content = _uiState.value as? AppUiState.Content ?: return
        _uiState.value = content.copy(capture = content.capture.copy(body = value))
    }

    /**
     * Sends savePage to the active engine. Fixture: synchronous. Live: on Dispatchers.IO with busy
     * set, so a double tap cannot save twice. On success the core opens the new page (tab today),
     * the draft clears and the returned state replaces the screen; on a blank-title rejection the
     * draft stays and the core's warn toast is shown.
     */
    fun submitCapture() {
        val content = _uiState.value as? AppUiState.Content ?: return
        if (!content.live) {
            _uiState.value = try {
                val event = AppEvent.SavePage(content.capture.title, content.capture.body).toJson()
                val next = fixtureCore.dispatch(event)
                if (next.screen == "page") withTree(content.copy(state = next, capture = CaptureDraft())) else withTree(content.copy(state = next))
            } catch (error: Throwable) {
                AppUiState.Error(error.message ?: "The core couldn't continue.")
            }
            return
        }
        if (content.busy) return
        val token = liveGate.begin() ?: return
        val event = AppEvent.SavePage(content.capture.title, content.capture.body).toJson()
        _uiState.value = content.copy(busy = true)
        liveJob = viewModelScope.launch {
            val next = try {
                withContext(Dispatchers.IO) { liveCore.dispatch(event) }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Throwable) {
                if (liveGate.finish(token)) {
                    _uiState.value = AppUiState.Error(error.message ?: "The live core couldn't continue.")
                }
                return@launch
            }
            if (!liveGate.finish(token)) return@launch
            val now = _uiState.value as? AppUiState.Content ?: return@launch
            if (!now.live) return@launch
            // A save can also discover that the key ended/was revoked (signedOut): clear the saved
            // sign-in and explain it, exactly like the event/Refresh path.
            var connect = now.connect
            if (next.connection?.status == "signedOut") {
                val hadSaved = savedSignIn != null
                if (hadSaved) {
                    signInStore.clear()
                    savedSignIn = null
                }
                connect = now.connect.copy(
                    savedFor = null,
                    notice = if (hadSaved) SAVED_KEY_ENDED_NOTICE else now.connect.notice,
                )
            }
            _uiState.value = if (next.screen == "page") {
                withTree(now.copy(state = next, capture = CaptureDraft(), busy = false, connect = connect))
            } else {
                withTree(now.copy(state = next, busy = false, connect = connect))
            }
        }
    }

    override fun onCleared() {
        cancelWebSignIn()
        liveGate.invalidate()
        liveJob?.cancel()
        liveJob = null
        liveCore.close()
        fixtureCore.close()
        super.onCleared()
    }

    private companion object {
        const val FIXTURE_ASSET = "fixture.json"
        const val TAG = "FactkeepUiTree"
        const val TAG_WEB = "FactkeepWeb"
    }
}
