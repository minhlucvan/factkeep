import SwiftUI

/// Kind label for a Graph thing (raw: page|value|task|agent|person|mandate).
func fkGraphKindLabel(_ raw: String) -> String {
    switch raw {
    case "page": return "Page"
    case "value": return "Measured value"
    case "task": return "Task"
    case "agent": return "Agent"
    case "person": return "Person"
    case "mandate": return "Mandate"
    default: return raw.isEmpty ? "Thing" : String(raw.prefix(1)).uppercased() + String(raw.dropFirst())
    }
}

/// Standing label for a page/value thing (raw: approved|nobody|waits|refused); "" when none.
func fkGraphStandingLabel(_ raw: String) -> String {
    switch raw {
    case "approved": return "Approved"
    case "nobody": return "Nobody looked yet"
    case "waits": return "Waits for a yes"
    case "refused": return "A person said no"
    default: return raw.isEmpty ? "" : String(raw.prefix(1)).uppercased() + String(raw.dropFirst())
    }
}

/// The meta line under a thing: kind, place, value (measured values only), standing (when
/// it has one — omitted for people/agents/tasks, which carry no standing). Empty parts drop.
func fkGraphThingMeta(_ thing: FKGraphThing) -> String {
    var parts: [String] = [fkGraphKindLabel(thing.kind)]
    if !thing.place.isEmpty { parts.append(thing.place) }
    if !thing.value.isEmpty { parts.append(thing.value) }
    let standing = fkGraphStandingLabel(thing.standing)
    if !standing.isEmpty { parts.append(standing) }
    return parts.joined(separator: " · ")
}

/// One accessible label for a thing row: title, then the meta when present.
func fkGraphThingRowLabel(_ thing: FKGraphThing) -> String {
    let meta = fkGraphThingMeta(thing)
    return meta.isEmpty ? thing.title : "\(thing.title). \(meta)"
}

/// Spoken status for the Graph: counts of things and connections, or the empty copy.
func fkGraphStatusText(_ graph: FKGraph?) -> String {
    let things = graph?.things.count ?? 0
    let lines = graph?.lines.count ?? 0
    if things == 0 && lines == 0 { return "Nothing here yet." }
    return "\(things) \(things == 1 ? "thing" : "things"), \(lines) \(lines == 1 ? "connection" : "connections")."
}

/// Live only: the Graph screen pushed from Today. The core owns the things, the lines, their
/// order and Back-to-graph; this view reads them as two lists (not a drawing) and dispatches
/// openPage only for thing rows with a non-empty pageKey, plus back. Fixture mode has no
/// Graph entry and never reaches it.
struct FKGraphScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var graph: FKGraph? { state.graph }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Graph", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Everything here, and how it ties together.")
                        .font(FKType.summary.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 18)
                        .padding(.top, 10)
                    if let graph, !graph.things.isEmpty {
                        thingsSection(graph)
                        linesSection(graph)
                    } else {
                        Text("Nothing here yet.")
                            .font(FKType.date.font)
                            .foregroundColor(p.soft)
                            .padding(.horizontal, 18)
                            .padding(.top, 16)
                    }
                }
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    private func thingsSection(_ graph: FKGraph) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "Things (\(graph.things.count))", p: p)
                .padding(.horizontal, 18)
                .padding(.top, 28)
                .padding(.bottom, 10)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    ForEach(Array(graph.things.enumerated()), id: \.element.key) { index, thing in
                        if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                        thingRow(thing)
                    }
                }
            }
            .padding(.horizontal, 18)
        }
    }

    private func linesSection(_ graph: FKGraph) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "Connections (\(graph.lines.count))", p: p)
                .padding(.horizontal, 18)
                .padding(.top, 28)
                .padding(.bottom, 10)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    ForEach(Array(graph.lines.enumerated()), id: \.element.id) { index, line in
                        if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                        lineRow(line)
                    }
                }
            }
            .padding(.horizontal, 18)
        }
    }

    private func thingBody(_ thing: FKGraphThing, meta: String) -> some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(thing.title)
                .font(FKType.rowTitle.font)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
            if !meta.isEmpty {
                Text(meta)
                    .font(FKType.meta.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    @ViewBuilder
    private func thingRow(_ thing: FKGraphThing) -> some View {
        let meta = fkGraphThingMeta(thing)
        let label = fkGraphThingRowLabel(thing)
        if thing.pageKey.isEmpty {
            // No page to open: static, one labelled node (no tap, no openPage dispatch).
            thingBody(thing, meta: meta)
                .padding(.horizontal, 14)
                .padding(.vertical, 14)
                .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
                .accessibilityElement(children: .combine)
                .accessibilityLabel(label)
        } else {
            Button {
                store.openPage(thing.pageKey)
            } label: {
                thingBody(thing, meta: meta)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 14)
                    .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
                    .contentShape(Rectangle())
            }
            .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
            .accessibilityLabel(label)
            .accessibilityHint("Opens the page")
        }
    }

    // Connections are read-only: the core’s ready one-liner, verbatim (including
    // "(older version)" when the line holds an older version). Never tappable.
    private func lineRow(_ line: FKGraphLine) -> some View {
        Text(line.sentence)
            .font(FKType.date.font)
            .foregroundColor(p.ink)
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
            .accessibilityElement(children: .combine)
            .accessibilityLabel(line.sentence)
    }
}
