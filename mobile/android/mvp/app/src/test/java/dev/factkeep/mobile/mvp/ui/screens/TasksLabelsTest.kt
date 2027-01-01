package dev.factkeep.mobile.mvp.ui.screens

import dev.factkeep.mobile.mvp.model.TaskBoardState
import dev.factkeep.mobile.mvp.model.TaskDetailState
import dev.factkeep.mobile.mvp.model.TaskGroupItem
import dev.factkeep.mobile.mvp.model.TaskLineItem
import dev.factkeep.mobile.mvp.model.TaskStepItem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pure JVM tests for the Tasks/Task row labels and copy: count text, row meta/label, whereLabel
 * tone, detail meta/place, goal paragraphs and step meta/label.
 */
class TasksLabelsTest {

    private fun line(
        key: String = "sys/tasks/a",
        title: String = "Compare the two offers",
        whereLabel: String = "To do",
        forName: String = "writer",
        askedBy: String = "You",
        pageTitle: String = "Chioggia",
        made: List<String> = emptyList(),
        madeMore: Int = 0,
        until: String = "",
    ) = TaskLineItem(key, title, "to_do", whereLabel, forName, askedBy, pageTitle, made, madeMore, until)

    private fun board(total: Int, lines: List<TaskLineItem> = listOf(line())) =
        TaskBoardState(groups = listOf(TaskGroupItem("writer", lines)), total = total, complete = true, more = false)

    private fun detail(
        forName: String = "writer",
        askedBy: String = "You",
        askedWhen: String = "just now",
        pageTitle: String = "Chioggia",
        until: String = "",
        goal: String = "",
        note: String = "",
    ) = TaskDetailState(
        key = "k", title = "T", where = "to_do", whereLabel = "To do", goal = goal,
        forName = forName, askedBy = askedBy, askedWhen = askedWhen, pageKey = "", pageTitle = pageTitle,
        until = until, note = note,
    )

    @Test
    fun countTextUsesNoTasksOneTaskAndNTasks() {
        assertEquals("No tasks", taskCountText(0))
        assertEquals("No tasks", taskCountText(-1))
        assertEquals("1 task", taskCountText(1))
        assertEquals("3 tasks", taskCountText(3))
        assertEquals("12 tasks", taskCountText(12))
        assertEquals("No tasks", tasksStatusText(null))
        assertEquals("3 tasks", tasksStatusText(board(3)))
        assertEquals("1 task", tasksStatusText(board(1)))
        // Server total wins; when it is 0 the rows shown are counted instead.
        assertEquals("2 tasks", tasksStatusText(board(0, listOf(line(), line(key = "b")))))
    }

    @Test
    fun rowMetaJoinsAskedByOnUntilMadeAndMore() {
        assertEquals("asked by You · on Chioggia", taskRowMeta(line()))
        assertEquals("asked by writer · until 2027-01-15", taskRowMeta(line(askedBy = "writer", pageTitle = "", until = "2027-01-15")))
        assertEquals(
            "asked by You · on Chioggia · made Leaflet, Price sheet · and 1 more",
            taskRowMeta(line(made = listOf("Leaflet", "Price sheet"), madeMore = 1)),
        )
        assertEquals("on Chioggia", taskRowMeta(line(askedBy = "")))
        assertEquals("and 2 more", taskRowMeta(line(askedBy = "", pageTitle = "", madeMore = 2)))
        assertEquals("", taskRowMeta(line(askedBy = "", pageTitle = "")))
        // Blank made entries are ignored; empty parts are omitted.
        assertEquals("made One", taskRowMeta(line(askedBy = "", pageTitle = "", made = listOf("One", " "))))
    }

    @Test
    fun rowLabelReadsTitleWhereAndMetaAsASentence() {
        assertEquals("Compare the two offers. To do. asked by You, on Chioggia.", taskRowLabel(line()))
        assertEquals("Check the price of Chioggia. To do. asked by writer.", taskRowLabel(line(title = "Check the price of Chioggia", askedBy = "writer", pageTitle = "")))
        assertEquals("Tidy the notes. To do.", taskRowLabel(line(title = "Tidy the notes", askedBy = "", pageTitle = "")))
        // A dotted title does not double the full stop.
        assertEquals("Do it. To do.", taskRowLabel(line(title = "Do it.", askedBy = "", pageTitle = "")))
        assertEquals("Done already. Done.", taskRowLabel(line(title = "Done already", whereLabel = "Done", askedBy = "", pageTitle = "")))
        assertEquals("", taskRowLabel(line(title = "", whereLabel = "", askedBy = "", pageTitle = "")))
    }

    @Test
    fun detailMetaAndPlaceCombineForAskedByWhenAndLocation() {
        assertEquals("For writer · asked by You, just now", taskDetailMeta(detail()))
        assertEquals("For You · asked by writer, 1 min ago", taskDetailMeta(detail(forName = "You", askedBy = "writer", askedWhen = "1 min ago")))
        assertEquals("For You · asked by writer", taskDetailMeta(detail(forName = "You", askedBy = "writer", askedWhen = "")))
        assertEquals("asked by You, just now", taskDetailMeta(detail(forName = "")))
        assertEquals("For Nobody yet", taskDetailMeta(detail(forName = "Nobody yet", askedBy = "", askedWhen = "")))
        assertEquals("asked just now", taskDetailMeta(detail(forName = "", askedBy = "", askedWhen = "just now")))
        assertEquals("", taskDetailMeta(detail(forName = "", askedBy = "", askedWhen = "")))
        // Place line: On X · until Y when both, else just the one.
        assertEquals("On Chioggia", taskDetailPlace(detail()))
        assertEquals("Until 2027-01-15", taskDetailPlace(detail(pageTitle = "", until = "2027-01-15")))
        assertEquals("On Chioggia · until 2027-01-15", taskDetailPlace(detail(until = "2027-01-15")))
        assertEquals("", taskDetailPlace(detail(pageTitle = "", until = "")))
    }

    @Test
    fun goalParagraphsSplitOnBlankLinesOnly() {
        assertEquals(
            listOf("Check both offers line by line.", "Say which one is better and why."),
            taskGoalParagraphs("Check both offers line by line.\n\nSay which one is better and why."),
        )
        assertEquals(listOf("One."), taskGoalParagraphs("  One.  "))
        // A single newline stays inside the paragraph; extra blank lines and CRLF are tolerated.
        assertEquals(listOf("First line\nsecond line", "Next."), taskGoalParagraphs("First line\nsecond line\r\n\r\nNext."))
        assertEquals(listOf("A", "B"), taskGoalParagraphs("\n\nA\n  \nB\n\n"))
        assertTrue(taskGoalParagraphs("   \n\n  ").isEmpty())
    }

    @Test
    fun stepMetaLabelAndWhereTone() {
        val started = TaskStepItem(1, "just now", "You", "started it", "")
        assertEquals("by You · just now", taskStepMeta(started))
        assertEquals("started it. by You, just now.", taskStepLabel(started))
        val answered = TaskStepItem(3, "1 min ago", "writer", "answered", "It is 50.")
        assertEquals("answered. by writer, 1 min ago.", taskStepLabel(answered))
        assertEquals("by writer · 1 min ago", taskStepMeta(answered))
        // Missing meta/action parts are omitted; an empty step has an empty label.
        assertEquals("started it.", taskStepLabel(TaskStepItem(1, "", "", "started it", "")))
        assertEquals("by writer", taskStepMeta(TaskStepItem(1, "", "writer", "took it", "")))
        assertEquals("", taskStepLabel(TaskStepItem(1, "", "", "", "")))
        // whereLabel tones: grey To do/Dropped, blue In work, yellow Waits for a yes, green Done.
        assertEquals("grey", taskWhereTone("To do"))
        assertEquals("grey", taskWhereTone("Dropped"))
        assertEquals("blue", taskWhereTone("In work"))
        assertEquals("yellow", taskWhereTone("Waits for a yes"))
        assertEquals("green", taskWhereTone("Done"))
        assertEquals("grey", taskWhereTone("Something else"))
    }
}
