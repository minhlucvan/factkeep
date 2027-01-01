package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.TrustPolicyItem
import dev.factkeep.mobile.mvp.model.TrustRuleItem
import dev.factkeep.mobile.mvp.model.TrustWaitingItem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pure JVM tests for the Trust row labels and grouping: approvers line, policy meta/label
 * (standsLabel · by? · for everyone/for names · when), waiting label (title · sentence · when),
 * and rules grouped by consecutive about (with aboutName fallback and no merging of later groups).
 */
class TrustLabelsTest {

    private fun policy(
        title: String,
        standsLabel: String = "Holds now",
        approvedBy: String = "Ana",
        whenLabel: String = "3 min ago",
        onlyFor: List<String> = emptyList(),
    ) = TrustPolicyItem("policies/x", title, "now", standsLabel, approvedBy, whenLabel, onlyFor)

    private fun waiting(title: String, sentence: String, whenLabel: String = "2 min ago") =
        TrustWaitingItem("policies/x", title, sentence, whenLabel, newer = false, trashed = false)

    private fun rule(about: String, aboutName: String = "About $about", aboutSays: String = "Says $about", n: Int = 0) =
        TrustRuleItem(about, aboutName, aboutSays, "words $n", "needs", "Sentence $n needs needs.")

    @Test
    fun approversLineJoinsNamesOrUsesTheEmptyCopy() {
        assertEquals("Ana", trustApproversLine(listOf("Ana")))
        assertEquals("Ana, Ben", trustApproversLine(listOf("Ana", "Ben")))
        assertEquals("Ana, Ben", trustApproversLine(listOf(" Ana ", "Ben")))
        assertEquals("Nobody may say yes yet.", trustApproversLine(emptyList()))
        assertEquals("Nobody may say yes yet.", trustApproversLine(listOf("", "  ")))
    }

    @Test
    fun policyMetaJoinsStandsByForAndWhen() {
        assertEquals("Holds now · by Ana · for everyone · 3 min ago", trustPolicyMeta(policy("Tips")))
        assertEquals(
            "Holds now · by Ana · for Ana, Ben · 3 min ago",
            trustPolicyMeta(policy("Tips", onlyFor = listOf("Ana", "Ben"))),
        )
        // Empty approvedBy and when are omitted; for-everyone / for-names is always present.
        assertEquals("Begins later · for everyone", trustPolicyMeta(policy("Keys", standsLabel = "Begins later", approvedBy = "", whenLabel = "")))
        // A blank standsLabel is omitted too.
        assertEquals("by Ana · for everyone · 3 min ago", trustPolicyMeta(policy("Tips", standsLabel = "")))
        assertEquals("for everyone", trustPolicyMeta(policy("Tips", standsLabel = "", approvedBy = "", whenLabel = "")))
    }

    @Test
    fun policyLabelIsTitleThenMeta() {
        assertEquals("Tips · Holds now · by Ana · for everyone · 3 min ago", trustPolicyLabel(policy("Tips")))
        assertEquals(
            "Keys · Begins later · for everyone",
            trustPolicyLabel(policy("Keys", standsLabel = "Begins later", approvedBy = "", whenLabel = "")),
        )
    }

    @Test
    fun waitingLabelJoinsTitleSentenceAndWhen() {
        assertEquals("Tips · Ana suggests this policy · 2 min ago", trustWaitingLabel(waiting("Tips", "Ana suggests this policy")))
        assertEquals("Tips · Ana suggests this policy", trustWaitingLabel(waiting("Tips", "Ana suggests this policy", whenLabel = "")))
        assertEquals("Tips · 2 min ago", trustWaitingLabel(waiting("Tips", "  ")))
    }

    @Test
    fun ruleGroupsGroupConsecutiveAboutsWithNames() {
        val rules = listOf(
            rule("rules", "The rules we work by", "The handbook, policies, playbooks and how we work", 0),
            rule("rules", "The rules we work by", "The handbook, policies, playbooks and how we work", 1),
            rule("agents", "What an agent is and may do", "Its handbook, skills, tools and places", 2),
            rule("rights", "What gives rights", "Mandates, plugins and keys", 3),
            rule("decided", "Approving, and moving what a person approved", "An agent can suggest a newer version. It counts only after a yes", 4),
            rule("waits", "Work that waits for a person", "Answering it, skipping a step, or stopping a run", 5),
        )
        val groups = trustRuleGroups(rules)
        assertEquals(5, groups.size)
        assertEquals(listOf("rules", "agents", "rights", "decided", "waits"), groups.map { it.about })
        assertEquals(listOf(2, 1, 1, 1, 1), groups.map { it.rules.size })
        assertEquals("The rules we work by", groups[0].aboutName)
        assertEquals("The handbook, policies, playbooks and how we work", groups[0].aboutSays)
        assertEquals("Work that waits for a person", groups[4].aboutName)
        // Server order is kept inside and across groups.
        assertEquals(listOf("Sentence 0 needs needs.", "Sentence 1 needs needs."), groups[0].rules.map { it.sentence })
    }

    @Test
    fun laterSameAboutStaysSeparateAndBlankNameFallsBackToAbout() {
        val groups = trustRuleGroups(listOf(rule("rules"), rule("agents"), rule("rules")))
        assertEquals(3, groups.size)
        assertEquals(listOf("rules", "agents", "rules"), groups.map { it.about })
        // aboutName blank -> raw about; aboutSays kept as given (empty allowed).
        val fallback = trustRuleGroups(listOf(TrustRuleItem("custom", "", "", "w", "n", "Custom words needs n.")))
        assertEquals("custom", fallback[0].aboutName)
        assertEquals("", fallback[0].aboutSays)
        assertTrue(trustRuleGroups(emptyList()).isEmpty())
    }
}
