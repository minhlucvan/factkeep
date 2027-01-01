import SwiftUI

/// Chip tone for a task stage (raw: to_do | in_work | waits | done | dropped).
/// To do / Dropped are grey, In work blue, Waits for a yes yellow, Done green; unknown grey.
func fkTaskWhereTone(_ whereRaw: String) -> FKTone {
    switch whereRaw {
    case "in_work": return .blue
    case "waits": return .yellow
    case "done": return .green
    default: return .grey
    }
}

/// The parts of the meta line under a task row, in web order: asked by X · on P · until U ·
/// made A, B and N more. Empty parts drop out; `made` lists the titles the core sent, then
/// "and N more" when madeMore > 0.
func fkTaskRowMetaParts(_ line: FKTaskLine) -> [String] {
    var parts: [String] = []
    if !line.askedBy.isEmpty { parts.append("asked by \(line.askedBy)") }
    if !line.pageTitle.isEmpty { parts.append("on \(line.pageTitle)") }
    if !line.until.isEmpty { parts.append("until \(line.until)") }
    let made = line.made.filter { !$0.isEmpty }
    if !made.isEmpty {
        var text = "made \(made.joined(separator: ", "))"
        if line.madeMore > 0 { text += " and \(line.madeMore) more" }
        parts.append(text)
    }
    return parts
}

/// The visible soft meta line under a task row: parts joined with " · ".
func fkTaskRowMeta(_ line: FKTaskLine) -> String {
    fkTaskRowMetaParts(line).joined(separator: " · ")
}

/// One accessible label for a task row (a button): title. stage. meta parts joined with
/// commas, e.g. "Compare the two offers. To do. asked by You, on Chioggia."
func fkTaskRowLabel(_ line: FKTaskLine) -> String {
    var sentences: [String] = []
    if !line.title.isEmpty { sentences.append(line.title) }
    if !line.whereLabel.isEmpty { sentences.append(line.whereLabel) }
    let parts = fkTaskRowMetaParts(line)
    if !parts.isEmpty { sentences.append(parts.joined(separator: ", ")) }
    return sentences.isEmpty ? "" : sentences.joined(separator: ". ") + "."
}

/// The visible count line for the Tasks list (and the spoken status): the server total.
/// "No tasks" / "1 task" / "3 tasks".
func fkTaskCountText(_ board: FKTaskBoard?) -> String {
    let total = board?.total ?? 0
    if total == 0 { return "No tasks" }
    return "\(total) \(total == 1 ? "task" : "tasks")"
}

/// Spoken status for Tasks: the same count wording, used in the "Tasks. …" announcement.
func fkTasksStatusText(_ board: FKTaskBoard?) -> String {
    fkTaskCountText(board)
}

/// Live only: the Tasks list pushed from Today. The core owns the groups, their order
/// (You first, then others by name, Nobody yet last), the lines in server order and
/// Back-to-Today; this view renders the board read-only and dispatches openTasks (reload),
/// openTask(key) for a row and back. Fixture mode has no Tasks entry.
struct FKTasksScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var board: FKTaskBoard? { state.taskBoard }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Tasks", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    Text("Tasks")
                        .font(FKType.reviewTitle.font)
                        .tracking(-0.44)
                        .foregroundColor(p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityAddTraits(.isHeader)
                        .padding(.horizontal, 18)
                        .padding(.top, 12)
                    Text("All tasks of all pages")
                        .font(FKType.date.font)
                        .foregroundColor(p.soft)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.horizontal, 18)
                        .padding(.top, 3)
                    Text(fkTaskCountText(board))
                        .font(FKType.label.font)
                        .foregroundColor(p.soft)
                        .padding(.horizontal, 18)
                        .padding(.top, 12)
                    if let board, !board.groups.isEmpty {
                        ForEach(Array(board.groups.enumerated()), id: \.element.id) { _, group in
                            groupSection(group)
                        }
                        if board.more {
                            Text("Not all tasks are shown.")
                                .font(FKType.helper.font)
                                .foregroundColor(p.soft)
                                .multilineTextAlignment(.leading)
                                .fixedSize(horizontal: false, vertical: true)
                                .padding(.horizontal, 18)
                                .padding(.top, 16)
                        }
                    } else {
                        // Round 18: the empty copy sits in a quiet card; the count line ("No
                        // tasks") stays as the caption above it (copy unchanged).
                        FKCard(p: p) {
                            Text("Nobody asked for anything yet.")
                                .font(FKType.summary.font)
                                .foregroundColor(p.soft)
                                .multilineTextAlignment(.leading)
                                .fixedSize(horizontal: false, vertical: true)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(.horizontal, 14)
                                .padding(.vertical, 14)
                        }
                        .padding(.horizontal, 18)
                        .padding(.top, 10)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    private func groupSection(_ group: FKTaskGroup) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: group.name, p: p)
                .padding(.horizontal, 18)
                .padding(.top, 28)
                .padding(.bottom, 10)
            FKCard(p: p) {
                VStack(spacing: 0) {
                    ForEach(Array(group.lines.enumerated()), id: \.element.key) { index, line in
                        if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                        taskRow(line)
                    }
                }
            }
            .padding(.horizontal, 18)
        }
    }

    // A board row is a real button: title, stage chip, soft meta, soft chevron; one label
    // plus the hint "Opens the task". It dispatches openTask(key) only.
    private func taskRow(_ line: FKTaskLine) -> some View {
        let meta = fkTaskRowMeta(line)
        return Button {
            store.openTask(line.key)
        } label: {
            HStack(alignment: .top, spacing: 10) {
                VStack(alignment: .leading, spacing: 5) {
                    Text(line.title)
                        .font(FKType.rowTitle.font)
                        .foregroundColor(p.ink)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                    if !line.whereLabel.isEmpty {
                        FKTag(text: line.whereLabel, tone: fkTaskWhereTone(line.whereRaw), p: p)
                    }
                    if !meta.isEmpty {
                        Text(meta)
                            .font(FKType.meta.font)
                            .foregroundColor(p.soft)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                Spacer(minLength: 8)
                FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
        .accessibilityLabel(fkTaskRowLabel(line))
        .accessibilityHint("Opens the task")
    }
}
