import Foundation

// Round 20 — UiTree decoder (architecture §10; mobile/core/src/headless.rs; golden JSON under
// mobile/core/tests/golden/). The Rust core is the source of truth: schema 1, screen id, title,
// topbar, optional banner/tools/overlay/tabbar/a11y and a body of semantic UiNodes.
// Tolerant Codable: unknown fields are ignored and every field beyond schema/screen is
// optional, so a future additive tree still decodes. Overlay dialog/toast are decoded but
// ignored by the renderer (P2a: dialogs/toasts stay shell-native).

/// One action intent: id + arbitrary JSON params (string/int/bool mostly).
struct UiAction: Decodable, Equatable {
    let id: String
    let params: [String: UiParam]

    init(id: String, params: [String: UiParam] = [:]) {
        self.id = id
        self.params = params
    }

    private enum CodingKeys: String, CodingKey { case id, params }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = (try? c.decode(String.self, forKey: .id)) ?? ""
        params = (try? c.decode([String: UiParam].self, forKey: .params)) ?? [:]
    }

    func string(_ key: String) -> String? {
        if case .string(let s)? = params[key] { return s }
        if case .int(let i)? = params[key] { return String(i) }
        return nil
    }

    func int(_ key: String) -> Int? {
        if case .int(let i)? = params[key] { return i }
        if case .string(let s)? = params[key] { return Int(s) }
        return nil
    }
}

/// A tolerant JSON scalar/object param.
enum UiParam: Decodable, Equatable {
    case string(String)
    case int(Int)
    case double(Double)
    case bool(Bool)
    case null
    case other

    init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        if c.decodeNil() { self = .null; return }
        if let b = try? c.decode(Bool.self) { self = .bool(b); return }
        if let i = try? c.decode(Int.self) { self = .int(i); return }
        if let d = try? c.decode(Double.self) { self = .double(d); return }
        if let s = try? c.decode(String.self) { self = .string(s); return }
        self = .other
    }
}

/// A JSON object with unknown keys, used to disambiguate a node's "action" key: section/row
/// actions are {id, params}; the empty-state "action" is a full button ({title, variant, ...}).
private struct UiAnyKey: CodingKey {
    var stringValue: String
    var intValue: Int?
    init(_ string: String) { stringValue = string; intValue = nil }
    init?(stringValue: String) { self.stringValue = stringValue; self.intValue = nil }
    init?(intValue: Int) { self.stringValue = "\(intValue)"; self.intValue = intValue }
}

enum UiActionOrButton: Decodable {
    case action(UiAction)
    case button(UiButton)

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: UiAnyKey.self)
        if c.contains(UiAnyKey("params")) || !(c.contains(UiAnyKey("variant")) || c.contains(UiAnyKey("title"))) {
            self = .action(try UiAction(from: decoder))
        } else {
            self = .button(try UiButton(from: decoder))
        }
    }
}

struct UiTree: Decodable, Equatable {
    let schema: Int?
    let screen: String?
    let title: String?
    /// "legacy" for screens not migrated (the renderer falls back to the legacy view).
    let renderer: String?
    let topbar: UiTopbar?
    let banner: UiBanner?
    let tools: [UiTool]?
    let body: [UiNode]?
    let overlay: UiOverlay?
    let tabbar: UiTabbar?
    let a11y: UiTreeA11y?
}

struct UiTopbar: Decodable, Equatable {
    let title: String?
    let back: UiIconButton?
    let actions: [UiIconButton]?
}

struct UiBanner: Decodable, Equatable {
    let kind: String?
    let text: String?
    let action: UiAction?
}

struct UiTool: Decodable, Equatable {
    let id: String?
    let label: String?
    let icon: String?
    let enabled: Bool?
    let action: UiAction?
}

struct UiTabbar: Decodable, Equatable {
    let selected: String?
    let badge: Int?
}

struct UiTreeA11y: Decodable, Equatable {
    let announce: String?
}

struct UiA11y: Decodable, Equatable {
    let label: String?
    let hint: String?
    let value: String?
    let role: String?
    let selected: Bool?
    let disabled: Bool?
}

struct UiChip: Decodable, Equatable {
    let id: String?
    let text: String?
    let tone: String?
    let icon: String?
}

struct UiTrailing: Decodable, Equatable {
    let kind: String?
    let button: UiButton?
}

struct UiButton: Decodable, Equatable {
    let id: String?
    let title: String?
    let variant: String?
    let icon: String?
    let enabled: Bool?
    let busy: Bool?
    let action: UiAction?
    let a11y: UiA11y?
}

struct UiIconButton: Decodable, Equatable {
    let id: String?
    let icon: String?
    let label: String?
    let enabled: Bool?
    let action: UiAction?
    let a11y: UiA11y?
}

struct UiDay: Decodable, Equatable {
    let id: String?
    let index: Int?
    let weekday: String?
    let day: String?
    let label: String?
    let selected: Bool?
    let action: UiAction?
    let a11y: UiA11y?
}

struct UiKeyPillNode: Decodable, Equatable {
    let id: String?
    let text: String?
    let value: String?
    let tone: String?
}

struct UiPropertyRow: Decodable, Equatable {
    let icon: String?
    let label: String?
    let value: String?
    let trailing: UiChip?
}

struct UiStatItem: Decodable, Equatable {
    let label: String?
    let value: String?
}

struct UiToast: Decodable, Equatable {
    let kind: String?
    let text: String?
}

struct UiDialogButton: Decodable, Equatable {
    let id: String?
    let label: String?
    let icon: String?
    let tone: String?
    let action: UiAction?
}

struct UiDialog: Decodable, Equatable {
    let id: String?
    let kind: String?
    let presentation: String?
    let title: String?
    let message: String?
    let confirm: UiDialogButton?
    let cancel: UiDialogButton?
}

struct UiOverlay: Decodable, Equatable {
    let toast: UiToast?
    let dialog: UiDialog?
}

/// One flexible semantic node. The kind field is the discriminator; every other field is
/// optional and decoded only when present (row fields live inline, as in headless.rs UiNode).
struct UiNode: Decodable, Equatable {
    let kind: String
    let id: String?
    let role: String?
    let text: String?
    let title: String?
    let message: String?
    let tone: String?
    let icon: String?
    let label: String?
    let count: Int?
    let body: [UiNode]?
    let days: [UiDay]?
    let rows: [UiPropertyRow]?
    let items: [UiStatItem]?
    let columns: Int?
    let input: String?
    let value: String?
    let placeholder: String?
    let helper: String?
    let error: String?
    let enabled: Bool?
    // row fields (inline)
    let rowKind: String?
    let avatar: String?
    let summary: String?
    let meta: String?
    let chips: [UiChip]?
    let trailing: UiTrailing?
    let a11y: UiA11y?
    // node payloads
    let action: UiAction?
    let actionButton: UiButton?
    let button: UiButton?
    let iconButton: UiIconButton?
    let keyPill: UiKeyPillNode?

    init(kind: String, id: String? = nil) {
        self.kind = kind
        self.id = id
        self.role = nil
        self.text = nil
        self.title = nil
        self.message = nil
        self.tone = nil
        self.icon = nil
        self.label = nil
        self.count = nil
        self.body = nil
        self.days = nil
        self.rows = nil
        self.items = nil
        self.columns = nil
        self.input = nil
        self.value = nil
        self.placeholder = nil
        self.helper = nil
        self.error = nil
        self.enabled = nil
        self.rowKind = nil
        self.avatar = nil
        self.summary = nil
        self.meta = nil
        self.chips = nil
        self.trailing = nil
        self.a11y = nil
        self.action = nil
        self.actionButton = nil
        self.button = nil
        self.iconButton = nil
        self.keyPill = nil
    }

    private enum CodingKeys: String, CodingKey {
        case kind, id, role, text, title, message, tone, icon, label, count, body, days, rows, items
        case columns, input, value, placeholder, helper, error, enabled
        case rowKind, avatar, summary, meta, chips, trailing, a11y
        case action, button
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        kind = (try? c.decode(String.self, forKey: .kind)) ?? ""
        id = try? c.decodeIfPresent(String.self, forKey: .id)
        role = try? c.decodeIfPresent(String.self, forKey: .role)
        text = try? c.decodeIfPresent(String.self, forKey: .text)
        title = try? c.decodeIfPresent(String.self, forKey: .title)
        message = try? c.decodeIfPresent(String.self, forKey: .message)
        tone = try? c.decodeIfPresent(String.self, forKey: .tone)
        icon = try? c.decodeIfPresent(String.self, forKey: .icon)
        label = try? c.decodeIfPresent(String.self, forKey: .label)
        count = try? c.decodeIfPresent(Int.self, forKey: .count)
        body = try? c.decodeIfPresent([UiNode].self, forKey: .body)
        days = try? c.decodeIfPresent([UiDay].self, forKey: .days)
        rows = try? c.decodeIfPresent([UiPropertyRow].self, forKey: .rows)
        items = try? c.decodeIfPresent([UiStatItem].self, forKey: .items)
        columns = try? c.decodeIfPresent(Int.self, forKey: .columns)
        input = try? c.decodeIfPresent(String.self, forKey: .input)
        value = try? c.decodeIfPresent(String.self, forKey: .value)
        placeholder = try? c.decodeIfPresent(String.self, forKey: .placeholder)
        helper = try? c.decodeIfPresent(String.self, forKey: .helper)
        error = try? c.decodeIfPresent(String.self, forKey: .error)
        enabled = try? c.decodeIfPresent(Bool.self, forKey: .enabled)
        rowKind = try? c.decodeIfPresent(String.self, forKey: .rowKind)
        avatar = try? c.decodeIfPresent(String.self, forKey: .avatar)
        summary = try? c.decodeIfPresent(String.self, forKey: .summary)
        meta = try? c.decodeIfPresent(String.self, forKey: .meta)
        chips = try? c.decodeIfPresent([UiChip].self, forKey: .chips)
        trailing = try? c.decodeIfPresent(UiTrailing.self, forKey: .trailing)
        a11y = try? c.decodeIfPresent(UiA11y.self, forKey: .a11y)
        button = try? c.decodeIfPresent(UiButton.self, forKey: .button)
        var plainAction: UiAction? = nil
        var stateButton: UiButton? = nil
        if let either = try? c.decodeIfPresent(UiActionOrButton.self, forKey: .action) {
            switch either {
            case .action(let a): plainAction = a
            case .button(let b): stateButton = b
            }
        }
        action = plainAction
        actionButton = stateButton
        if kind == "iconButton" {
            iconButton = UiIconButton(
                id: id,
                icon: icon,
                label: label ?? title,
                enabled: enabled,
                action: plainAction,
                a11y: a11y
            )
        } else {
            iconButton = nil
        }
        if kind == "keyPill" {
            keyPill = UiKeyPillNode(id: id, text: text, value: value, tone: tone)
        } else {
            keyPill = nil
        }
    }
}

/// Decode one UiTree JSON string. Throws on malformed JSON or a missing kind on a node.
func fkDecodeUiTree(_ json: String) throws -> UiTree {
    try JSONDecoder().decode(UiTree.self, from: Data(json.utf8))
}
