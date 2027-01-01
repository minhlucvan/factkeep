package dev.factkeep.mobile.mvp.core

import org.json.JSONObject

/**
 * The contract events from mobile/mvp/CONTRACT.md. Each event serialises to the exact JSON the
 * Rust core expects (camelCase `type` tag); the same JSON is what the Rust core receives through
 * the UniFFI-generated bindings.
 */
sealed interface AppEvent {
    val type: String
    fun toJson(): String

    data class Tab(val tab: String) : AppEvent {
        override val type: String = "tab"
        override fun toJson(): String = JSONObject().put("type", type).put("tab", tab).toString()
    }

    data class SelectDay(val index: Int) : AppEvent {
        override val type: String = "selectDay"
        override fun toJson(): String = JSONObject().put("type", type).put("index", index).toString()
    }

    data class OpenItem(val id: String) : AppEvent {
        override val type: String = "openItem"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).toString()
    }

    data class OpenPage(val id: String) : AppEvent {
        override val type: String = "openPage"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).toString()
    }

    data object Back : AppEvent {
        override val type: String = "back"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    data class Approve(val id: String) : AppEvent {
        override val type: String = "approve"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).toString()
    }

    data class Refuse(val id: String) : AppEvent {
        override val type: String = "refuse"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).toString()
    }

    data class Later(val id: String) : AppEvent {
        override val type: String = "later"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).toString()
    }

    data class SavePage(val title: String, val body: String) : AppEvent {
        override val type: String = "savePage"
        override fun toJson(): String = JSONObject().put("type", type).put("title", title).put("body", body).toString()
    }

    data object ClearToast : AppEvent {
        override val type: String = "clearToast"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    data object Reset : AppEvent {
        override val type: String = "reset"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    data object SignOut : AppEvent {
        override val type: String = "signOut"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: ask the server again (retry/reload); the live core keeps the last good data on failure. */
    data object Refresh : AppEvent {
        override val type: String = "refresh"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /**
     * Live only: refuse with the reason the server requires ("What is wrong?"). The fixture core
     * keeps the plain [Refuse] event; this one is never dispatched in fixture mode.
     */
    data class RefuseWithReason(val id: String, val reason: String) : AppEvent {
        override val type: String = "refuse"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).put("reason", reason).toString()
    }

    /** Live only: start a thread on the open page (core event `pageComment`). */
    data class PageComment(val text: String) : AppEvent {
        override val type: String = "pageComment"
        override fun toJson(): String = JSONObject().put("type", type).put("text", text).toString()
    }

    /** Live only: add a said line to a thread (core event `threadReply`). */
    data class ThreadReply(val thread: String, val text: String) : AppEvent {
        override val type: String = "threadReply"
        override fun toJson(): String = JSONObject().put("type", type).put("thread", thread).put("text", text).toString()
    }

    /** Live only: resolve a thread (core event `threadResolve`). */
    data class ThreadResolve(val thread: String) : AppEvent {
        override val type: String = "threadResolve"
        override fun toJson(): String = JSONObject().put("type", type).put("thread", thread).toString()
    }

    /** Live only: open a resolved thread again (core event `threadReopen`). */
    data class ThreadReopen(val thread: String) : AppEvent {
        override val type: String = "threadReopen"
        override fun toJson(): String = JSONObject().put("type", type).put("thread", thread).toString()
    }

    /** Live only: open the Search screen (the core ignores it unless the connection is ready). */
    data object OpenSearch : AppEvent {
        override val type: String = "openSearch"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: find pages with these words; the core trims the query and blank clears results. */
    data class Find(val query: String) : AppEvent {
        override val type: String = "find"
        override fun toJson(): String = JSONObject().put("type", type).put("query", query).toString()
    }

    /** Live only: open the Journal screen (ignored unless the connection is ready; again on Journal reloads). */
    data object OpenJournal : AppEvent {
        override val type: String = "openJournal"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: open the Graph screen (ignored unless the connection is ready; again on Graph reloads). */
    data object OpenGraph : AppEvent {
        override val type: String = "openGraph"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: open the Members screen (ignored unless the connection is ready; again on Members reloads). */
    data object OpenMembers : AppEvent {
        override val type: String = "openMembers"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: open the Trust screen (ignored unless the connection is ready; again on Trust reloads). */
    data object OpenTrust : AppEvent {
        override val type: String = "openTrust"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: open the Tasks board (the core ignores it unless ready; clears other routes). */
    data object OpenTasks : AppEvent {
        override val type: String = "openTasks"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: open one task's story from the board; [task] is the full sys/tasks/... key. */
    data class OpenTask(val task: String) : AppEvent {
        override val type: String = "openTask"
        override fun toJson(): String = JSONObject().put("type", type).put("task", task).toString()
    }

    /** Live only: open the page editor on the open page (the core fetches the raw newest page). */
    data object EditPage : AppEvent {
        override val type: String = "editPage"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: save the whole Markdown body and title (version-checked by the core with `saw`). */
    data class SaveEdit(val title: String, val body: String) : AppEvent {
        override val type: String = "saveEdit"
        override fun toJson(): String = JSONObject().put("type", type).put("title", title).put("body", body).toString()
    }

    /** Live only: leave the editor without saving (same as Back on the editor). */
    data object CancelEdit : AppEvent {
        override val type: String = "cancelEdit"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: open the Devices list from live Settings, or reload it while on Devices. */
    data object OpenDevices : AppEvent {
        override val type: String = "openDevices"
        override fun toJson(): String = JSONObject().put("type", type).toString()
    }

    /** Live only: end another key from the Devices list (the server refuses ending this session's key). */
    data class EndKey(val id: String) : AppEvent {
        override val type: String = "endKey"
        override fun toJson(): String = JSONObject().put("type", type).put("id", id).toString()
    }
}

/**
 * Parses a contract event JSON string. Returns null for unknown types, missing fields, negative
 * indexes and malformed JSON — mirroring the Rust core, which ignores events it cannot decode.
 */
fun parseEvent(json: String): AppEvent? = try {
    val o = JSONObject(json)
    when (o.optString("type")) {
        "tab" -> AppEvent.Tab(o.getString("tab"))
        "selectDay" -> AppEvent.SelectDay(o.getInt("index").also { require(it >= 0) { "index must not be negative" } })
        "openItem" -> AppEvent.OpenItem(o.getString("id"))
        "openPage" -> AppEvent.OpenPage(o.getString("id"))
        "back" -> AppEvent.Back
        "approve" -> AppEvent.Approve(o.getString("id"))
        "refuse" -> if (o.isNull("reason")) AppEvent.Refuse(o.getString("id")) else AppEvent.RefuseWithReason(o.getString("id"), o.getString("reason"))
        "later" -> AppEvent.Later(o.getString("id"))
        "savePage" -> AppEvent.SavePage(o.getString("title"), o.getString("body"))
        "clearToast" -> AppEvent.ClearToast
        "reset" -> AppEvent.Reset
        "signOut" -> AppEvent.SignOut
        "refresh", "retry" -> AppEvent.Refresh
        "pageComment" -> AppEvent.PageComment(o.getString("text"))
        "threadReply" -> AppEvent.ThreadReply(o.getString("thread"), o.getString("text"))
        "threadResolve" -> AppEvent.ThreadResolve(o.getString("thread"))
        "threadReopen" -> AppEvent.ThreadReopen(o.getString("thread"))
        "openSearch" -> AppEvent.OpenSearch
        "find" -> AppEvent.Find(o.getString("query"))
        "openJournal" -> AppEvent.OpenJournal
        "openGraph" -> AppEvent.OpenGraph
        "openMembers" -> AppEvent.OpenMembers
        "openTrust" -> AppEvent.OpenTrust
        "openTasks" -> AppEvent.OpenTasks
        "openTask" -> AppEvent.OpenTask(o.getString("task"))
        "editPage" -> AppEvent.EditPage
        "saveEdit" -> AppEvent.SaveEdit(o.getString("title"), o.getString("body"))
        "cancelEdit" -> AppEvent.CancelEdit
        "openDevices" -> AppEvent.OpenDevices
        "endKey" -> AppEvent.EndKey(o.getString("id"))
        else -> null
    }
} catch (error: Exception) {
    null
}
