package dev.factkeep.mobile.mvp.ui.tree

import org.json.JSONArray
import org.json.JSONObject

/**
 * Decoder for the Rust UiTree JSON (mobile/core/src/headless.rs, schema 1; golden fixtures in
 * mobile/core/tests/golden). The tree is the semantic description of a screen: topbar, tools,
 * banner, body nodes, overlay (ignored by the P2a shell), tabbar and tree-level a11y.
 *
 * Tolerant by design: unknown fields are ignored, missing optional fields take defaults and a
 * malformed tree yields null so the host can fall back to the legacy screen. A screen that is not
 * migrated returns {schema:1, screen:..., renderer:"legacy"}; parse returns null for that shape.
 */
data class UiAction(val id: String, val params: Map<String, Any?> = emptyMap()) {
    fun string(key: String): String? = params[key] as? String
    fun int(key: String): Int? = (params[key] as? Number)?.toInt()
}

data class UiA11y(
    val label: String? = null,
    val hint: String? = null,
    val value: String? = null,
    val role: String? = null,
    val selected: Boolean? = null,
    val disabled: Boolean? = null,
)

data class UiChipData(val id: String = "", val text: String = "", val tone: String? = null, val icon: String? = null)

data class UiButtonData(
    val id: String = "",
    val title: String = "",
    val variant: String = "secondary",
    val icon: String? = null,
    val enabled: Boolean = true,
    val busy: Boolean = false,
    val action: UiAction? = null,
    val a11y: UiA11y? = null,
)

data class UiTrailingData(val kind: String = "", val button: UiButtonData? = null)

data class UiIconButtonData(
    val id: String = "",
    val icon: String = "back",
    val label: String = "",
    val enabled: Boolean = true,
    val action: UiAction? = null,
    val a11y: UiA11y? = null,
)

data class UiToolData(
    val id: String = "",
    val label: String = "",
    val icon: String = "search",
    val enabled: Boolean = true,
    val action: UiAction? = null,
)

data class UiBannerData(val kind: String = "info", val text: String = "", val action: UiAction? = null)

data class UiTabbarData(val selected: String = "today", val badge: Int? = null)

data class UiDayData(
    val id: String = "",
    val index: Int = 0,
    val weekday: String = "",
    val day: String = "",
    val label: String = "",
    val selected: Boolean = false,
    val action: UiAction? = null,
    val a11y: UiA11y? = null,
)

data class UiTopbarData(
    val title: String = "",
    val back: UiIconButtonData? = null,
    val actions: List<UiIconButtonData> = emptyList(),
)

data class UiPropertyRowData(val icon: String? = null, val label: String = "", val value: String = "", val trailing: UiChipData? = null)

data class UiStatData(val label: String = "", val value: String = "")

data class UiDialogButtonData(val id: String = "", val label: String = "", val icon: String? = null, val tone: String? = null, val action: UiAction? = null)

data class UiDialogData(
    val id: String = "",
    val kind: String = "confirm",
    val presentation: String = "alert",
    val title: String = "",
    val message: String = "",
    val confirm: UiDialogButtonData? = null,
    val cancel: UiDialogButtonData? = null,
)

data class UiToastData(val kind: String = "info", val text: String = "")

data class UiOverlayData(val dialog: UiDialogData? = null, val toast: UiToastData? = null)

/**
 * One semantic node. Flexible on purpose: every kind shares the same optional fields, so a new
 * node field from the core never breaks decoding. Nodes used by Today/Devices: heading, text,
 * dayStrip, section, card, row, chevron/divider, keyPill, chip, button, iconButton, emptyState.
 */
data class UiNode(
    val kind: String,
    val id: String = "",
    val role: String? = null,
    val text: String? = null,
    val tone: String? = null,
    val icon: String? = null,
    val label: String? = null,
    val title: String? = null,
    val summary: String? = null,
    val meta: String? = null,
    val chips: List<UiChipData> = emptyList(),
    val trailing: UiTrailingData? = null,
    val rowKind: String? = null,
    val enabled: Boolean = true,
    val busy: Boolean = false,
    val action: UiAction? = null,
    val a11y: UiA11y? = null,
    val body: List<UiNode> = emptyList(),
    val days: List<UiDayData> = emptyList(),
    val button: UiButtonData? = null,
    val variant: String? = null,
    val count: Int? = null,
    val value: String? = null,
    val message: String? = null,
    val avatar: String? = null,
    val columns: Int? = null,
    val stats: List<UiStatData> = emptyList(),
    val rows: List<UiPropertyRowData> = emptyList(),
    val input: String? = null,
    val placeholder: String? = null,
    val helper: String? = null,
    val error: String? = null,
)

/** The screen tree. [overlay] is decoded for completeness but ignored by the P2a shell. */
data class UiTree(
    val schema: Int = 1,
    val screen: String = "",
    val title: String = "",
    val topbar: UiTopbarData = UiTopbarData(),
    val tools: List<UiToolData> = emptyList(),
    val banner: UiBannerData? = null,
    val body: List<UiNode> = emptyList(),
    val overlay: UiOverlayData? = null,
    val tabbar: UiTabbarData? = null,
    val announce: String? = null,
    val renderer: String? = null,
)

/** The tree read from the core plus the core revision it was read at (for listener wake proof). */
data class UiTreeSnapshot(val tree: UiTree, val revision: Long)

object UiTreeJson {

    /** Parse the golden-shaped tree; null for the legacy shape, a malformed tree or another schema. */
    fun parse(json: String?): UiTree? {
        if (json.isNullOrBlank()) return null
        return try {
            val o = JSONObject(json)
            if (o.optString("renderer") == "legacy") return null
            if (!o.has("topbar") || !o.has("body")) return null
            val schema = if (o.has("schema") && !o.isNull("schema")) o.optInt("schema", 1) else 1
            if (schema != 1) return null
            val topbar = parseTopbar(o.optJSONObject("topbar")) ?: return null
            UiTree(
                schema = schema,
                screen = optStr(o, "screen") ?: "",
                title = optStr(o, "title") ?: topbar.title,
                topbar = topbar,
                tools = parseTools(o.optJSONArray("tools")),
                banner = o.optJSONObject("banner")?.let { parseBanner(it) },
                body = parseNodes(o.optJSONArray("body")),
                overlay = o.optJSONObject("overlay")?.let { parseOverlay(it) },
                tabbar = o.optJSONObject("tabbar")?.let { t ->
                    UiTabbarData(
                        selected = optStr(t, "selected") ?: "today",
                        badge = if (t.has("badge") && !t.isNull("badge")) t.optInt("badge") else null,
                    )
                },
                announce = o.optJSONObject("a11y")?.let { optStr(it, "announce") },
                renderer = optStr(o, "renderer"),
            )
        } catch (error: Exception) {
            null
        }
    }

    /** True when the JSON is the non-migrated marker {schema, screen, renderer:"legacy"}. */
    fun isLegacy(json: String?): Boolean = try {
        json != null && JSONObject(json).optString("renderer") == "legacy"
    } catch (error: Exception) {
        false
    }

    private fun parseTopbar(o: JSONObject?): UiTopbarData? {
        if (o == null) return null
        return UiTopbarData(
            title = optStr(o, "title") ?: "",
            back = o.optJSONObject("back")?.let { parseIconButton(it) },
            actions = parseArray(o.optJSONArray("actions")) { parseIconButton(it) },
        )
    }

    private fun parseTools(arr: JSONArray?): List<UiToolData> = parseArray(arr) { o ->
        UiToolData(
            id = optStr(o, "id") ?: "",
            label = optStr(o, "label") ?: "",
            icon = optStr(o, "icon") ?: "search",
            enabled = optBool(o, "enabled") ?: true,
            action = parseAction(o.optJSONObject("action")),
        )
    }

    private fun parseBanner(o: JSONObject): UiBannerData = UiBannerData(
        kind = optStr(o, "kind") ?: "info",
        text = optStr(o, "text") ?: "",
        action = parseAction(o.optJSONObject("action")),
    )

    private fun parseOverlay(o: JSONObject): UiOverlayData = UiOverlayData(
        dialog = o.optJSONObject("dialog")?.let { d ->
            UiDialogData(
                id = optStr(d, "id") ?: "",
                kind = optStr(d, "kind") ?: "confirm",
                presentation = optStr(d, "presentation") ?: "alert",
                title = optStr(d, "title") ?: "",
                message = optStr(d, "message") ?: "",
                confirm = d.optJSONObject("confirm")?.let { parseDialogButton(it) },
                cancel = d.optJSONObject("cancel")?.let { parseDialogButton(it) },
            )
        },
        toast = o.optJSONObject("toast")?.let { t -> UiToastData(kind = optStr(t, "kind") ?: "info", text = optStr(t, "text") ?: "") },
    )

    private fun parseDialogButton(o: JSONObject): UiDialogButtonData = UiDialogButtonData(
        id = optStr(o, "id") ?: "",
        label = optStr(o, "label") ?: "",
        icon = optStr(o, "icon"),
        tone = optStr(o, "tone"),
        action = parseAction(o.optJSONObject("action")),
    )

    private fun parseNodes(arr: JSONArray?): List<UiNode> = parseArray(arr) { parseNode(it) }

    private fun parseNode(o: JSONObject): UiNode {
        val kind = optStr(o, "kind") ?: "unknown"
        return UiNode(
            kind = kind,
            id = optStr(o, "id") ?: "",
            role = optStr(o, "role"),
            text = optStr(o, "text"),
            tone = optStr(o, "tone"),
            icon = optStr(o, "icon"),
            label = optStr(o, "label"),
            title = optStr(o, "title"),
            summary = optStr(o, "summary"),
            meta = optStr(o, "meta"),
            chips = parseArray(o.optJSONArray("chips")) { parseChip(it) },
            trailing = o.optJSONObject("trailing")?.let { t ->
                UiTrailingData(kind = optStr(t, "kind") ?: "", button = t.optJSONObject("button")?.let { parseButton(it) })
            },
            rowKind = optStr(o, "rowKind"),
            enabled = optBool(o, "enabled") ?: true,
            busy = optBool(o, "busy") ?: false,
            action = parseAction(o.optJSONObject("action")),
            a11y = o.optJSONObject("a11y")?.let { parseA11y(it) },
            body = parseNodes(o.optJSONArray("body")),
            days = parseArray(o.optJSONArray("days")) { parseDay(it) },
            button = o.optJSONObject("button")?.let { parseButton(it) },
            variant = optStr(o, "variant"),
            count = if (o.has("count") && !o.isNull("count")) o.optInt("count") else null,
            value = optStr(o, "value"),
            message = optStr(o, "message"),
            avatar = optStr(o, "avatar"),
            columns = if (o.has("columns") && !o.isNull("columns")) o.optInt("columns") else null,
            stats = parseArray(o.optJSONArray("items")) { s -> UiStatData(label = optStr(s, "label") ?: "", value = optStr(s, "value") ?: "") },
            rows = parseArray(o.optJSONArray("rows")) { r ->
                UiPropertyRowData(
                    icon = optStr(r, "icon"),
                    label = optStr(r, "label") ?: "",
                    value = optStr(r, "value") ?: "",
                    trailing = r.optJSONObject("trailing")?.let { parseChip(it) },
                )
            },
            input = optStr(o, "input"),
            placeholder = optStr(o, "placeholder"),
            helper = optStr(o, "helper"),
            error = optStr(o, "error"),
        )
    }

    private fun parseChip(o: JSONObject): UiChipData = UiChipData(
        id = optStr(o, "id") ?: "",
        text = optStr(o, "text") ?: "",
        tone = optStr(o, "tone"),
        icon = optStr(o, "icon"),
    )

    private fun parseDay(o: JSONObject): UiDayData = UiDayData(
        id = optStr(o, "id") ?: "",
        index = o.optInt("index", 0),
        weekday = optStr(o, "weekday") ?: "",
        day = optStr(o, "day") ?: "",
        label = optStr(o, "label") ?: "",
        selected = optBool(o, "selected") ?: false,
        action = parseAction(o.optJSONObject("action")),
        a11y = o.optJSONObject("a11y")?.let { parseA11y(it) },
    )

    private fun parseButton(o: JSONObject): UiButtonData = UiButtonData(
        id = optStr(o, "id") ?: "",
        title = optStr(o, "title") ?: "",
        variant = optStr(o, "variant") ?: "secondary",
        icon = optStr(o, "icon"),
        enabled = optBool(o, "enabled") ?: true,
        busy = optBool(o, "busy") ?: false,
        action = parseAction(o.optJSONObject("action")),
        a11y = o.optJSONObject("a11y")?.let { parseA11y(it) },
    )

    private fun parseIconButton(o: JSONObject): UiIconButtonData = UiIconButtonData(
        id = optStr(o, "id") ?: "",
        icon = optStr(o, "icon") ?: "back",
        label = optStr(o, "label") ?: "",
        enabled = optBool(o, "enabled") ?: true,
        action = parseAction(o.optJSONObject("action")),
        a11y = o.optJSONObject("a11y")?.let { parseA11y(it) },
    )

    private fun parseA11y(o: JSONObject): UiA11y = UiA11y(
        label = optStr(o, "label"),
        hint = optStr(o, "hint"),
        value = optStr(o, "value"),
        role = optStr(o, "role"),
        selected = optBool(o, "selected"),
        disabled = optBool(o, "disabled"),
    )

    private fun parseAction(o: JSONObject?): UiAction? {
        if (o == null) return null
        val id = optStr(o, "id") ?: return null
        if (id.isBlank()) return null
        val params = LinkedHashMap<String, Any?>()
        val p = o.optJSONObject("params")
        if (p != null) {
            val keys = p.keys()
            while (keys.hasNext()) {
                val key = keys.next()
                val v = p.opt(key)
                params[key] = when (v) {
                    null, JSONObject.NULL -> null
                    is String, is Boolean, is Int, is Long, is Double -> v
                    else -> v.toString()
                }
            }
        }
        return UiAction(id, params)
    }

    private fun <T> parseArray(arr: JSONArray?, map: (JSONObject) -> T): List<T> {
        if (arr == null) return emptyList()
        val out = ArrayList<T>(arr.length())
        for (i in 0 until arr.length()) {
            val item = arr.optJSONObject(i) ?: continue
            out.add(map(item))
        }
        return out
    }

    private fun optStr(o: JSONObject, key: String): String? =
        if (o.has(key) && !o.isNull(key)) o.optString(key) else null

    private fun optBool(o: JSONObject, key: String): Boolean? =
        if (o.has(key) && !o.isNull(key)) o.optBoolean(key) else null
}
