package dev.factkeep.mobile.mvp

import android.content.Intent
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import dev.factkeep.mobile.mvp.state.AppViewModel
import dev.factkeep.mobile.mvp.ui.design.DesignGallery
import dev.factkeep.mobile.mvp.ui.theme.FactkeepTheme
import dev.factkeep.mobile.mvp.web.IntentOnce

/**
 * Single-activity Compose host. Edge-to-edge is enabled in the app; the root applies the
 * safe-drawing (system bars, cutout, IME) insets so content, the tab bar and the Capture save bar
 * stay clear of system UI. State survives configuration changes in AppViewModel.
 */
class MainActivity : ComponentActivity() {
    // The one view model the activity owns, so the debug UiTree flag can be applied before the first frame.
    private val viewModel: AppViewModel by viewModels()

    /**
     * Round 25: fingerprints (see web/IntentOnce.kt) of the intents this Activity chain has already
     * handled. Saved in onSaveInstanceState and restored in onCreate, so a configuration change,
     * state restoration or a relaunch after process death does not replay a retained share / deep
     * link (R24: a rotation right after a share created a duplicate capture page per recreation).
     * A list, not just the last one: after process death Android may come back with the task's
     * BASE intent, which can be older than the last handled warm intent (R25 finding).
     */
    private val handledFingerprints = ArrayList<String>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        // WebView remote debugging is ON for debug builds only (chrome://inspect); release calls it
        // with false so a release APK never exposes WebView DevTools (BuildConfig.DEBUG is a
        // compile-time false in release, so the call is an explicit disable there).
        WebView.setWebContentsDebuggingEnabled(BuildConfig.DEBUG)
        // Debug-only Design Gallery: never part of normal navigation; launch with
        //   adb shell am start -n dev.factkeep.mobile.mvp/.MainActivity --ez gallery true
        // BuildConfig.DEBUG is a compile-time false in release, so the gallery branch is dead there.
        val showGallery = BuildConfig.DEBUG && intent?.getBooleanExtra("gallery", false) == true
        // Debug-only phase-2a UiTree walking skeleton: Today + Devices render from the Rust UiTree.
        //   adb shell am start -n dev.factkeep.mobile.mvp/.MainActivity --ez ui_tree true
        // Release ignores the extra (BuildConfig.DEBUG is false); the gallery wins if both are passed.
        // Default off: the legacy screens and their evidence are unchanged.
        val showUiTree = BuildConfig.DEBUG && !showGallery && intent?.getBooleanExtra("ui_tree", false) == true
        viewModel.prepareUiTree(showUiTree)
        // Round 22/23: a factkeep:// deep link or an Android share (ACTION_SEND text/plain) is
        // handled as a pending path and applied when the web app is (or becomes) signed in; see
        // AppViewModel.openDeepLink / shareText.
        // Round 25: handle the launch intent only when it has not already been handled. Android
        // redelivers the retained intent on every recreation (and after process death may restore
        // the task's older base intent); the saved fingerprints tell whether this chain already
        // handled it. A genuinely new intent after state restoration is still handled.
        val savedHandled = savedInstanceState?.getStringArrayList(STATE_HANDLED_FINGERPRINTS)
        if (savedHandled != null) handledFingerprints.addAll(savedHandled)
        val currentFingerprint = IntentOnce.fingerprint(signatureOf(intent))
        if (IntentOnce.shouldHandleOnCreate(handledFingerprints, currentFingerprint)) {
            handleIntent(intent)
            IntentOnce.remember(handledFingerprints, currentFingerprint)
        }
        setContent {
            FactkeepTheme {
                if (showGallery) DesignGallery() else FactkeepApp(viewModel = viewModel, uiTree = showUiTree)
            }
        }
    }

    /** Warm intents: MainActivity is singleTop, so factkeep:// VIEW and SEND intents land here. */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIntent(intent)
        // Round 25: the warm intent is handled here; remember it so a later recreation does not
        // replay it through onCreate.
        IntentOnce.remember(handledFingerprints, IntentOnce.fingerprint(signatureOf(intent)))
    }

    /** Round 25: remember which intents this chain already handled, across recreation. */
    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putStringArrayList(STATE_HANDLED_FINGERPRINTS, ArrayList(handledFingerprints))
    }

    /**
     * One entry for intents: ACTION_SEND text/plain -> the share capture; anything else -> a
     * factkeep:// deep link (dataString; ignored when absent). EXTRA_TEXT is read as CharSequence so
     * a Spanned share works too; blank text is ignored downstream (WebShare.pathFor -> null).
     */
    private fun handleIntent(intent: Intent?) {
        if (intent == null) return
        if (intent.action == Intent.ACTION_SEND) {
            viewModel.shareText(sharedTextOf(intent))
        } else {
            viewModel.openDeepLink(intent.dataString)
        }
    }

    /** EXTRA_TEXT as a String for a share (Spanned-safe); null for other intents or bad extras. */
    private fun sharedTextOf(intent: Intent?): String? {
        if (intent == null || intent.action != Intent.ACTION_SEND) return null
        return try {
            intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()
        } catch (error: ClassCastException) {
            null
        }
    }

    /** Round 25: the parts of the intent that decide whether it is a new share / deep link. */
    private fun signatureOf(intent: Intent?): String =
        IntentOnce.signature(intent?.action, intent?.dataString, intent?.type, sharedTextOf(intent))

    companion object {
        /** Saved-instance-state key for the handled-intent fingerprints; never a preference. */
        private const val STATE_HANDLED_FINGERPRINTS = "factkeep.handledIntentFingerprints"
    }
}
