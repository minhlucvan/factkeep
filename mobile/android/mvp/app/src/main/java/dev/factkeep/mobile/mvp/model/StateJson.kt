package dev.factkeep.mobile.mvp.model

import org.json.JSONArray
import org.json.JSONObject

/**
 * Decodes the JSON shapes emitted by the Rust core (serde, camelCase) and the MVP fixture.
 *
 * The same parser is used for the fixture and for every AppState JSON returned by the Rust core
 * through UniFFI, so the Kotlin model stays honest to the ABI.
 */
object StateJson {

    /** Parse `fk_app_init` / `fk_app_dispatch` / `fk_app_state` output. Throws on malformed JSON. */
    fun parseAppState(json: String): AppState {
        val o = JSONObject(json)
        return AppState(
            screen = o.getString("screen"),
            tab = o.getString("tab"),
            demo = parseDemo(o.getJSONObject("demo")),
            greeting = o.getString("greeting"),
            dateLabel = o.getString("dateLabel"),
            selectedDayIndex = o.getInt("selectedDayIndex"),
            days = o.array("days").objects().map(::parseDay),
            waiting = o.array("waiting").objects().map(::parseItem),
            waitingCount = o.optInt("waitingCount", o.array("waiting").length()),
            tasks = o.array("tasks").objects().map(::parseTask),
            news = o.array("news").objects().map(::parseNews),
            pages = o.array("pages").objects().map(::parsePage),
            item = o.optJSONObject("item")?.let(::parseItem),
            page = o.optJSONObject("page")?.let(::parsePage),
            toast = o.optJSONObject("toast")?.let { Toast(text = it.getString("text"), kind = it.getString("kind")) },
            savedStory = o.optJSONObject("savedStory")?.let(::parseSavedStory) ?: SavedStory(),
            stats = o.optJSONObject("stats")?.let(::parseStats) ?: Stats(
                waiting = o.array("waiting").length(),
                tasks = o.array("tasks").length(),
                news = o.array("news").length(),
                pages = o.array("pages").length(),
                approved = 0,
                refused = 0,
                added = 0,
            ),
            connection = o.optJSONObject("connection")?.let(::parseConnection),
            search = o.optJSONObject("search")?.let(::parseSearch),
            journal = o.optJSONObject("journal")?.let(::parseJournal),
            graph = o.optJSONObject("graph")?.let(::parseGraph),
            members = o.optJSONObject("members")?.let(::parseMembers),
            trust = o.optJSONObject("trust")?.let(::parseTrust),
            taskBoard = o.optJSONObject("taskBoard")?.let(::parseTaskBoard),
            task = o.optJSONObject("task")?.let(::parseTaskDetail),
            edit = o.optJSONObject("edit")?.let(::parseEdit),
            devices = o.optJSONObject("devices")?.let(::parseDevices),
        )
    }

    /** Parse mobile/mvp/fixture.json. Throws on malformed JSON. */
    fun parseFixture(json: String): Fixture {
        val o = JSONObject(json)
        return Fixture(
            demo = parseDemo(o.getJSONObject("demo")),
            greeting = o.getString("greeting"),
            dateLabel = o.getString("dateLabel"),
            selectedDayIndex = o.getInt("selectedDayIndex"),
            days = o.array("days").objects().map(::parseDay),
            waiting = o.array("waiting").objects().map(::parseItem),
            tasks = o.array("tasks").objects().map(::parseTask),
            news = o.array("news").objects().map(::parseNews),
            pages = o.array("pages").objects().map(::parsePage),
            savedStory = o.optJSONObject("savedStory")?.let(::parseSavedStory) ?: SavedStory(),
        )
    }

    private fun JSONObject.array(key: String): JSONArray = optJSONArray(key) ?: JSONArray()

    private fun parseDemo(o: JSONObject) = DemoInfo(
        workspace = o.getString("workspace"),
        person = o.getString("person"),
        server = o.getString("server"),
        note = o.optString("note", ""),
    )

    private fun parseDay(o: JSONObject) = Day(
        weekday = o.getString("weekday"),
        day = o.getString("day"),
        label = o.getString("label"),
        selected = o.optBoolean("selected", false),
    )

    private fun parseProperties(o: JSONObject): List<Property> =
        o.optJSONArray("properties")?.objects()?.map { Property(it.getString("name"), it.getString("value")) } ?: emptyList()

    private fun parseBody(o: JSONObject): List<String> = o.optJSONArray("body")?.strings() ?: emptyList()

    private fun parseOptionalId(o: JSONObject, key: String): String? =
        if (o.isNull(key)) null else o.optString(key).takeIf { it.isNotEmpty() }

    private fun parseItem(o: JSONObject) = ReviewItem(
        id = o.getString("id"),
        kind = o.getString("kind"),
        icon = o.getString("icon"),
        title = o.getString("title"),
        summary = o.getString("summary"),
        by = o.getString("by"),
        whenLabel = o.getString("when"),
        status = o.optString("status", "waits"),
        body = parseBody(o),
        properties = parseProperties(o),
    )

    private fun parseTask(o: JSONObject) = TaskItem(
        id = o.getString("id"),
        title = o.getString("title"),
        detail = o.optString("detail", ""),
        whenLabel = o.optString("when", ""),
        icon = o.optString("icon", "page"),
        pageId = parseOptionalId(o, "pageId"),
    )

    private fun parseNews(o: JSONObject) = NewsItem(
        id = o.getString("id"),
        title = o.getString("title"),
        summary = o.optString("summary", ""),
        whenLabel = o.optString("when", ""),
        icon = o.optString("icon", "page"),
        pageId = parseOptionalId(o, "pageId"),
    )

    private fun parsePage(o: JSONObject) = PageDoc(
        id = o.getString("id"),
        title = o.getString("title"),
        kind = o.optString("kind", "Note"),
        summary = o.optString("summary", ""),
        author = o.optString("author", ""),
        updated = o.optString("updated", ""),
        approved = o.optString("approved", "Draft"),
        properties = parseProperties(o),
        body = parseBody(o),
        comments = o.optJSONArray("comments")?.objects()?.map {
            Comment(by = it.getString("by"), whenLabel = it.getString("when"), text = it.getString("text"))
        } ?: emptyList(),
        threads = o.optJSONArray("threads")?.objects()?.map(::parseThread) ?: emptyList(),
        history = o.optJSONArray("history")?.objects()?.map {
            val version = it.optInt("version", 0)
            PageVersionItem(
                version = version,
                from = it.optInt("from", version),
                by = it.optString("by", ""),
                whenLabel = it.optString("when", ""),
                current = it.optBoolean("current", false),
                folder = it.optString("folder", ""),
            )
        } ?: emptyList(),
    )

    /** Grouped live threads: [{id, when, resolved, mayResolve, said:[{by, when, text}]}]; absent -> empty. */
    private fun parseThread(o: JSONObject) = CommentThread(
        id = o.getString("id"),
        whenLabel = o.optString("when", ""),
        resolved = o.optBoolean("resolved", false),
        mayResolve = o.optBoolean("mayResolve", false),
        said = o.optJSONArray("said")?.objects()?.map {
            Comment(by = it.getString("by"), whenLabel = it.optString("when", ""), text = it.optString("text", ""))
        } ?: emptyList(),
    )


    /** The live `devices` object: {keys:[{id,name,role,kind,made,ends,ended,you,active}], yours, complete}; absent/null -> null. */
    private fun parseDevices(o: JSONObject) = DevicesState(
        keys = o.optJSONArray("keys")?.objects()?.map(::parseDeviceKey) ?: emptyList(),
        yours = o.optString("yours", ""),
        complete = o.optBoolean("complete", true),
    )

    private fun parseDeviceKey(o: JSONObject) = DeviceKeyItem(
        id = o.optString("id", ""),
        name = o.optString("name", ""),
        role = o.optString("role", ""),
        kind = o.optString("kind", ""),
        made = o.optString("made", ""),
        ends = o.optString("ends", ""),
        ended = o.optString("ended", ""),
        you = o.optBoolean("you", false),
        active = o.optBoolean("active", false),
    )

    private fun parseSavedStory(o: JSONObject) = SavedStory(
        approved = o.optInt("approved", 0),
        refused = o.optInt("refused", 0),
        added = o.optInt("added", 0),
        note = o.optString("note", ""),
    )

    private fun parseStats(o: JSONObject) = Stats(
        waiting = o.optInt("waiting", 0),
        tasks = o.optInt("tasks", 0),
        news = o.optInt("news", 0),
        pages = o.optInt("pages", 0),
        approved = o.optInt("approved", 0),
        refused = o.optInt("refused", 0),
        added = o.optInt("added", 0),
    )

    private fun parseConnectionError(o: JSONObject) = ConnectionError(
        kind = o.optString("kind", "server"),
        code = parseOptionalId(o, "code"),
        message = o.optString("message", ""),
        retryable = o.optBoolean("retryable", false),
    )

    /** The live `search` object: {query, results:[{key,title,line,by,when}], total, complete}; absent/null -> null. */
    private fun parseSearch(o: JSONObject) = SearchState(
        query = o.optString("query", ""),
        results = o.optJSONArray("results")?.objects()?.map {
            SearchResultItem(
                key = it.getString("key"),
                title = it.optString("title", ""),
                line = it.optString("line", ""),
                by = it.optString("by", ""),
                whenLabel = it.optString("when", ""),
            )
        } ?: emptyList(),
        total = o.optLong("total", 0L),
        complete = o.optBoolean("complete", true),
    )

    /**
     * The live `journal` object: {entries:[{id,when,day,sentence,act,by,title,pageKey}], complete};
     * absent/null -> null. Entries keep server order (newest first); `when` -> whenLabel.
     */
    private fun parseJournal(o: JSONObject) = JournalState(
        entries = o.optJSONArray("entries")?.objects()?.map {
            JournalEntryItem(
                id = it.getString("id"),
                whenLabel = it.optString("when", ""),
                day = it.optString("day", ""),
                sentence = it.optString("sentence", ""),
                act = it.optString("act", ""),
                by = it.optString("by", ""),
                title = it.optString("title", ""),
                pageKey = it.optString("pageKey", ""),
            )
        } ?: emptyList(),
        complete = o.optBoolean("complete", true),
    )

    /**
     * The live `graph` object: {things:[{key,title,kind,place,standing,value,pageKey}],
     * lines:[{id,sentence,kind,fromKey,fromTitle,toKey,toTitle,behind}], total, complete};
     * absent/null -> null. Server order is kept for both lists.
     */
    private fun parseGraph(o: JSONObject) = GraphState(
        things = o.optJSONArray("things")?.objects()?.map {
            GraphThingItem(
                key = it.optString("key", ""),
                title = it.optString("title", ""),
                kind = it.optString("kind", ""),
                place = it.optString("place", ""),
                standing = it.optString("standing", ""),
                value = it.optString("value", ""),
                pageKey = it.optString("pageKey", ""),
            )
        } ?: emptyList(),
        lines = o.optJSONArray("lines")?.objects()?.map {
            GraphLineItem(
                id = it.optString("id", ""),
                sentence = it.optString("sentence", ""),
                kind = it.optString("kind", ""),
                fromKey = it.optString("fromKey", ""),
                fromTitle = it.optString("fromTitle", ""),
                toKey = it.optString("toKey", ""),
                toTitle = it.optString("toTitle", ""),
                behind = it.optBoolean("behind", false),
            )
        } ?: emptyList(),
        total = o.optLong("total", 0L),
        complete = o.optBoolean("complete", true),
    )

    /**
     * The live `members` object: {members:[{key,name,kind,role,may,you,stands,place,quiet,byHand,heard}],
     * complete}; absent/null -> null. The core already sorts people first then agents; order is kept.
     */
    private fun parseMembers(o: JSONObject) = MembersState(
        members = o.optJSONArray("members")?.objects()?.map {
            MemberItem(
                key = it.optString("key", ""),
                name = it.optString("name", ""),
                kind = it.optString("kind", ""),
                role = it.optString("role", ""),
                may = it.optString("may", ""),
                you = it.optBoolean("you", false),
                stands = it.optString("stands", ""),
                place = it.optString("place", ""),
                quiet = it.optBoolean("quiet", false),
                byHand = it.optBoolean("byHand", false),
                heard = it.optString("heard", ""),
            )
        } ?: emptyList(),
        complete = o.optBoolean("complete", true),
    )

    /**
     * The live `trust` object: {approvers, policies, waiting, rules, more, complete}; absent/null ->
     * null. Every list keeps server order; `when` -> whenLabel; `onlyFor` is a list of raw words.
     */
    private fun parseTrust(o: JSONObject) = TrustState(
        approvers = o.optJSONArray("approvers")?.strings() ?: emptyList(),
        policies = o.optJSONArray("policies")?.objects()?.map {
            TrustPolicyItem(
                key = it.optString("key", ""),
                title = it.optString("title", ""),
                stands = it.optString("stands", ""),
                standsLabel = it.optString("standsLabel", ""),
                approvedBy = it.optString("approvedBy", ""),
                whenLabel = it.optString("when", ""),
                onlyFor = it.optJSONArray("onlyFor")?.strings() ?: emptyList(),
            )
        } ?: emptyList(),
        waiting = o.optJSONArray("waiting")?.objects()?.map {
            TrustWaitingItem(
                key = it.optString("key", ""),
                title = it.optString("title", ""),
                sentence = it.optString("sentence", ""),
                whenLabel = it.optString("when", ""),
                newer = it.optBoolean("newer", false),
                trashed = it.optBoolean("trashed", false),
            )
        } ?: emptyList(),
        rules = o.optJSONArray("rules")?.objects()?.map {
            TrustRuleItem(
                about = it.optString("about", ""),
                aboutName = it.optString("aboutName", ""),
                aboutSays = it.optString("aboutSays", ""),
                words = it.optString("words", ""),
                needs = it.optString("needs", ""),
                sentence = it.optString("sentence", ""),
            )
        } ?: emptyList(),
        more = o.optLong("more", 0L),
        complete = o.optBoolean("complete", true),
    )

    /**
     * The live `taskBoard` object: {groups:[{name, lines:[{key,title,where,whereLabel,forName,askedBy,
     * pageTitle,made:[title],madeMore,until}]}], total, complete, more}; absent/null -> null.
     */
    private fun parseTaskBoard(o: JSONObject) = TaskBoardState(
        groups = o.optJSONArray("groups")?.objects()?.map { group ->
            TaskGroupItem(
                name = group.optString("name", ""),
                lines = group.optJSONArray("lines")?.objects()?.map(::parseTaskLine) ?: emptyList(),
            )
        } ?: emptyList(),
        total = o.optInt("total", 0),
        complete = o.optBoolean("complete", true),
        more = o.optBoolean("more", false),
    )

    private fun parseTaskLine(o: JSONObject) = TaskLineItem(
        key = o.optString("key", ""),
        title = o.optString("title", ""),
        where = o.optString("where", ""),
        whereLabel = o.optString("whereLabel", ""),
        forName = o.optString("forName", ""),
        askedBy = o.optString("askedBy", ""),
        pageTitle = o.optString("pageTitle", ""),
        made = o.optJSONArray("made")?.strings() ?: emptyList(),
        madeMore = o.optInt("madeMore", 0),
        until = o.optString("until", ""),
    )

    private fun parseTaskRefs(o: JSONObject, key: String): List<TaskRefItem> =
        o.optJSONArray(key)?.objects()?.map {
            TaskRefItem(key = it.optString("key", ""), title = it.optString("title", ""))
        } ?: emptyList()

    /**
     * The live `task` detail: {key,title,where,whereLabel,goal,forName,askedBy,askedWhen,pageKey,
     * pageTitle,until,note, made/blockedBy/needsYes/missing:[{key,title}], steps:[{version,when,
     * byName,action,words}]}; absent/null -> null. `when` -> whenLabel; missing arrays -> empty.
     */
    private fun parseTaskDetail(o: JSONObject) = TaskDetailState(
        key = o.optString("key", ""),
        title = o.optString("title", ""),
        where = o.optString("where", ""),
        whereLabel = o.optString("whereLabel", ""),
        goal = o.optString("goal", ""),
        forName = o.optString("forName", ""),
        askedBy = o.optString("askedBy", ""),
        askedWhen = o.optString("askedWhen", ""),
        pageKey = o.optString("pageKey", ""),
        pageTitle = o.optString("pageTitle", ""),
        until = o.optString("until", ""),
        note = o.optString("note", ""),
        made = parseTaskRefs(o, "made"),
        blockedBy = parseTaskRefs(o, "blockedBy"),
        needsYes = parseTaskRefs(o, "needsYes"),
        missing = parseTaskRefs(o, "missing"),
        steps = o.optJSONArray("steps")?.objects()?.map {
            TaskStepItem(
                version = it.optInt("version", 0),
                whenLabel = it.optString("when", ""),
                byName = it.optString("byName", ""),
                action = it.optString("action", ""),
                words = it.optString("words", ""),
            )
        } ?: emptyList(),
    )

    /** The live `edit` object: {key, title, body, version}; absent/null -> null. Tolerant of missing fields. */
    private fun parseEdit(o: JSONObject) = PageEditState(
        key = o.optString("key", ""),
        title = o.optString("title", ""),
        body = o.optString("body", ""),
        version = o.optInt("version", 0),
    )

    /** The live connection object from mobile/live (camelCase, nullable fields are null when absent). */
    private fun parseConnection(o: JSONObject) = Connection(
        mode = o.optString("mode", "live"),
        status = o.optString("status", "loading"),
        address = o.optString("address", ""),
        user = parseOptionalId(o, "user"),
        workspace = parseOptionalId(o, "workspace"),
        role = parseOptionalId(o, "role"),
        pending = o.optBoolean("pending", false),
        error = o.optJSONObject("error")?.let(::parseConnectionError),
        retryable = o.optBoolean("retryable", false),
        upto = o.optLong("upto", 0L),
        lastSync = parseOptionalId(o, "lastSync"),
    )
}

private fun JSONArray.objects(): List<JSONObject> = (0 until length()).map { getJSONObject(it) }

private fun JSONArray.strings(): List<String> = (0 until length()).map { getString(it) }
