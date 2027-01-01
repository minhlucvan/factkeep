package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.MemberItem
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Pure JVM tests for the Members row labels: raw kind -> Person/Agent, the agent standing rule
 * (out -> Let go; quiet -> Away since heard; else Here, nothing to do), the meta line
 * (kind · may · standing for agents) and the single row label (name · you? · meta).
 */
class MembersLabelsTest {

    private fun member(
        key: String,
        name: String,
        kind: String,
        may: String,
        you: Boolean = false,
        stands: String = "",
        place: String = "",
        quiet: Boolean = false,
        byHand: Boolean = false,
        heard: String = "",
        role: String = "",
    ) = MemberItem(key, name, kind, role, may, you, stands, place, quiet, byHand, heard)

    @Test
    fun kindLabelsMapPersonAndAgentAndFallBackToTheRawWord() {
        assertEquals("Person", membersKindLabel("person"))
        assertEquals("Agent", membersKindLabel("agent"))
        assertEquals("Person", membersKindLabel("  person  "))
        assertEquals("bot", membersKindLabel("bot"))
        assertEquals("Member", membersKindLabel(""))
    }

    @Test
    fun metaForPeopleIsKindAndMayOnly() {
        assertEquals("Person · looks after it", memberMeta(member("people/ana", "Ana", "person", "looks after it", you = true, role = "manage")))
        assertEquals("Person · sees", memberMeta(member("people/ben", "Ben", "person", "sees", role = "read")))
        assertEquals("Person · says yes", memberMeta(member("people/cy", "Cy", "person", "says yes", role = "approve")))
        // No may word: just the kind.
        assertEquals("Person", memberMeta(member("people/dee", "Dee", "person", "")))
        // People never get a standing even if agent-ish fields are present.
        assertEquals(
            "Person · looks after it",
            memberMeta(member("people/ana", "Ana", "person", "looks after it", stands = "out", quiet = true, heard = "3 min ago")),
        )
    }

    @Test
    fun metaForAgentsShowsTheStanding() {
        assertEquals(
            "Agent · writes · Here, nothing to do",
            memberMeta(member("agents/writer", "writer", "agent", "writes", stands = "team", place = "writes", byHand = true, heard = "3 min ago")),
        )
        assertEquals("Agent · sees · Here, nothing to do", memberMeta(member("agents/reader", "reader", "agent", "sees", stands = "team")))
        assertEquals("Agent · writes · Let go", memberMeta(member("agents/writer", "writer", "agent", "writes", stands = "out")))
        assertEquals(
            "Agent · writes · Away since 3 min ago",
            memberMeta(member("agents/writer", "writer", "agent", "writes", quiet = true, heard = "3 min ago")),
        )
        // Quiet with no heard label still reads sensibly; out wins over quiet.
        assertEquals("Agent · writes · Away", memberMeta(member("agents/writer", "writer", "agent", "writes", quiet = true)))
        assertEquals(
            "Agent · writes · Let go",
            memberMeta(member("agents/writer", "writer", "agent", "writes", stands = "out", quiet = true, heard = "3 min ago")),
        )
    }

    @Test
    fun metaForUnknownKindsOmitsTheAgentStanding() {
        assertEquals("bot · writes", memberMeta(member("bots/one", "one", "bot", "writes", stands = "out", quiet = true, heard = "3 min ago")))
        assertEquals("", memberStanding(member("people/ana", "Ana", "person", "looks after it")))
    }

    @Test
    fun labelJoinsNameYouAndMeta() {
        assertEquals(
            "Ana · you · Person · looks after it",
            memberLabel(member("people/ana", "Ana", "person", "looks after it", you = true)),
        )
        assertEquals(
            "writer · Agent · writes · Here, nothing to do",
            memberLabel(member("agents/writer", "writer", "agent", "writes")),
        )
        assertEquals("Ben · Person · sees", memberLabel(member("people/ben", "Ben", "person", "sees")))
        assertEquals(
            "scout · Agent · sees · Away since 2 hours ago",
            memberLabel(member("agents/scout", "scout", "agent", "sees", quiet = true, heard = "2 hours ago")),
        )
    }
}
