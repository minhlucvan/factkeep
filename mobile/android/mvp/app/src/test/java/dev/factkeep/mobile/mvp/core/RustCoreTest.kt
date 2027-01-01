package dev.factkeep.mobile.mvp.core

import dev.factkeep.mobile.mvp.model.StateJson
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import java.io.File
import uniffi.factkeep_mobile_uniffi.FkException

/**
 * Unit tests for the Android app's real engine: the shared Rust core (`mobile/core`) called
 * through the UniFFI-generated Kotlin bindings and JNA. On a developer machine these run on the
 * host JVM against the host library (`mobile/uniffi/target/release/libfactkeep_mobile_uniffi.dylib`,
 * passed to JNA through `jna.library.path` in app/build.gradle.kts); the same generated Kotlin and
 * the Android `.so` run in the app. Nothing here is a Kotlin mirror of the state machine.
 *
 * Run with `./gradlew :app:testDebugUnitTest` (JDK 17+) after `cargo build --release` in
 * mobile/uniffi (or `./scripts/prove.sh`, which also regenerates the bindings).
 */
class RustCoreTest {

    private fun fixtureJson(): String {
        val candidates = listOf(
            File("src/main/assets/fixture.json"),
            File("app/src/main/assets/fixture.json"),
            File("mobile/android/mvp/app/src/main/assets/fixture.json"),
        )
        val file = candidates.firstOrNull { it.isFile }
        requireNotNull(file) { "fixture.json not found from ${File(".").absolutePath}" }
        return file.readText(Charsets.UTF_8)
    }

    private fun fresh(): RustCore = RustCore().apply { init(fixtureJson()) }

    @Test
    fun startsOnTodayWithTheFixture() {
        val core = RustCore()
        assertNull("state is null before init, like fk_app_state", core.state())
        val state = core.init(fixtureJson())
        assertEquals("today", state.screen)
        assertEquals("today", state.tab)
        assertEquals(5, state.waitingCount)
        assertEquals(5, state.waiting.size)
        assertEquals(3, state.stats.tasks)
        assertEquals(4, state.stats.news)
        assertEquals(3, state.stats.pages)
        assertEquals(0, state.stats.approved)
        assertEquals(1, state.selectedDayIndex)
        assertTrue(state.days[1].selected)
        assertFalse(state.days[0].selected)
        assertEquals("Good morning, Me", state.greeting)
        assertEquals("Thursday 31 December", state.dateLabel)
        assertNull(state.item)
        assertNull(state.page)
        assertNull(state.toast)
        assertEquals("Numbers only; no facts are changed on a server in demo mode.", state.savedStory.note)
        assertEquals(state, core.state())
    }

    @Test
    fun selectDayMovesSelectionIgnoresOutOfRangeAndRefusesMalformedIndex() {
        val core = fresh()
        val moved = core.dispatch("""{"type":"selectDay","index":3}""")
        assertEquals(3, moved.selectedDayIndex)
        assertTrue(moved.days[3].selected)
        assertFalse(moved.days[1].selected)
        assertEquals(5, moved.waitingCount)
        assertEquals("today", moved.screen)
        val tooFar = core.dispatch("""{"type":"selectDay","index":99}""")
        assertEquals(3, tooFar.selectedDayIndex)
        assertTrue(tooFar.days[3].selected)
        // The real Rust core types `index` as usize: a negative index is not a day to ignore, it is
        // a malformed event. The generated bindings throw a typed error and the state does not move.
        try {
            core.dispatch("""{"type":"selectDay","index":-1}""")
            fail("a negative day index must be refused as a malformed event")
        } catch (expected: FkException.InvalidInput) {
            assertTrue(expected.detail, expected.detail.contains("expected usize"))
        }
        assertEquals(3, core.state()?.selectedDayIndex)
    }

    @Test
    fun inboxOpensItemAndApproveRemovesIt() {
        val core = fresh()
        assertEquals("inbox", core.dispatch("""{"type":"tab","tab":"inbox"}""").screen)
        val opened = core.dispatch("""{"type":"openItem","id":"chioggia"}""")
        assertEquals("item", opened.screen)
        assertEquals("inbox", opened.tab)
        assertEquals("chioggia", opened.item?.id)
        assertNull(opened.page)
        assertNull(opened.toast)
        val approved = core.dispatch("""{"type":"approve","id":"chioggia"}""")
        assertEquals("inbox", approved.screen)
        assertEquals("inbox", approved.tab)
        assertEquals(4, approved.waitingCount)
        assertEquals(4, approved.waiting.size)
        assertNull(approved.item)
        assertFalse(approved.waiting.any { it.id == "chioggia" })
        assertEquals(1, approved.savedStory.approved)
        assertEquals("Approved by you", approved.news[0].summary)
        assertEquals("check", approved.news[0].icon)
        assertEquals("just now", approved.news[0].whenLabel)
        assertNull(approved.news[0].pageId)
        assertEquals("you-approved-chioggia", approved.news[0].id)
        assertEquals("ok", approved.toast?.kind)
        assertEquals("Approved \u201CWhat a kilo of Chioggia costs us, in EUR\u201D", approved.toast?.text)
        assertEquals(4, approved.stats.waiting)
        assertEquals(5, approved.stats.news)
        assertEquals(1, approved.stats.approved)
        assertEquals(3, approved.stats.tasks)
    }

    @Test
    fun refuseAndLaterKeepTheOtherItems() {
        val core = fresh()
        val approved = core.dispatch("""{"type":"approve","id":"red-kuri"}""")
        assertEquals(4, approved.waitingCount)
        assertEquals("today", approved.screen)
        val refused = core.dispatch("""{"type":"refuse","id":"germination"}""")
        assertEquals(3, refused.waitingCount)
        assertEquals(1, refused.savedStory.refused)
        assertEquals("Refused by you", refused.news[0].summary)
        assertEquals("x", refused.news[0].icon)
        assertEquals("you-refused-germination", refused.news[0].id)
        assertEquals("warn", refused.toast?.kind)
        assertEquals("Refused \u201CGermination test\u201D", refused.toast?.text)
        val later = core.dispatch("""{"type":"later","id":"sown-march"}""")
        assertEquals(3, later.waitingCount)
        assertEquals(3, later.waiting.size)
        assertEquals("sown-march", later.waiting.last().id)
        assertEquals("Kept for later", later.toast?.text)
        assertEquals("info", later.toast?.kind)
        assertEquals("today", later.screen)
        assertNull(later.item)
    }

    @Test
    fun pageOpensAndBackReturnsToTheTab() {
        val core = fresh()
        core.dispatch("""{"type":"tab","tab":"inbox"}""")
        val page = core.dispatch("""{"type":"openPage","id":"black-krim"}""")
        assertEquals("page", page.screen)
        assertEquals("inbox", page.tab)
        assertEquals("Black Krim", page.page?.title)
        assertNull(page.item)
        assertNull(page.toast)
        val back = core.dispatch("""{"type":"back"}""")
        assertEquals("inbox", back.screen)
        assertNull(back.page)
        assertNull(back.item)
        // Back on a root is ignored; opening a review from Today and backing returns to Today.
        assertEquals("inbox", core.dispatch("""{"type":"back"}""").screen)
        core.dispatch("""{"type":"tab","tab":"today"}""")
        val item = core.dispatch("""{"type":"openItem","id":"labels"}""")
        assertEquals("item", item.screen)
        assertEquals("labels", item.item?.id)
        val root = core.dispatch("""{"type":"back"}""")
        assertEquals("today", root.screen)
        assertNull(root.item)
    }

    @Test
    fun captureSavesPageAndOpensIt() {
        val core = fresh()
        assertEquals("capture", core.dispatch("""{"type":"tab","tab":"capture"}""").screen)
        val saved = core.dispatch(
            """{"type":"savePage","title":"Trial note","body":"First line.\n\nSecond line."}""",
        )
        assertEquals("page", saved.screen)
        assertEquals("today", saved.tab)
        assertEquals("Trial note", saved.page?.title)
        assertEquals("Note", saved.page?.kind)
        assertEquals("Draft", saved.page?.approved)
        assertEquals(listOf("First line.", "Second line."), saved.page?.body)
        assertEquals("First line.", saved.page?.summary)
        assertEquals("Me", saved.page?.author)
        assertEquals("just now", saved.page?.updated)
        assertTrue(saved.page?.properties?.isEmpty() == true)
        assertTrue(saved.page?.comments?.isEmpty() == true)
        assertEquals(1, saved.savedStory.added)
        assertEquals(4, saved.pages.size)
        assertEquals("you-note-1", saved.pages[0].id)
        assertEquals("you-added-1", saved.news[0].id)
        assertEquals("you-note-1", saved.news[0].pageId)
        assertEquals("You added a page", saved.news[0].summary)
        assertEquals("page", saved.news[0].icon)
        assertEquals("ok", saved.toast?.kind)
        assertEquals("Saved \u201CTrial note\u201D", saved.toast?.text)
        assertEquals(4, saved.stats.pages)
        assertEquals(5, saved.stats.news)
        val back = core.dispatch("""{"type":"back"}""")
        assertEquals("today", back.screen)
        assertNull(back.page)
        assertEquals(4, back.stats.pages)
        assertEquals("Trial note", back.pages[0].title)
    }

    @Test
    fun invalidInputsDoNotPanicOrMutateImpossibleState() {
        val core = fresh()
        core.dispatch("""{"type":"tab","tab":"capture"}""")
        val blankTitle = core.dispatch("""{"type":"savePage","title":"   ","body":"x"}""")
        assertEquals(0, blankTitle.savedStory.added)
        assertEquals(3, blankTitle.pages.size)
        assertEquals("capture", blankTitle.screen)
        assertEquals("warn", blankTitle.toast?.kind)
        assertEquals("A page needs a title.", blankTitle.toast?.text)
        assertEquals(1, core.dispatch("""{"type":"selectDay","index":99}""").selectedDayIndex)
        val stale = core.dispatch("""{"type":"approve","id":"does-not-exist"}""")
        assertEquals(5, stale.waitingCount)
        assertEquals(0, stale.savedStory.approved)
        assertEquals("warn", stale.toast?.kind)
        assertEquals("That item was already handled.", stale.toast?.text)
        assertEquals("capture", core.dispatch("""{"type":"openItem","id":"nope"}""").screen)
        assertEquals("capture", core.dispatch("""{"type":"openPage","id":"nope"}""").screen)
        // Unknown or malformed events are typed errors from the bindings (the core is never touched)
        // and the last good state stays on screen.
        for (bad in listOf("""{"type":"nope"}""", "not json", """{"type":"openItem"}""")) {
            try {
                core.dispatch(bad)
                fail("malformed event must be refused: $bad")
            } catch (expected: FkException.InvalidInput) {
                assertTrue(expected.detail, expected.detail.contains("event is not valid"))
            }
            assertEquals("capture", core.state()?.screen)
            assertEquals(5, core.state()?.waitingCount)
            assertEquals(3, core.state()?.savedStory?.added?.plus(3))
        }
        val unknownTab = core.dispatch("""{"type":"tab","tab":"nowhere"}""")
        assertEquals("today", unknownTab.tab)
        assertEquals("today", unknownTab.screen)
        try {
            RustCore().init("not json")
            fail("invalid fixture must be refused")
        } catch (expected: IllegalStateException) {
            assertTrue(expected.message.orEmpty().contains("not valid"))
        }
        try {
            RustCore().dispatch("""{"type":"back"}""")
            fail("dispatch before init must be refused")
        } catch (expected: IllegalStateException) {
            assertTrue(expected.message.orEmpty(), expected.message.orEmpty().contains("not initialised"))
        }
    }

    @Test
    fun resetRestoresTheDemo() {
        val core = fresh()
        core.dispatch("""{"type":"selectDay","index":4}""")
        core.dispatch("""{"type":"approve","id":"chioggia"}""")
        assertEquals(4, core.state()?.waitingCount)
        val reset = core.dispatch("""{"type":"reset"}""")
        assertEquals(5, reset.waitingCount)
        assertEquals(0, reset.savedStory.approved)
        assertEquals(1, reset.selectedDayIndex)
        assertTrue(reset.days[1].selected)
        assertEquals("today", reset.screen)
        assertEquals("today", reset.tab)
        assertNull(reset.page)
        assertNull(reset.item)
        assertNull(reset.toast)
        assertEquals(3, reset.pages.size)
        assertEquals(4, reset.news.size)
    }

    @Test
    fun signOutOnlyShowsAnInfoToastAndClearToastDismissesIt() {
        val core = fresh()
        core.dispatch("""{"type":"tab","tab":"settings"}""")
        val out = core.dispatch("""{"type":"signOut"}""")
        assertEquals("settings", out.tab)
        assertEquals("settings", out.screen)
        assertEquals(5, out.waitingCount)
        assertEquals("info", out.toast?.kind)
        assertEquals("Demo mode only: no server session to sign out of.", out.toast?.text)
        val cleared = core.dispatch("""{"type":"clearToast"}""")
        assertNull(cleared.toast)
    }

    @Test
    fun eventsSerialiseToTheContractJson() {
        val o = JSONObject(AppEvent.SavePage("Trial note", "First line.\nSecond line.").toJson())
        assertEquals("savePage", o.getString("type"))
        assertEquals("Trial note", o.getString("title"))
        assertEquals("First line.\nSecond line.", o.getString("body"))
        assertEquals("tab", AppEvent.Tab("inbox").type)
        assertEquals("selectDay", AppEvent.SelectDay(2).type)
        assertEquals("openItem", AppEvent.OpenItem("x").type)
        assertEquals("openPage", AppEvent.OpenPage("x").type)
        assertEquals("back", AppEvent.Back.type)
        assertEquals("approve", AppEvent.Approve("x").type)
        assertEquals("refuse", AppEvent.Refuse("x").type)
        assertEquals("later", AppEvent.Later("x").type)
        assertEquals("clearToast", AppEvent.ClearToast.type)
        assertEquals("reset", AppEvent.Reset.type)
        assertEquals("signOut", AppEvent.SignOut.type)
        assertEquals("inbox", JSONObject(AppEvent.Tab("inbox").toJson()).getString("tab"))
        assertEquals(2, JSONObject(AppEvent.SelectDay(2).toJson()).getInt("index"))
        assertEquals("x", JSONObject(AppEvent.Approve("x").toJson()).getString("id"))
    }

    @Test
    fun stateJsonParsesTheRustAppStateShape() {
        val json = """
            {
              "screen":"item",
              "tab":"inbox",
              "demo":{"workspace":"Larkmoor Seeds","person":"Me","server":"Demo fixture","note":"Invented data."},
              "greeting":"Good morning, Me",
              "dateLabel":"Thursday 31 December",
              "selectedDayIndex":0,
              "days":[{"weekday":"Wed","day":"30","label":"Wednesday 30 December","selected":true}],
              "waiting":[],
              "waitingCount":0,
              "tasks":[{"id":"t","title":"Task","detail":"d","when":"Today","icon":"pencil","pageId":"p"}],
              "news":[],
              "pages":[],
              "item":{"id":"x","kind":"price","icon":"document","title":"T","summary":"S","by":"reporter","when":"just now","status":"waits","body":["p1"],"properties":[{"name":"Why","value":"v"}]},
              "page":null,
              "toast":{"text":"t","kind":"ok"},
              "savedStory":{"approved":1,"refused":2,"added":3,"note":"n"},
              "stats":{"waiting":0,"tasks":1,"news":0,"pages":0,"approved":1,"refused":2,"added":3}
            }
        """.trimIndent()
        val state = StateJson.parseAppState(json)
        assertEquals("item", state.screen)
        assertEquals("inbox", state.tab)
        assertEquals("x", state.item?.id)
        assertEquals("just now", state.item?.whenLabel)
        assertEquals(listOf("p1"), state.item?.body)
        assertEquals("Why", state.item?.properties?.first()?.name)
        assertNull(state.page)
        assertEquals("ok", state.toast?.kind)
        assertEquals(1, state.savedStory.approved)
        assertEquals(3, state.savedStory.added)
        assertEquals(1, state.stats.tasks)
        assertEquals("p", state.tasks.first().pageId)
        assertEquals("Today", state.tasks.first().whenLabel)
    }

    @Test
    fun fixtureAssetMatchesTheContractFixture() {
        // If the repo checkout is reachable from the test working directory, the bundled asset must be a
        // byte-for-byte copy of mobile/mvp/fixture.json (the single source of truth for the demo data).
        val contract = listOf(
            File("../../../mvp/fixture.json"),
            File("../../mvp/fixture.json"),
            File("mobile/mvp/fixture.json"),
        ).firstOrNull { it.isFile } ?: return
        val asset = listOf(
            File("src/main/assets/fixture.json"),
            File("app/src/main/assets/fixture.json"),
            File("mobile/android/mvp/app/src/main/assets/fixture.json"),
        ).firstOrNull { it.isFile }
        requireNotNull(asset) { "bundled fixture asset not found" }
        assertEquals(
            "assets/fixture.json must be a copy of mobile/mvp/fixture.json",
            contract.readText(Charsets.UTF_8),
            asset.readText(Charsets.UTF_8),
        )
    }
}
