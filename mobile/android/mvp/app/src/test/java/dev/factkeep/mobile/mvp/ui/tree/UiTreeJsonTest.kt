package dev.factkeep.mobile.mvp.ui.tree

import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * Decoder tests against the Rust UiTree goldens (mobile/core/tests/golden, schema 1) and the
 * phase-2a FFI contract: every Today/Devices golden decodes without loss of the fields the renderer
 * consumes, unknown fields are ignored, the legacy marker falls back (parse -> null), and actions
 * carry their typed params. No Android class is touched; the goldens are read from the checkout.
 */
class UiTreeJsonTest {

    private fun goldenJson(name: String): String {
        val candidates = listOf(
            File("../../../core/tests/golden/" + name + ".json"),
            File("../../core/tests/golden/" + name + ".json"),
            File("mobile/core/tests/golden/" + name + ".json"),
        )
        val file = candidates.firstOrNull { it.isFile }
        requireNotNull(file) { name + ".json not found from " + File(".").absolutePath }
        return file.readText(Charsets.UTF_8)
    }

    private fun golden(name: String): UiTree {
        val tree = UiTreeJson.parse(goldenJson(name))
        requireNotNull(tree) { name + " must decode as a renderable tree" }
        return tree
    }

    private fun allNodes(nodes: List<UiNode>): List<UiNode> =
        nodes.flatMap { node -> listOf(node) + allNodes(node.body) }

    @Test
    fun todayFixtureDecodesTheWholeTree() {
        val tree = golden("today_fixture")
        assertEquals(1, tree.schema)
        assertEquals("today", tree.screen)
        assertEquals("Today", tree.title)
        assertEquals("Today", tree.topbar.title)
        assertNull(tree.topbar.back)
        assertTrue(tree.topbar.actions.isEmpty())
        assertTrue(tree.tools.isEmpty())
        assertNull(tree.banner)
        assertNull(tree.overlay)
        assertNull(tree.announce)
        assertEquals("today", tree.tabbar?.selected)
        assertEquals(5, tree.tabbar?.badge)
        assertEquals(7, tree.body.size)

        val heading = tree.body[0]
        assertEquals("heading", heading.kind)
        assertEquals("greeting", heading.role)
        assertEquals("Good morning, Me", heading.text)
        assertEquals("sun", heading.icon)

        val date = tree.body[1]
        assertEquals("text", date.kind)
        assertEquals("date", date.role)
        assertEquals("Thursday 31 December", date.text)
        assertEquals("soft", date.tone)

        val days = tree.body[2]
        assertEquals("dayStrip", days.kind)
        assertEquals("Days", days.label)
        assertEquals(8, days.days.size)
        val first = days.days[0]
        assertEquals("Wed", first.weekday)
        assertEquals("30", first.day)
        assertFalse(first.selected)
        assertEquals("selectDay", first.action?.id)
        assertEquals(0, first.action?.int("index"))
        assertEquals("Wednesday 30 December", first.a11y?.label)
        assertEquals("Shows this day", first.a11y?.hint)
        assertEquals("Not selected", first.a11y?.value)
        val second = days.days[1]
        assertEquals("Thu", second.weekday)
        assertEquals("31", second.day)
        assertTrue(second.selected)
        assertEquals(1, second.action?.int("index"))
        assertEquals("Selected", second.a11y?.value)

        val waiting = tree.body[3]
        assertEquals("section", waiting.kind)
        assertEquals("Waiting for you", waiting.title)
        assertEquals(5, waiting.count)
        val waitingCard = waiting.body.single()
        assertEquals("card", waitingCard.kind)
        val waitingRow = waitingCard.body.first()
        assertEquals("row", waitingRow.kind)
        assertEquals("waiting", waitingRow.rowKind)
        assertEquals("document", waitingRow.icon)
        assertEquals("What a kilo of Chioggia costs us, in EUR", waitingRow.title)
        assertEquals("reporter changed it, and it waits: it moves from 50 to 70, by 40 percent, and 20 percent is the limit", waitingRow.summary)
        assertEquals("by reporter · just now", waitingRow.meta)
        assertEquals(2, waitingRow.chips.size)
        assertEquals("Waits", waitingRow.chips[0].text)
        assertEquals("yellow", waitingRow.chips[0].tone)
        assertEquals("Price", waitingRow.chips[1].text)
        assertEquals("grey", waitingRow.chips[1].tone)
        assertEquals("chevron", waitingRow.trailing?.kind)
        assertEquals("openItem", waitingRow.action?.id)
        assertEquals("chioggia", waitingRow.action?.string("id"))
        assertEquals("button", waitingRow.a11y?.role)
        assertEquals("Opens review", waitingRow.a11y?.hint)
        assertTrue(waitingRow.a11y?.label?.startsWith("What a kilo of Chioggia costs us, in EUR. reporter, just now.") == true)
        assertTrue(waitingRow.enabled)

        val tasks = tree.body[4]
        assertEquals("Your day", tasks.title)
        val taskRow = tasks.body.single().body.first()
        assertEquals("task", taskRow.rowKind)
        assertEquals("Today", taskRow.chips.single().text)
        assertEquals("openPage", taskRow.action?.id)
        assertEquals("spring-catalogue", taskRow.action?.string("id"))
        assertEquals("Opens Spring catalogue.", taskRow.a11y?.label?.substringAfterLast(". "))

        val news = tree.body[5]
        assertEquals("Went without you", news.title)
        val newsRow = news.body.single().body.first()
        assertEquals("news", newsRow.rowKind)
        assertEquals("just now", newsRow.meta)
        assertTrue(newsRow.chips.isEmpty())

        val footnote = tree.body[6]
        assertEquals("row", footnote.kind)
        assertEquals("info", footnote.rowKind)
        assertEquals("Invented data. No server connection in this MVP run.", footnote.title)
        assertNull(footnote.action)
        assertNull(footnote.trailing)
        assertEquals("Invented data. No server connection in this MVP run.", footnote.a11y?.label)

        val nodes = allNodes(tree.body)
        assertEquals(13, nodes.count { it.kind == "row" })
        assertEquals(9, nodes.count { it.kind == "divider" })
        assertEquals(3, nodes.count { it.kind == "section" })
        assertEquals(3, nodes.count { it.kind == "card" })
    }

    @Test
    fun todayLiveReadyCarriesToolsAndAllTasks() {
        val tree = golden("today_live_ready")
        assertEquals("today", tree.screen)
        assertNull(tree.banner)
        assertEquals(listOf("Search", "Journal", "Graph", "Members", "Trust"), tree.tools.map { it.label })
        assertEquals(
            listOf("search", "journal", "graph", "members", "trust"),
            tree.tools.map { it.icon },
        )
        assertEquals(
            listOf("openSearch", "openJournal", "openGraph", "openMembers", "openTrust"),
            tree.tools.map { it.action?.id },
        )
        assertTrue(tree.tools.all { it.enabled && it.id.startsWith("today.tool.") })

        val nodes = allNodes(tree.body)
        assertEquals(14, nodes.count { it.kind == "row" })
        val allTasks = nodes.first { it.id == "today.tasks.all" }
        assertEquals("info", allTasks.rowKind)
        assertEquals("All tasks", allTasks.title)
        assertEquals("chevron", allTasks.trailing?.kind)
        assertEquals("openTasks", allTasks.action?.id)
        assertEquals("All tasks", allTasks.a11y?.label)
        assertEquals("Opens all tasks", allTasks.a11y?.hint)
        val footnote = nodes.first { it.id == "today.footnote" }
        assertEquals("Live server · real workspace data", footnote.title)
        assertEquals("Live server · real workspace data", footnote.a11y?.label)
        assertEquals(5, tree.tabbar?.badge)
    }

    @Test
    fun todayLiveErrorBannerAndSignedOutBannerDecode() {
        val error = golden("today_live_error")
        val banner = error.banner
        assertNotNull(banner)
        assertEquals("warn", banner?.kind)
        assertEquals("The server didn’t answer.", banner?.text)
        assertEquals("refresh", banner?.action?.id)
        assertTrue(banner?.action?.params?.isEmpty() == true)
        assertTrue(error.tools.isEmpty())

        val signedOut = golden("today_live_signed_out")
        assertEquals("error", signedOut.banner?.kind)
        assertEquals("This key isn’t accepted. Go back to the demo, or connect again with a valid key.", signedOut.banner?.text)
        assertNull(signedOut.banner?.action)
        assertEquals("today", signedOut.tabbar?.selected)
        assertNull(signedOut.tabbar?.badge)
        assertTrue(signedOut.tools.isEmpty())
        val textNodes = allNodes(signedOut.body).filter { it.kind == "text" }
        assertTrue(textNodes.any { it.text == "Your agents ask when they need you." })
        assertTrue(textNodes.any { it.text == "Nothing planned for this week." })
        assertTrue(textNodes.any { it.text == "Nothing new." })
        assertEquals("Good morning", (signedOut.body.first() as UiNode).text)
    }

    @Test
    fun devicesLiveReadyDecodesCardsAndBack() {
        val tree = golden("devices_live_ready")
        assertEquals("devices", tree.screen)
        assertEquals("Devices", tree.title)
        assertEquals("Devices", tree.topbar.title)
        val back = tree.topbar.back
        assertNotNull(back)
        assertEquals("devices.back", back?.id)
        assertEquals("back", back?.icon)
        assertEquals("Back", back?.label)
        assertTrue(back?.enabled == true)
        assertEquals("back", back?.action?.id)
        assertTrue(back?.action?.params?.isEmpty() == true)
        assertEquals("Back", back?.a11y?.label)
        assertEquals("Returns to Settings", back?.a11y?.hint)
        assertEquals("button", back?.a11y?.role)
        assertTrue(tree.topbar.actions.isEmpty())
        assertTrue(tree.tools.isEmpty())
        assertNull(tree.banner)
        assertEquals("settings", tree.tabbar?.selected)
        assertEquals(5, tree.tabbar?.badge)
        assertEquals(3, tree.body.size)

        val count = tree.body[0]
        assertEquals("text", count.kind)
        assertEquals("caption", count.role)
        assertEquals("2 keys", count.text)
        assertEquals("soft", count.tone)

        val thisSection = tree.body[1]
        assertEquals("section", thisSection.kind)
        assertEquals("This device", thisSection.title)
        val card = thisSection.body.single()
        assertEquals("card", card.kind)
        assertEquals(6, card.body.size)
        val deviceRow = card.body[0]
        assertEquals("row", deviceRow.kind)
        assertEquals("device", deviceRow.rowKind)
        assertEquals("lock", deviceRow.icon)
        assertEquals("Ana", deviceRow.title)
        assertEquals("manage", deviceRow.summary)
        assertEquals("This device", deviceRow.chips.single().text)
        assertEquals("teal", deviceRow.chips.single().tone)
        assertEquals("teal", deviceRow.tone)
        assertNull(deviceRow.action)
        assertNull(deviceRow.trailing)
        assertEquals("Ana, manage, this device, key me1, made just now.", deviceRow.a11y?.label)
        val pill = card.body[1]
        assertEquals("keyPill", pill.kind)
        assertEquals("Key me1", pill.text)
        assertEquals("me1", pill.value)
        assertEquals("grey", pill.tone)
        val meta = card.body[2]
        assertEquals("text", meta.kind)
        assertEquals("meta", meta.role)
        assertEquals("made just now", meta.text)
        val helper = card.body[3]
        assertEquals("helper", helper.role)
        assertTrue(helper.text?.startsWith("Signing out forgets this key on this device.") == true)
        assertEquals("divider", card.body[4].kind)
        val signOut = card.body[5]
        assertEquals("settings", signOut.rowKind)
        assertEquals("signOut", signOut.icon)
        assertEquals("Sign out on this device", signOut.title)
        assertEquals("chevron", signOut.trailing?.kind)
        assertEquals("requestSignOut", signOut.action?.id)
        assertEquals("Sign out on this device", signOut.a11y?.label)
        assertEquals("Asks once, then signs out and forgets this key on this device", signOut.a11y?.hint)

        val others = tree.body[2]
        assertEquals("Other keys (1)", others.title)
        val keyCard = others.body.single()
        val keyRow = keyCard.body[0]
        assertEquals("key", keyRow.rowKind)
        assertEquals("key", keyRow.icon)
        assertEquals("writer", keyRow.title)
        assertEquals("work", keyRow.summary)
        assertEquals("Ended", keyRow.chips.single().text)
        assertEquals("grey", keyRow.chips.single().tone)
        assertEquals("grey", keyRow.tone)
        assertFalse(keyRow.enabled)
        assertNull(keyRow.trailing)
        assertNull(keyRow.action)
        assertEquals("writer, work, key old, made 5 min ago, ended just now.", keyRow.a11y?.label)
        assertTrue(keyRow.a11y?.disabled == true)
        assertEquals("Key old", keyCard.body[1].text)
        assertEquals("made 5 min ago · ended just now", keyCard.body[2].text)
    }

    @Test
    fun devicesThreeAndBusyCarryTheEndAction() {
        val three = golden("devices_live_three")
        assertEquals(4, allNodes(three.body).count { it.kind == "row" })
        val activeRow = allNodes(three.body).first { it.rowKind == "key" && it.trailing?.kind == "button" }
        val button = activeRow.trailing?.button
        assertNotNull(button)
        assertEquals("End", button?.title)
        assertEquals("smallDanger", button?.variant)
        assertTrue(button?.enabled == true)
        assertFalse(button?.busy == true)
        assertEquals("requestEndKey", button?.action?.id)
        assertEquals("w1", button?.action?.string("id"))
        assertEquals("writer", button?.action?.string("name"))
        assertEquals("End writer's key", button?.a11y?.label)
        assertEquals("Ends that key; it will stop working", button?.a11y?.hint)
        assertEquals("button", button?.a11y?.role)
        assertEquals("Other keys (2)", three.body[2].title)

        val busy = golden("devices_live_busy")
        val busyButton = allNodes(busy.body).first { it.rowKind == "key" && it.trailing?.kind == "button" }.trailing?.button
        assertEquals("Ending…", busyButton?.title)
        assertFalse(busyButton?.enabled == true)
        assertTrue(busyButton?.busy == true)
        assertEquals("End writer's key", busyButton?.a11y?.label)
        assertTrue(busyButton?.a11y?.disabled == true)
        // The action is still the end-key request; the shell ignores taps while disabled.
        assertEquals("requestEndKey", busyButton?.action?.id)
    }

    @Test
    fun devicesEndDialogOverlayDecodesButIsShellOwned() {
        val tree = golden("devices_end_dialog")
        val dialog = tree.overlay?.dialog
        assertNotNull(dialog)
        assertEquals("endKey", dialog?.id)
        assertEquals("destructive", dialog?.kind)
        assertEquals("alert", dialog?.presentation)
        assertEquals("End “writer”'s key?", dialog?.title)
        assertEquals("That key will stop working.", dialog?.message)
        assertEquals("End key", dialog?.confirm?.label)
        assertEquals("x", dialog?.confirm?.icon)
        assertEquals("danger", dialog?.confirm?.tone)
        assertEquals("confirmDialog", dialog?.confirm?.action?.id)
        assertEquals("endKey", dialog?.confirm?.action?.string("dialog"))
        assertEquals("w1", dialog?.confirm?.action?.string("id"))
        assertEquals("writer", dialog?.confirm?.action?.string("name"))
        assertEquals("Cancel", dialog?.cancel?.label)
        assertEquals("quiet", dialog?.cancel?.tone)
        assertEquals("cancelDialog", dialog?.cancel?.action?.id)
        assertEquals("endKey", dialog?.cancel?.action?.string("dialog"))
        assertEquals("End “writer”'s key?", tree.announce)
        // The body still decodes (the overlay is ignored by the P2a shell, not by the decoder); the
        // End action lives in the active key row's trailing button, which the renderer draws.
        assertTrue(allNodes(tree.body).any { it.rowKind == "key" && it.trailing?.button != null })
    }

    @Test
    fun unknownFieldsAndMissingOptionalsAreTolerated() {
        val json = """{"schema":1,"screen":"today","title":"Today","futureField":{"x":1},"topbar":{"title":"Today","actions":[],"wat":2},"body":[{"kind":"heading","id":"h","role":"greeting","text":"Hello","newField":[1,2]},{"kind":"row","id":"r","rowKind":"info","title":"T","enabled":true,"unknown":"x"},{"kind":"futureNode","id":"f","payload":{"a":1}}],"tabbar":{"selected":"today"}}"""
        val tree = UiTreeJson.parse(json)
        assertNotNull(tree)
        assertEquals("Today", tree?.title)
        assertEquals(3, tree?.body?.size)
        val heading = tree?.body?.get(0)
        assertEquals("Hello", heading?.text)
        assertNull(heading?.icon)
        val row = tree?.body?.get(1)
        assertEquals("info", row?.rowKind)
        assertTrue(row?.enabled == true)
        assertTrue(row?.chips?.isEmpty() == true)
        assertNull(row?.action)
        assertNull(row?.a11y)
        // A future node kind is preserved so the renderer can log and skip it, never crash.
        assertEquals("futureNode", tree?.body?.get(2)?.kind)
        assertNull(tree?.tools?.firstOrNull())
        assertNull(tree?.banner)
        assertEquals("today", tree?.tabbar?.selected)
        assertNull(tree?.tabbar?.badge)
        assertTrue(tree?.topbar?.actions?.isEmpty() == true)
    }

    @Test
    fun legacyMarkerAndBrokenTreesFallBackToLegacy() {
        val legacy = """{"schema":1,"screen":"settings","renderer":"legacy"}"""
        assertNull(UiTreeJson.parse(legacy))
        assertTrue(UiTreeJson.isLegacy(legacy))
        assertFalse(UiTreeJson.isLegacy(goldenJson("today_fixture")))
        assertNull(UiTreeJson.parse(null))
        assertNull(UiTreeJson.parse(""))
        assertNull(UiTreeJson.parse("not json"))
        assertNull(UiTreeJson.parse("""{"schema":1,"screen":"today"}"""))
        assertNull(UiTreeJson.parse("""{"schema":2,"screen":"today","title":"T","topbar":{"title":"T","actions":[]},"body":[]}"""))
        // A minimal node without any optional field still decodes with tolerant defaults (a divider
        // is valid without an id; a row without a title is kept so the renderer can show what it has).
        val partial = UiTreeJson.parse("""{"schema":1,"screen":"today","title":"T","topbar":{"title":"T","actions":[]},"body":[{"kind":"row","id":"r"},{"kind":"divider"}]}""")
        assertNotNull(partial)
        assertEquals(2, partial?.body?.size)
        assertNull(partial?.body?.get(0)?.title)
        assertTrue(partial?.body?.get(0)?.enabled == true)
        assertEquals("divider", partial?.body?.get(1)?.kind)
        // The legacy marker is never mistaken for a renderable empty tree.
        assertNull(UiTreeJson.parse("""{"schema":1,"screen":"devices","renderer":"legacy","body":[]}"""))
    }

    @Test
    fun everyGoldenTreeInTheRepoDecodes() {
        val dir = listOf(
            File("../../../core/tests/golden"),
            File("../../core/tests/golden"),
            File("mobile/core/tests/golden"),
        ).firstOrNull { it.isDirectory } ?: return
        val files = dir.listFiles { f -> f.isFile && f.name.endsWith(".json") } ?: return
        assertTrue(files.isNotEmpty())
        var decoded = 0
        files.sortedBy { it.name }.forEach { file ->
            val tree = UiTreeJson.parse(file.readText(Charsets.UTF_8))
            assertNotNull(file.name + " must decode (or be the legacy marker)", tree)
            if (tree != null) {
                decoded++
                assertEquals(file.name, 1, tree.schema)
                assertTrue(file.name, tree.screen.isNotEmpty())
                assertTrue(file.name, tree.topbar.title.isNotEmpty())
            }
        }
        assertTrue(decoded >= 19)
    }

    @Test
    fun treeIconMapsTheGoldenIconNames() {
        assertEquals(FkIcon.Lock, treeIcon("lock"))
        assertEquals(FkIcon.Key, treeIcon("key"))
        assertEquals(FkIcon.Logout, treeIcon("signOut"))
        assertEquals(FkIcon.Info, treeIcon("info"))
        assertEquals(FkIcon.Members, treeIcon("person"))
        assertEquals(FkIcon.Globe, treeIcon("server"))
        assertEquals(FkIcon.Restore, treeIcon("reset"))
        assertEquals(FkIcon.Close, treeIcon("x"))
        assertEquals(FkIcon.Back, treeIcon("back"))
        assertEquals(FkIcon.Sun, treeIcon("sun"))
        assertEquals(FkIcon.Search, treeIcon("search"))
        assertEquals(FkIcon.Journal, treeIcon("journal"))
        assertEquals(FkIcon.Graph, treeIcon("graph"))
        assertEquals(FkIcon.Members, treeIcon("members"))
        assertEquals(FkIcon.Trust, treeIcon("trust"))
        assertEquals(FkIcon.Clock, treeIcon("clock"))
        // Unknown/missing names fall back to Page, never crash.
        assertEquals(FkIcon.Page, treeIcon("no-such-icon"))
        assertEquals(FkIcon.Page, treeIcon(null))
    }
}
