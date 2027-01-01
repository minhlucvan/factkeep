package dev.factkeep.mobile.mvp

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import android.content.Context
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import dev.factkeep.mobile.mvp.state.SignInStore
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.ExternalResource
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * First automated interaction tests for the Android app, run on a device/emulator
 * (`:app:connectedDebugAndroidTest`). They click the real Compose UI and assert what the shared
 * Rust core returned — a real interaction gate, not a state-only or static check.
 *
 * Fixture mode is the default and is self-contained (no server, no key). Live mode is verified
 * separately by the emulator walk + the live-core/JVM tests, because it needs a seeded lab server
 * reachable through `adb reverse`.
 */
@RunWith(AndroidJUnit4::class)
class FactkeepUiTest {
    private val rule = createAndroidComposeRule<MainActivity>()

    /**
     * Clears any saved sign-in BEFORE the activity launches, so a saved key on this device can never
     * trigger auto sign-in and change these deterministic fixture UI tests.
     */
    private val clearSavedSignIn = object : ExternalResource() {
        override fun before() {
            val context = InstrumentationRegistry.getInstrumentation().targetContext
            SignInStore(context).clear()
            // Round 22: also forget the web-app view preference and remembered web origin, so these
            // fixture tests always start in the native fixture even after a manual web session on
            // this device (a remembered origin would otherwise reopen the web app).
            context.getSharedPreferences("factkeep.view", Context.MODE_PRIVATE).edit().clear().commit()
        }
    }

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(clearSavedSignIn).around(rule)

    private fun awaitText(text: String) {
        rule.waitUntil(timeoutMillis = 10_000) {
            rule.onAllNodesWithText(text, substring = true).fetchSemanticsNodes().isNotEmpty()
        }
    }

    private fun awaitDesc(desc: String) {
        rule.waitUntil(timeoutMillis = 10_000) {
            rule.onAllNodesWithContentDescription(desc, substring = true).fetchSemanticsNodes().isNotEmpty()
        }
    }

    /**
     * A waiting row's accessible name starts with its title; the toast that follows a decision also
     * contains the title ("Approved “…”") but starts with the verb. Match the row by prefix so the
     * toast cannot masquerade as the item still waiting.
     */
    private val chioggiaWaitingRow = SemanticsMatcher("waiting row for the Chioggia item") { node ->
        node.config.getOrNull(SemanticsProperties.ContentDescription)?.any {
            it.startsWith("What a kilo of Chioggia costs us")
        } == true
    }

    private fun openFirstWaitingItem() {
        awaitText("Waiting for you")
        rule.onNodeWithContentDescription("Inbox", substring = true).performClick()
        awaitText("5 waiting")
        rule.onNodeWithContentDescription("What a kilo of Chioggia costs us", substring = true).performClick()
        awaitText("Review")
    }

    @Test
    fun approveFromInboxDecrementsWaitingThroughTheRustCore() {
        openFirstWaitingItem()
        rule.onNodeWithText("Approve").assertIsDisplayed().performClick()
        awaitText("4 waiting")
        // The approved item is gone from the list (the toast is not the row; see chioggiaWaitingRow).
        assertTrue(
            "the approved item must be gone from waiting",
            rule.onAllNodes(chioggiaWaitingRow).fetchSemanticsNodes().isEmpty(),
        )
        // Today reflects the new count too (the badge name is part of the tab's accessible name).
        rule.onNodeWithContentDescription("Today", substring = true).performClick()
        awaitText("Waiting for you")
        rule.onNodeWithContentDescription("Inbox, 4 waiting", substring = true).assertExists()
    }

    @Test
    fun refuseAsksOnceAndCancelKeepsTheItem() {
        openFirstWaitingItem()
        rule.onNodeWithText("Refuse").performClick()
        awaitText("Refuse this change?")
        rule.onNodeWithText("Cancel").performClick()
        awaitText("Review")
        // Cancel never sent an event: the item is still waiting.
        rule.onNodeWithContentDescription("Inbox", substring = true).performClick()
        awaitText("5 waiting")
    }

    @Test
    fun refuseConfirmedRemovesTheItem() {
        openFirstWaitingItem()
        rule.onNodeWithText("Refuse").performClick()
        awaitText("Refuse this change?")
        // Target the dialog's own confirm button (the action bar's Refuse is behind the modal).
        rule.onNode(hasText("Refuse") and hasClickAction() and hasAnyAncestor(isDialog())).performClick()
        awaitText("4 waiting")
        assertTrue(
            "the refused item must be gone from waiting",
            rule.onAllNodes(chioggiaWaitingRow).fetchSemanticsNodes().isEmpty(),
        )
    }

    @Test
    fun captureRequiresATitleAndSavesANoteThatOpens() {
        awaitText("Waiting for you")
        rule.onNodeWithContentDescription("Capture", substring = true).performClick()
        awaitText("Save page")
        // Empty title: Save is disabled and nothing has been saved.
        rule.onNodeWithText("Save page").assertIsNotEnabled()
        val fields = rule.onAllNodes(hasSetTextAction()).fetchSemanticsNodes()
        assertTrue("expected title and note fields, found ${fields.size}", fields.size >= 2)
        rule.onAllNodes(hasSetTextAction())[0].performTextInput("Trial note")
        rule.onAllNodes(hasSetTextAction())[1].performTextInput("First line.\nSecond line.")
        rule.onNodeWithText("Save page").assertIsEnabled().performClick()
        // The core saves the page, opens it on the Page screen and clears the draft.
        awaitText("Trial note")
        awaitText("First line.")
        awaitText("Second line.")
        rule.onNodeWithContentDescription("Back", substring = true).performClick()
        awaitText("Today")
    }
}
