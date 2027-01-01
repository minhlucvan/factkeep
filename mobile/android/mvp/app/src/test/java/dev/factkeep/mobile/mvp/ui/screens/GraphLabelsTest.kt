package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.GraphThingItem
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Pure JVM tests for the Graph row labels: raw kind -> human kind, raw standing -> human standing,
 * the meta line (kind · value? · place · standing?) and the single row label (title · meta).
 */
class GraphLabelsTest {

    private fun thing(
        key: String,
        title: String,
        kind: String,
        place: String = "",
        standing: String = "",
        value: String = "",
        pageKey: String = "",
    ) = GraphThingItem(key, title, kind, place, standing, value, pageKey)

    @Test
    fun kindLabelsMapTheSixKindsAndFallBackToTheRawWord() {
        assertEquals("Page", graphKindLabel("page"))
        assertEquals("Measured value", graphKindLabel("value"))
        assertEquals("Task", graphKindLabel("task"))
        assertEquals("Agent", graphKindLabel("agent"))
        assertEquals("Person", graphKindLabel("person"))
        assertEquals("Mandate", graphKindLabel("mandate"))
        // Trimmed; an unknown kind is shown as given rather than hidden; blank -> "Thing".
        assertEquals("Page", graphKindLabel("  page  "))
        assertEquals("folder", graphKindLabel("folder"))
        assertEquals("Thing", graphKindLabel(""))
    }

    @Test
    fun standingLabelsMapTheFourStatesAndOmitEverythingElse() {
        assertEquals("Approved", graphStandingLabel("approved"))
        assertEquals("Nobody looked yet", graphStandingLabel("nobody"))
        assertEquals("Waits for a yes", graphStandingLabel("waits"))
        assertEquals("A person said no", graphStandingLabel("refused"))
        assertEquals("", graphStandingLabel(""))
        assertEquals("", graphStandingLabel("none"))
        assertEquals("", graphStandingLabel("  "))
    }

    @Test
    fun metaForPagesIsKindPlaceAndStanding() {
        assertEquals(
            "Page · handbook · Waits for a yes",
            graphThingMeta(thing("handbook/how-we-work", "How we work here", "page", "handbook", "waits", pageKey = "handbook/how-we-work")),
        )
        assertEquals(
            "Page · notes · Nobody looked yet",
            graphThingMeta(thing("notes/chioggia", "Chioggia", "page", "notes", "nobody", pageKey = "notes/chioggia")),
        )
        assertEquals("Approved", graphStandingLabel("approved"))
        assertEquals(
            "Page · handbook · Approved",
            graphThingMeta(thing("handbook/how-we-work", "How we work here", "page", "handbook", "approved")),
        )
        assertEquals(
            "Page · handbook · A person said no",
            graphThingMeta(thing("handbook/how-we-work", "How we work here", "page", "handbook", "refused")),
        )
        // Missing place and/or standing parts are omitted, not shown as empty separators.
        assertEquals("Page · Waits for a yes", graphThingMeta(thing("x", "X", "page", "", "waits")))
        assertEquals("Page", graphThingMeta(thing("x", "X", "page", "", "")))
    }

    @Test
    fun metaForValuesPutsTheValueNextToTheKindThenPlaceAndStanding() {
        assertEquals(
            "Measured value · 50 · price · Nobody looked yet",
            graphThingMeta(thing("price/chioggia", "chioggia", "value", "price", "nobody", "50")),
        )
        // A value with no value string shows no empty part; a value has no page to open.
        assertEquals(
            "Measured value · price · Approved",
            graphThingMeta(thing("price/x", "x", "value", "price", "approved", "")),
        )
    }

    @Test
    fun metaForPeopleAgentsAndTasksNeverShowsAStanding() {
        // People, agents and tasks have no standing even if a raw one is present in the JSON.
        assertEquals("Agent · agents", graphThingMeta(thing("agents/writer", "writer", "agent", "agents", "waits")))
        assertEquals("Person · people", graphThingMeta(thing("people/ana", "ana", "person", "people", "approved")))
        assertEquals("Task · tasks", graphThingMeta(thing("tasks/one", "One", "task", "tasks", "refused")))
        // Mandates may carry one (the core leaves standing blank for them today).
        assertEquals(
            "Mandate · mandates · Waits for a yes",
            graphThingMeta(thing("mandates/one", "One", "mandate", "mandates", "waits")),
        )
    }

    @Test
    fun rowLabelIsTitleThenMeta() {
        assertEquals("writer · Agent · agents", graphThingLabel(thing("agents/writer", "writer", "agent", "agents")))
        assertEquals(
            "How we work here · Page · handbook · Waits for a yes",
            graphThingLabel(thing("handbook/how-we-work", "How we work here", "page", "handbook", "waits", pageKey = "handbook/how-we-work")),
        )
        assertEquals(
            "chioggia · Measured value · 50 · price · Nobody looked yet",
            graphThingLabel(thing("price/chioggia", "chioggia", "value", "price", "nobody", "50")),
        )
    }
}
