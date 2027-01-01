package dev.factkeep.mobile.mvp.model

/**
 * Native mirror of the Rust `AppState` (mobile/core/src/app.rs) and the MVP fixture.
 *
 * JSON field names follow the Rust serde contract (camelCase). `whenLabel` maps the JSON key
 * `when` because `when` is a Kotlin keyword. Nothing here is UI state; the views only draw it.
 */
data class DemoInfo(
    val workspace: String,
    val person: String,
    val server: String,
    val note: String,
)

data class Day(
    val weekday: String,
    val day: String,
    val label: String,
    val selected: Boolean,
)

data class Property(val name: String, val value: String)

data class ReviewItem(
    val id: String,
    val kind: String,
    val icon: String,
    val title: String,
    val summary: String,
    val by: String,
    val whenLabel: String,
    val status: String,
    val body: List<String> = emptyList(),
    val properties: List<Property> = emptyList(),
)

data class TaskItem(
    val id: String,
    val title: String,
    val detail: String,
    val whenLabel: String,
    val icon: String,
    val pageId: String? = null,
)

data class NewsItem(
    val id: String,
    val title: String,
    val summary: String,
    val whenLabel: String,
    val icon: String,
    val pageId: String? = null,
)

data class Comment(val by: String, val whenLabel: String, val text: String)

/**
 * One live page thread (`page.threads`): open threads first, then resolved. `whenLabel` is the
 * relative label of the first said line; `mayResolve` comes from the server's `may_resolve`.
 * Fixture state carries `threads: []`, so this list is empty for fixture pages.
 */
data class CommentThread(
    val id: String,
    val whenLabel: String,
    val resolved: Boolean,
    val mayResolve: Boolean,
    val said: List<Comment> = emptyList(),
)

/**
 * One line of a live page's history (`page.history`, newest first): who saved it, when, whether it
 * is the page's current version (the version the page was read at) and the folder it came from.
 * A merged burst of same-author saves has `from < version` (the server's `from`; equal when not merged).
 */
data class PageVersionItem(
    val version: Int,
    val from: Int,
    val by: String,
    val whenLabel: String,
    val current: Boolean,
    val folder: String,
)

data class PageDoc(
    val id: String,
    val title: String,
    val kind: String,
    val summary: String,
    val author: String,
    val updated: String,
    val approved: String,
    val properties: List<Property> = emptyList(),
    val body: List<String> = emptyList(),
    val comments: List<Comment> = emptyList(),
    /** Grouped live threads; empty for fixture pages (fixture JSON has `threads: []`). */
    val threads: List<CommentThread> = emptyList(),
    /** Live page history, newest first; empty for fixture pages (fixture JSON has `history: []`). */
    val history: List<PageVersionItem> = emptyList(),
)

data class Toast(val text: String, val kind: String)

/** Typed live-connection error: kind is stable, code is the server's word, message is for people. */
data class ConnectionError(
    val kind: String,
    val code: String?,
    val message: String,
    val retryable: Boolean,
)

/**
 * The live half of the state. Absent (null) for the bundled fixture; present on every state the
 * Rust LiveApp returns. status is loading, ready, or the failure kind (signedOut, offline,
 * forbidden, invalid, version, busy, network, notFound, server). The key is never in this model.
 */
data class Connection(
    val mode: String,
    val status: String,
    val address: String,
    val user: String?,
    val workspace: String?,
    val role: String?,
    val pending: Boolean,
    val error: ConnectionError?,
    val retryable: Boolean,
    val upto: Long,
    val lastSync: String?,
)

/** One page the Search screen lists: its title, the line that matched, author and relative time (empty when unknown). */
data class SearchResultItem(
    val key: String,
    val title: String,
    val line: String,
    val by: String,
    val whenLabel: String,
)

/**
 * The live `search` object: the trimmed query that produced these results, pages in server order,
 * the server's total (it may exceed results.size) and whether the server returned everything.
 */
data class SearchState(
    val query: String,
    val results: List<SearchResultItem> = emptyList(),
    val total: Long = 0L,
    val complete: Boolean = true,
)

/**
 * One row of the live Journal (`journal.entries`): who did what in one ready sentence, the day
 * group label, and the page key to open ("" when the row has no page). `act` is the raw server act
 * (did | learned | not_sure); `by` is the display author name or "".
 */
data class JournalEntryItem(
    val id: String,
    val whenLabel: String,
    val day: String,
    val sentence: String,
    val act: String,
    val by: String,
    val title: String,
    val pageKey: String,
)

/** The live `journal` object: entries newest first (server order) and whether all of them are here. */
data class JournalState(
    val entries: List<JournalEntryItem> = emptyList(),
    val complete: Boolean = true,
)

/** One thing on the live Graph: a page, value, task, agent, person or mandate. */
data class GraphThingItem(
    val key: String,
    val title: String,
    val kind: String,
    val place: String,
    val standing: String,
    val value: String,
    val pageKey: String,
)

/** One line on the live Graph: two things connected, as a ready sentence. */
data class GraphLineItem(
    val id: String,
    val sentence: String,
    val kind: String,
    val fromKey: String,
    val fromTitle: String,
    val toKey: String,
    val toTitle: String,
    val behind: Boolean,
)

/**
 * The live `graph` object: things in server order, the lines that point at them, the server's total
 * (it may exceed things.size) and whether the server returned everything.
 */
data class GraphState(
    val things: List<GraphThingItem> = emptyList(),
    val lines: List<GraphLineItem> = emptyList(),
    val total: Long = 0L,
    val complete: Boolean = true,
)

/**
 * One row of the live Members screen: a person or an agent in the space, what they may do here
 * (`may`, web words) and what they do now (`stands`/`quiet`/`heard` for agents). `key` is the raw
 * name (people/ana, agents/writer); `you` marks the signed-in person; `byHand` is the agent's
 * by_hand flag; `heard` is the relative label of the agent's heard_at (empty when unknown).
 */
data class MemberItem(
    val key: String,
    val name: String,
    val kind: String,
    val role: String,
    val may: String,
    val you: Boolean,
    val stands: String,
    val place: String,
    val quiet: Boolean,
    val byHand: Boolean,
    val heard: String,
)

/** The live `members` object: everyone in the space (people first, then agents) and whether all are here. */
data class MembersState(
    val members: List<MemberItem> = emptyList(),
    val complete: Boolean = true,
)

/** One approved policy on the live Trust page. */
data class TrustPolicyItem(
    val key: String,
    val title: String,
    val stands: String,
    val standsLabel: String,
    val approvedBy: String,
    val whenLabel: String,
    val onlyFor: List<String> = emptyList(),
)

/** One policy waiting for a yes on the live Trust page. */
data class TrustWaitingItem(
    val key: String,
    val title: String,
    val sentence: String,
    val whenLabel: String,
    val newer: Boolean,
    val trashed: Boolean,
)

/** One fixed rule that always needs a person on the live Trust page. */
data class TrustRuleItem(
    val about: String,
    val aboutName: String,
    val aboutSays: String,
    val words: String,
    val needs: String,
    val sentence: String,
)

/**
 * The live `trust` page: who may say yes (display names), approved policies, policies waiting for a
 * yes, fixed rules that always need a person (server order), the count of further policies not
 * listed, and whether the server returned everything.
 */
data class TrustState(
    val approvers: List<String> = emptyList(),
    val policies: List<TrustPolicyItem> = emptyList(),
    val waiting: List<TrustWaitingItem> = emptyList(),
    val rules: List<TrustRuleItem> = emptyList(),
    val more: Long = 0L,
    val complete: Boolean = true,
)

/** One task row on the live Tasks board. */
data class TaskLineItem(
    val key: String,
    val title: String,
    val where: String,
    val whereLabel: String,
    val forName: String,
    val askedBy: String,
    val pageTitle: String,
    val made: List<String> = emptyList(),
    val madeMore: Int = 0,
    val until: String = "",
)

/** One group of the Tasks board (You first, then others by name, Nobody yet last); lines keep server order. */
data class TaskGroupItem(
    val name: String,
    val lines: List<TaskLineItem> = emptyList(),
)

/** The live `taskBoard` object: groups, server total, complete and whether more tasks exist than shown. */
data class TaskBoardState(
    val groups: List<TaskGroupItem> = emptyList(),
    val total: Int = 0,
    val complete: Boolean = true,
    val more: Boolean = false,
)

/** One key and the name of a task/page the task refers to. */
data class TaskRefItem(
    val key: String,
    val title: String,
)

/** One version of a task, oldest first, as "What happened" tells it. */
data class TaskStepItem(
    val version: Int,
    val whenLabel: String,
    val byName: String,
    val action: String,
    val words: String,
)

/** The live `task` detail: goal, who/where, references and the versions oldest first. */
data class TaskDetailState(
    val key: String,
    val title: String,
    val where: String,
    val whereLabel: String,
    val goal: String,
    val forName: String,
    val askedBy: String,
    val askedWhen: String,
    val pageKey: String,
    val pageTitle: String,
    val until: String,
    val note: String,
    val made: List<TaskRefItem> = emptyList(),
    val blockedBy: List<TaskRefItem> = emptyList(),
    val needsYes: List<TaskRefItem> = emptyList(),
    val missing: List<TaskRefItem> = emptyList(),
    val steps: List<TaskStepItem> = emptyList(),
)

/**
 * The live editor state (`edit`): the page key, its title, the raw stored Markdown body and the
 * version the editor was opened at (sent as `saw`). The draft itself lives in the Edit screen.
 */
data class PageEditState(
    val key: String,
    val title: String,
    val body: String,
    val version: Int,
)

data class SavedStory(
    val approved: Int = 0,
    val refused: Int = 0,
    val added: Int = 0,
    val note: String = "",
)

data class Stats(
    val waiting: Int,
    val tasks: Int,
    val news: Int,
    val pages: Int,
    val approved: Int,
    val refused: Int,
    val added: Int,
)

/** The whole view model the native shells draw. Field-for-field the Rust `AppState` JSON. */
data class AppState(
    val screen: String,
    val tab: String,
    val demo: DemoInfo,
    val greeting: String,
    val dateLabel: String,
    val selectedDayIndex: Int,
    val days: List<Day>,
    val waiting: List<ReviewItem>,
    val waitingCount: Int,
    val tasks: List<TaskItem>,
    val news: List<NewsItem>,
    val pages: List<PageDoc>,
    val item: ReviewItem?,
    val page: PageDoc?,
    val toast: Toast?,
    val savedStory: SavedStory,
    val stats: Stats,
    /** Live connection data; null for the fixture core (fixture JSON has no such key). */
    val connection: Connection? = null,
    /** Live search state; null for the fixture core and before the Search screen has been opened. */
    val search: SearchState? = null,
    /** Live journal state; null for the fixture core and whenever the Journal is not open. */
    val journal: JournalState? = null,
    /** Live graph state; null for the fixture core and whenever the Graph is not open. */
    val graph: GraphState? = null,
    /** Live members state; null for the fixture core and whenever the Members screen is not open. */
    val members: MembersState? = null,
    /** Live trust state; null for the fixture core and whenever the Trust screen is not open. */
    val trust: TrustState? = null,
    /** Live tasks board; null for the fixture core and whenever the Tasks list is not open. */
    val taskBoard: TaskBoardState? = null,
    /** Live task detail; null for the fixture core and whenever a task is not open. */
    val task: TaskDetailState? = null,
    /** Live page editor state; null for the fixture core and whenever the editor is not open. */
    val edit: PageEditState? = null,
    /** Live Devices list; null for the fixture core and whenever the Devices screen is not open. */
    val devices: DevicesState? = null,
)

/** One key in the live Devices list (`devices.keys`), as the core maps /v1/keys. */
data class DeviceKeyItem(
    val id: String,
    val name: String,
    val role: String,
    val kind: String,
    val made: String,
    val ends: String,
    val ended: String,
    val you: Boolean,
    val active: Boolean,
)

/** The live Devices list (`devices`): every key (this device first), the session's key id, complete. */
data class DevicesState(
    val keys: List<DeviceKeyItem>,
    val yours: String,
    val complete: Boolean,
)

/** The shape of mobile/mvp/fixture.json (the fields the core derives its initial state from). */
data class Fixture(
    val demo: DemoInfo,
    val greeting: String,
    val dateLabel: String,
    val selectedDayIndex: Int,
    val days: List<Day>,
    val waiting: List<ReviewItem>,
    val tasks: List<TaskItem>,
    val news: List<NewsItem>,
    val pages: List<PageDoc>,
    val savedStory: SavedStory,
)
