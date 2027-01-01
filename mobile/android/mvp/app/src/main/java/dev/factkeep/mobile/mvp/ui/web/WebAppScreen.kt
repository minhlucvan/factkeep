package dev.factkeep.mobile.mvp.ui.web

import android.annotation.SuppressLint
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import android.util.Log
import android.view.View
import android.view.ViewTreeObserver
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import dev.factkeep.mobile.mvp.state.AppUiState
import dev.factkeep.mobile.mvp.ui.components.FkCard
import dev.factkeep.mobile.mvp.ui.components.FkPrimaryButton
import dev.factkeep.mobile.mvp.ui.components.FkRowDivider
import dev.factkeep.mobile.mvp.ui.components.FkSecondaryButton
import dev.factkeep.mobile.mvp.ui.components.FkSectionHeading
import dev.factkeep.mobile.mvp.ui.components.FkTopBar
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.screens.SettingsActionRow
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType
import dev.factkeep.mobile.mvp.web.WebSignIn
import dev.factkeep.mobile.mvp.web.WebTextZoom

private const val TAG = "FactkeepWeb"

/**
 * Round 22: is the page in the WebView the server's sign-in page? The server answers GET /today
 * (or any app path) with its own sign-in page (200, same URL) when the session cookie is missing
 * or was invalidated by a server restart, so the URL path alone cannot tell. The probe looks for
 * the sign-in form (action /sign-in) and its key input; CSP on that page does not block
 * WebView.evaluateJavascript. Returns 'signin' or 'app'.
 */
private const val SIGN_IN_PROBE_JS = "(function(){try{var f=document.querySelector('form');var k=document.querySelector('input[name=key]');return (f&&f.getAttribute('action')==='/sign-in'&&k)?'signin':'app';}catch(e){return 'app';}})()"

/**
 * Compatibility shim for WebView builds whose CSS viewport units are broken: on the headless
 * Android 16 emulator (WebView 133) every vh/dvh/svh/lvh value computes to 0 while innerHeight is
 * correct, which collapses the web app's 100dvh shell (the frame bar painted, the content area was
 * blank). The shim probes 100vh; when it is positive it does nothing (real devices). When it is 0
 * it rewrites every CSSOM rule that uses a viewport unit to the equivalent px value from
 * innerHeight, remembering the original values so a resize can recompute them. It never touches
 * DOM content, never reads the key, and is idempotent.
 */
private const val VIEWPORT_SHIM_JS = "(function(){try{var probe=document.createElement('div');probe.style.cssText='position:fixed;top:0;left:0;width:1px;height:100vh';document.documentElement.appendChild(probe);var h=probe.getBoundingClientRect().height;probe.remove();if(h>0.5)return 'ok';var height=window.innerHeight||document.documentElement.clientHeight;if(!height)return 'no-height';var store=window.__fkViewportUnits||(window.__fkViewportUnits=[]);if(!store.length){var sheets=document.styleSheets;for(var s=0;s<sheets.length;s++){var rules;try{rules=sheets[s].cssRules;}catch(e){continue;}(function walk(list){for(var i=0;i<list.length;i++){var rule=list[i];if(rule.style){for(var p=0;p<rule.style.length;p++){var prop=rule.style[p];var value=rule.style.getPropertyValue(prop);if(/[0-9](d|s|l)?vh/.test(value)){store.push({rule:rule,prop:prop,value:value});}}}if(rule.cssRules)walk(rule.cssRules);}})(rules);}}for(var k=0;k<store.length;k++){var it=store[k];var px=it.value.replace(/(-?[0-9]*[.]?[0-9]+)(?:d|s|l)?vh/g,function(m,num){return (parseFloat(num)*height/100)+'px';});try{it.rule.style.setProperty(it.prop,px);}catch(e){}}return 'shimmed '+store.length;}catch(e){return 'error '+e;}})()"

/**
 * Round 21 web-app mode: the current Factkeep web app (the full product, already phone-aware) in
 * a WebView inside the native shell. The shell keeps the platform parts: Keystore sign-in, the
 * native POST /sign-in that mints the session cookie before loading the web app, the native
 * disabled-server error with Retry, sign-out/disconnect cookie clearing, and the shell menu.
 *
 * The WebView is first-party only: JS + DOM storage + cookies on, third-party cookies off, no
 * file/content access, mixed content never. It is full screen inside the safe-drawing insets; the
 * web app's own mobile layout supplies its navigation. System Back walks the WebView history and,
 * at the root, opens the native shell menu. External links leave for the system browser.
 */
@Composable
fun WebAppScreen(
    state: AppUiState.Web,
    onRetry: () -> Unit,
    onChangeServer: () -> Unit,
    onNativeScreens: () -> Unit,
    onSignOut: () -> Unit,
    onWebPageSeen: (String, String) -> Unit,
    onSignInPageSeen: (String, String) -> Unit,
    onWebLocation: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    when {
        state.signingIn -> WebOpeningScreen(origin = state.origin, modifier = modifier)
        state.error != null -> WebErrorScreen(
            title = "The server didn\u2019t answer",
            message = state.error,
            origin = state.origin,
            onRetry = onRetry,
            onChangeServer = onChangeServer,
            modifier = modifier,
        )
        state.url == null -> WebOpeningScreen(origin = state.origin, modifier = modifier)
        else -> WebViewHost(
            origin = state.origin,
            startUrl = state.url,
            generation = state.generation,
            onNativeScreens = onNativeScreens,
            onSignOut = onSignOut,
            onChangeServer = onChangeServer,
            onWebPageSeen = onWebPageSeen,
            onSignInPageSeen = onSignInPageSeen,
            onWebLocation = onWebLocation,
            modifier = modifier,
        )
    }
}

/** Native loading state while the app signs in to the web app (never a blank WebView). */
@Composable
private fun WebOpeningScreen(origin: String, modifier: Modifier = Modifier) {
    Box(modifier = modifier.fillMaxSize().background(FkTheme.colors.bg), contentAlignment = Alignment.Center) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.padding(horizontal = 24.dp)) {
            CircularProgressIndicator(color = FkTheme.colors.act, strokeWidth = 3.dp)
            Spacer(Modifier.height(FkSpace.md))
            Text(text = "Opening the web app\u2026", style = FkType.body, color = FkTheme.colors.ink)
            Spacer(Modifier.height(FkSpace.xxs))
            Text(text = origin, style = FkType.meta, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
        }
    }
}

/**
 * Native error state for the web app: the server could not be reached at sign-in or the page
 * failed to load. Try again retries the native sign-in / reloads the page; Change server goes to
 * the native Connect form (fixture Settings) so a different address or key can be used.
 */
@Composable
private fun WebErrorScreen(
    title: String,
    message: String,
    origin: String,
    onRetry: () -> Unit,
    onChangeServer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier.fillMaxSize().background(FkTheme.colors.bg).padding(horizontal = 24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Box(
                modifier = Modifier.size(56.dp).clip(RoundedCornerShape(FkRadius.tile)).background(FkTheme.colors.red),
                contentAlignment = Alignment.Center,
            ) {
                FkIconDraw(icon = FkIcon.Warning, tint = FkTheme.colors.ink, size = 28.dp)
            }
            Spacer(Modifier.height(FkSpace.md))
            Text(
                text = title,
                style = FkType.section,
                color = FkTheme.colors.ink,
                textAlign = TextAlign.Center,
                modifier = Modifier.semantics { heading() },
            )
            Spacer(Modifier.height(FkSpace.xs))
            Text(text = message, style = FkType.body, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
            Spacer(Modifier.height(6.dp))
            Text(text = origin, style = FkType.meta, color = FkTheme.colors.soft, textAlign = TextAlign.Center)
            Spacer(Modifier.height(20.dp))
            FkPrimaryButton(text = "Try again", onClick = onRetry, modifier = Modifier.widthIn(min = 180.dp))
            Spacer(Modifier.height(FkSpace.xs))
            FkSecondaryButton(text = "Change server", onClick = onChangeServer)
        }
    }
}

@SuppressLint("SetJavaScriptEnabled")
@Composable
private fun WebViewHost(
    origin: String,
    startUrl: String,
    generation: Long,
    onNativeScreens: () -> Unit,
    onSignOut: () -> Unit,
    onChangeServer: () -> Unit,
    onWebPageSeen: (String, String) -> Unit,
    onSignInPageSeen: (String, String) -> Unit,
    onWebLocation: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    var webView by remember { mutableStateOf<WebView?>(null) }
    var menuOpen by remember { mutableStateOf(false) }
    // Spinner only while the first page loads; later in-app navigation and reloads stay quiet.
    var firstLoad by remember { mutableStateOf(true) }
    // Main-frame load failure shown as the native error state (reload/Retry, Change server).
    var pageError by remember { mutableStateOf<String?>(null) }
    val currentOnNative by rememberUpdatedState(onNativeScreens)
    val currentOnSignOut by rememberUpdatedState(onSignOut)
    val currentOnChangeServer by rememberUpdatedState(onChangeServer)
    val currentOnWebPageSeen by rememberUpdatedState(onWebPageSeen)
    val currentOnSignInPageSeen by rememberUpdatedState(onSignInPageSeen)
    val currentOnWebLocation by rememberUpdatedState(onWebLocation)
    val originUri = remember(origin) { Uri.parse(origin) }
    // Round 27 (200% web text): Android WebView ignores the system font_scale, so the shell maps it
    // onto textZoom (1.0 -> 100, 2.0 -> 200; WebTextZoom clamps to 50..200).
    val fontScale = LocalConfiguration.current.fontScale
    // Round 22: which (url, generation) the WebView has loaded. A state change (deep link, or the
    // session-expiry re-auth reload of the intended path) loads the new URL in the same WebView.
    var loadedUrl by remember { mutableStateOf<String?>(null) }
    var loadedGeneration by remember { mutableStateOf(-1L) }
    val latestStartUrl by rememberUpdatedState(startUrl)
    val latestGeneration by rememberUpdatedState(generation)

    // Re-apply the text zoom when the configuration changes without recreating the WebView.
    LaunchedEffect(fontScale) {
        webView?.settings?.textZoom = WebTextZoom.zoomFor(fontScale)
    }

    BackHandler(enabled = true) {
        val view = webView
        when {
            menuOpen -> menuOpen = false
            view != null && view.canGoBack() -> view.goBack()
            else -> menuOpen = true
        }
    }

    // Deep link / share capture / session re-auth: the ViewModel bumps generation when the WebView
    // must load a new intended URL (startUrl). A plain state.url update (the URL observed below)
    // never bumps generation, so it does NOT reload the page. The first load is done by the layout
    // listener below.
    LaunchedEffect(generation) {
        val view = webView ?: return@LaunchedEffect
        if (loadedUrl == null) return@LaunchedEffect
        if (loadedGeneration == generation) return@LaunchedEffect
        loadedUrl = startUrl
        loadedGeneration = generation
        pageError = null
        view.loadUrl(startUrl)
    }

    // Round 23: remember the URL the WebView actually ended up at (a share capture creates a page
    // and the SPA goes to /pages/<key>). On a rotation / Activity recreation the WebView is
    // recreated and reloads this observed URL instead of the original /new?text=… (which would
    // create a second page). Updating state.url does not bump generation, so nothing reloads now.
    DisposableEffect(Unit) {
        onDispose {
            val current = webView?.url
            if (current != null) currentOnWebLocation(current)
        }
    }

    Box(modifier = modifier.fillMaxSize().background(FkTheme.colors.bg)) {
        AndroidView(
            modifier = Modifier.fillMaxSize(),
            factory = { ctx ->
                WebView(ctx).apply {
                    // Round 27 (M-02): the shell never shows the server's sign-in page (no in-page
                    // key entry). Keep the WebView invisible until the sign-in probe classifies the
                    // loaded page as the web app; a sign-in page is replaced by the native Connect form.
                    visibility = View.INVISIBLE
                    settings.javaScriptEnabled = true
                    settings.domStorageEnabled = true
                    settings.databaseEnabled = true
                    // Pinch-zoom controls off; text zoom follows the system font scale (round 27:
                    // WebView ignores font_scale on its own; 1.0 -> 100, 2.0 -> 200).
                    settings.setSupportZoom(true)
                    settings.builtInZoomControls = false
                    settings.displayZoomControls = false
                    settings.textZoom = WebTextZoom.zoomFor(fontScale)
                    settings.allowFileAccess = false
                    settings.allowContentAccess = false
                    settings.javaScriptCanOpenWindowsAutomatically = false
                    settings.setSupportMultipleWindows(false)
                    settings.mediaPlaybackRequiresUserGesture = true
                    settings.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
                    val cookies = CookieManager.getInstance()
                    cookies.setAcceptCookie(true)
                    // First-party only: the web app talks to its own origin; third-party cookies stay off.
                    cookies.setAcceptThirdPartyCookies(this, false)
                    webViewClient = object : WebViewClient() {
                        override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                            val uri = request?.url ?: return false
                            if (WebSignIn.isSameOrigin(origin, uri.toString())) return false
                            // External link: leave the web app for the system browser / handler.
                            val scheme = uri.scheme?.lowercase()
                            if (scheme == "http" || scheme == "https" || scheme == "mailto" || scheme == "tel") {
                                runCatching {
                                    ctx.startActivity(
                                        Intent(Intent.ACTION_VIEW, uri).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                                    )
                                }
                            }
                            return true
                        }

                        override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                            // Keep a previous error cleared once a new navigation starts.
                            if (url == startUrl) pageError = null
                            // Round 27 (M-02): hide the page while it loads so the server's sign-in
                            // form is never shown; it becomes visible once the probe says "app".
                            view?.visibility = View.INVISIBLE
                        }

                        override fun onPageFinished(view: WebView?, url: String?) {
                            firstLoad = false
                            if (url != null && WebSignIn.isSameOrigin(origin, url)) {
                                currentOnWebLocation(url)
                                // Fix broken CSS viewport units on WebView builds that report 0 (emulator);
                                // returns "ok" and changes nothing when vh works (real devices).
                                view?.evaluateJavascript(VIEWPORT_SHIM_JS) { result ->
                                    Log.i(TAG, "viewport units: " + result)
                                }
                                // Tell the ViewModel whether this is the server's sign-in page (session
                                // expired / no cookie) or the web app itself. Same-origin only.
                                view?.evaluateJavascript(SIGN_IN_PROBE_JS) { result ->
                                    val signIn = result != null && result.contains("signin")
                                    if (signIn) {
                                        // Round 27 (M-02): never reveal the server's sign-in page; the
                                        // ViewModel switches to the native Connect form with a notice.
                                        view?.visibility = View.INVISIBLE
                                        currentOnSignInPageSeen(origin, url)
                                    } else {
                                        view?.visibility = View.VISIBLE
                                        currentOnWebPageSeen(origin, url)
                                    }
                                }
                            }
                        }

                        override fun onReceivedError(view: WebView?, request: WebResourceRequest?, error: WebResourceError?) {
                            if (request?.isForMainFrame == true) {
                                firstLoad = false
                                pageError = error?.description?.toString()?.takeIf { it.isNotBlank() }
                                    ?: "The page didn’t load."
                                view?.visibility = View.VISIBLE
                            }
                        }

                        override fun onReceivedHttpError(
                            view: WebView?,
                            request: WebResourceRequest?,
                            errorResponse: WebResourceResponse?,
                        ) {
                            val code = errorResponse?.statusCode ?: 0
                            if (request?.isForMainFrame == true && code >= 500) {
                                firstLoad = false
                                pageError = "The server answered " + code + "."
                            }
                        }
                    }
                    webChromeClient = WebChromeClient()
                    webView = this
                    // Re-apply the viewport-unit shim if the WebView is resized (rotation, IME) on a
                    // build whose CSS viewport units are broken; a no-op when vh works.
                    addOnLayoutChangeListener { _, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom ->
                        if ((right - left) != (oldRight - oldLeft) || (bottom - top) != (oldBottom - oldTop)) {
                            evaluateJavascript(VIEWPORT_SHIM_JS, null)
                        }
                    }
                    // Load only once the WebView has a real laid-out size. Loading before the first
                    // layout makes Chromium cache a zero viewport for CSS viewport units (vh/dvh
                    // computed to 0 while innerHeight was correct), which collapses the web app's
                    // 100dvh shell; waiting for layout makes the page measure normally.
                    viewTreeObserver.addOnGlobalLayoutListener(object : ViewTreeObserver.OnGlobalLayoutListener {
                        override fun onGlobalLayout() {
                            if (width <= 0 || height <= 0) return
                            viewTreeObserver.removeOnGlobalLayoutListener(this)
                            if (url == null) {
                                loadUrl(latestStartUrl)
                                loadedUrl = latestStartUrl
                                loadedGeneration = latestGeneration
                            }
                        }
                    })
                }
            },
        )

        if (firstLoad && pageError == null) {
            Box(
                modifier = Modifier.fillMaxSize().background(FkTheme.colors.bg),
                contentAlignment = Alignment.Center,
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    CircularProgressIndicator(color = FkTheme.colors.act, strokeWidth = 3.dp)
                    Spacer(Modifier.height(FkSpace.md))
                    Text(text = "Opening the web app\u2026", style = FkType.body, color = FkTheme.colors.ink)
                }
            }
        }

        val error = pageError
        if (error != null) {
            WebErrorScreen(
                title = "The web app didn\u2019t load",
                message = error,
                origin = origin,
                onRetry = {
                    pageError = null
                    firstLoad = true
                    webView?.loadUrl(startUrl)
                },
                onChangeServer = { currentOnChangeServer() },
                modifier = Modifier.fillMaxSize(),
            )
        }

        if (menuOpen) {
            WebShellMenu(
                origin = origin,
                onClose = { menuOpen = false },
                onReload = {
                    menuOpen = false
                    pageError = null
                    webView?.reload()
                },
                onOpenWeb = {
                    menuOpen = false
                    pageError = null
                    firstLoad = true
                    webView?.loadUrl(origin + "/today")
                },
                onNativeScreens = {
                    menuOpen = false
                    currentOnNative()
                },
                onSignOut = {
                    menuOpen = false
                    // Round 26 (M-04): clear the WebView HTTP cache, history and form data while the
                    // WebView still exists; the ViewModel clears cookies, DOM storage, the saved key
                    // (incl. the Keystore alias) and the last origin, then shows the signed-out block.
                    clearWebData(webView)
                    currentOnSignOut()
                },
                onChangeServer = {
                    menuOpen = false
                    // Changing server is the same local sign-out: leave no cached page behind.
                    clearWebData(webView)
                    currentOnChangeServer()
                },
                modifier = Modifier.fillMaxSize(),
            )
        }
    }
}

/**
 * Round 26 (M-04): forget the WebView's on-disk HTTP cache, history and form data. Called while the
 * WebView is still attached (sign-out / change server in the shell menu), before the ViewModel
 * clears cookies/DOM storage/key/origin and leaves the web screen.
 */
private fun clearWebData(webView: WebView?) {
    if (webView == null) return
    runCatching { webView.clearCache(true) }
    runCatching { webView.clearHistory() }
    runCatching { webView.clearFormData() }
}

/**
 * Native shell menu, opened by system Back at the root of the web app: Reload web app, Open web
 * app (Today), Native screens, Sign out on this device and Change server (Connect). It is the
 * native escape hatch; the web app keeps its own navigation.
 */
@Composable
private fun WebShellMenu(
    origin: String,
    onClose: () -> Unit,
    onReload: () -> Unit,
    onOpenWeb: () -> Unit,
    onNativeScreens: () -> Unit,
    onSignOut: () -> Unit,
    onChangeServer: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Column(modifier = modifier.background(FkTheme.colors.bg)) {
        FkTopBar(title = "Web app", onBack = onClose)
        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = FkSpace.screen)
                .padding(bottom = 26.dp),
        ) {
            Spacer(Modifier.height(FkSpace.xs))
            Text(
                text = "You’re viewing the full web app inside the Factkeep shell.",
                style = FkType.body,
                color = FkTheme.colors.soft,
            )
            Spacer(Modifier.height(FkSpace.xxs))
            Text(text = origin, style = FkType.meta, color = FkTheme.colors.soft)
            Spacer(Modifier.height(FkSpace.section))

            FkSectionHeading(text = "Web app")
            Spacer(Modifier.height(FkSpace.header))
            FkCard(contentPadding = PaddingValues(0.dp)) {
                SettingsActionRow(
                    icon = FkIcon.Restore,
                    title = "Reload web app",
                    subtitle = "Load the current page from the server again.",
                    tile = FkTheme.colors.blue,
                    onClick = onReload,
                    description = "Reload web app",
                )
                FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                SettingsActionRow(
                    icon = FkIcon.Globe,
                    title = "Open web app",
                    subtitle = "Go to the web app’s Today page.",
                    tile = FkTheme.colors.blue,
                    onClick = onOpenWeb,
                    description = "Open web app",
                )
                FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                SettingsActionRow(
                    icon = FkIcon.Sliders,
                    title = "Native screens",
                    subtitle = "Switch to the built-in Android screens for this workspace.",
                    tile = FkTheme.colors.blue,
                    onClick = onNativeScreens,
                    description = "Native screens",
                )
            }
            Spacer(Modifier.height(FkSpace.section))

            FkSectionHeading(text = "Session")
            Spacer(Modifier.height(FkSpace.header))
            FkCard(contentPadding = PaddingValues(0.dp)) {
                SettingsActionRow(
                    icon = FkIcon.Logout,
                    title = "Sign out on this device",
                    subtitle = "Forget this device’s key and web data. Local only.",
                    tile = FkTheme.colors.grey,
                    onClick = onSignOut,
                    description = "Sign out on this device",
                )
                FkRowDivider(startIndent = FkSpace.md, endIndent = FkSpace.md)
                SettingsActionRow(
                    icon = FkIcon.Globe,
                    title = "Change server (Connect)",
                    subtitle = "Forget this key and open the Connect form.",
                    tile = FkTheme.colors.grey,
                    onClick = onChangeServer,
                    description = "Change server (Connect)",
                )
            }
            Spacer(Modifier.height(FkSpace.xs))
            Text(
                text = "Signing out is local to this device: the server key and its 7-day session stay valid until you end the key in the web app’s Devices & keys.",
                style = FkType.caption,
                color = FkTheme.colors.soft,
            )
            Spacer(Modifier.height(FkSpace.section))
            Text(
                text = "System Back goes to the previous web page; at the start of the web app it opens this menu.",
                style = FkType.caption,
                color = FkTheme.colors.soft,
            )
        }
    }
}
