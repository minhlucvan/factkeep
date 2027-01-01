package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.core.AppEvent
import dev.factkeep.mobile.mvp.core.parseEvent
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * Pure JVM tests for the editor copy/helpers and the three editor events: "Based on version N",
 * the trimmed-title save rule, the save button/helper copy, and the exact JSON of editPage /
 * saveEdit / cancelEdit (plus parser round-trips).
 */
class EditLabelsTest {

    @Test
    fun basedOnTextUsesTheVersionTheEditorOpenedAt() {
        assertEquals("Based on version 0", editBasedOn(0))
        assertEquals("Based on version 1", editBasedOn(1))
        assertEquals("Based on version 12", editBasedOn(12))
    }

    @Test
    fun saveIsEnabledOnlyWhenTheTrimmedTitleIsNotEmpty() {
        assertEquals(false, editCanSave(""))
        assertEquals(false, editCanSave("   "))
        assertEquals(false, editCanSave("\t\n  "))
        assertEquals(true, editCanSave("Chioggia"))
        assertEquals(true, editCanSave("  Chioggia  "))
        assertEquals(true, editCanSave("How we work here"))
    }

    @Test
    fun titleIsTrimmedBeforeItIsSent() {
        assertEquals("Chioggia", editTitleToSave("  Chioggia  "))
        assertEquals("How we work here", editTitleToSave("How we work here"))
        assertEquals("A  title  with spaces", editTitleToSave("\tA  title  with spaces\n"))
        assertEquals("", editTitleToSave("   "))
    }

    @Test
    fun saveButtonAndHelpersUseTheAgreedCopy() {
        assertEquals("Save page", editSaveButtonText(false))
        assertEquals("Saving…", editSaveButtonText(true))
        assertEquals("The body is Markdown. Every save keeps an older version.", EDIT_BODY_HELPER)
        assertNull("no title hint once there is a title", editTitleHelper("Chioggia"))
        assertEquals("Add a title to save.", editTitleHelper(""))
        assertEquals("Add a title to save.", editTitleHelper("   "))
    }

    @Test
    fun editPageEventSerialisesToTheExactContractJson() {
        val event = JSONObject(AppEvent.EditPage.toJson())
        assertEquals("editPage", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("editPage", AppEvent.EditPage.type)
        assertEquals(AppEvent.EditPage, parseEvent("""{"type":"editPage"}"""))
        assertEquals(AppEvent.EditPage, parseEvent(AppEvent.EditPage.toJson()))
    }

    @Test
    fun saveEditEventCarriesTrimmedTitleAndWholeBodyAndRoundTrips() {
        val title = "Chioggia"
        val body = "# Chioggia\n\nIt is sweet, salty and crisp.\n"
        val event = JSONObject(AppEvent.SaveEdit(title, body).toJson())
        assertEquals("saveEdit", event.getString("type"))
        assertEquals(title, event.getString("title"))
        assertEquals(body, event.getString("body"))
        assertEquals(3, event.length())
        assertEquals("saveEdit", AppEvent.SaveEdit(title, body).type)
        assertEquals(AppEvent.SaveEdit(title, body), parseEvent("""{"type":"saveEdit","title":"$title","body":"# Chioggia\n\nIt is sweet, salty and crisp.\n"}"""))
        assertEquals(AppEvent.SaveEdit(title, body), parseEvent(AppEvent.SaveEdit(title, body).toJson()))
        // A body may be empty; a missing title/body is not decodable and is ignored.
        assertEquals(AppEvent.SaveEdit("T", ""), parseEvent("""{"type":"saveEdit","title":"T","body":""}"""))
        assertNull(parseEvent("""{"type":"saveEdit","title":"T"}"""))
        assertNull(parseEvent("""{"type":"saveEdit","body":"x"}"""))
    }

    @Test
    fun cancelEditEventSerialisesToTheExactContractJsonAndRoundTrips() {
        val event = JSONObject(AppEvent.CancelEdit.toJson())
        assertEquals("cancelEdit", event.getString("type"))
        assertEquals(1, event.length())
        assertEquals("cancelEdit", AppEvent.CancelEdit.type)
        assertEquals(AppEvent.CancelEdit, parseEvent("""{"type":"cancelEdit"}"""))
        assertEquals(AppEvent.CancelEdit, parseEvent(AppEvent.CancelEdit.toJson()))
        // Extra members are tolerated; unknown edit-ish events are ignored.
        assertEquals(AppEvent.CancelEdit, parseEvent("""{"type":"cancelEdit","extra":1}"""))
        assertNull(parseEvent("""{"type":"edit"}"""))
    }

    @Test
    fun unknownEditorEventsAndBadJsonAreIgnored() {
        assertNull(parseEvent("""{"type":"editor","draft":{}}"""))
        assertNull(parseEvent("""{"type":"not-an-event"}"""))
        assertNull(parseEvent("not json"))
        assertNull(parseEvent("""{"type":"editPage"""))
    }
}
