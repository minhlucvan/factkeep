import SwiftUI

/// The primary meta line on a task: "For {forName} · asked by {askedBy}, {askedWhen}".
/// Empty parts drop out; askedWhen only shows with an asker.
func fkTaskDetailMeta(_ task: FKTaskDetail) -> String {
    var parts: [String] = []
    if !task.forName.isEmpty { parts.append("For \(task.forName)") }
    if !task.askedBy.isEmpty {
        parts.append(task.askedWhen.isEmpty ? "asked by \(task.askedBy)" : "asked by \(task.askedBy), \(task.askedWhen)")
    } else if !task.askedWhen.isEmpty {
        parts.append(task.askedWhen)
    }
    return parts.joined(separator: " · ")
}

/// The optional second meta line: "On {pageTitle}" and "Until {until}" — combined as
/// "On X · until Y" only when both are non-empty; otherwise just the one; "" when neither.
func fkTaskDetailSecondMeta(_ task: FKTaskDetail) -> String {
    let hasPage = !task.pageTitle.isEmpty
    let hasUntil = !task.until.isEmpty
    if hasPage && hasUntil { return "On \(task.pageTitle) · until \(task.until)" }
    if hasPage { return "On \(task.pageTitle)" }
    if hasUntil { return "Until \(task.until)" }
    return ""
}

/// The soft meta under a step: "by {byName} · {when}" (empty parts drop).
func fkTaskStepMeta(_ step: FKTaskStep) -> String {
    var parts: [String] = []
    if !step.byName.isEmpty { parts.append("by \(step.byName)") }
    if !step.when.isEmpty { parts.append(step.when) }
    return parts.joined(separator: " · ")
}

/// One accessible label for a step row: "started it. by You, just now." — the words are
/// folded into the same static node when the step carries any.
func fkTaskStepLabel(_ step: FKTaskStep) -> String {
    var sentences: [String] = []
    if !step.action.isEmpty { sentences.append(step.action) }
    var who: [String] = []
    if !step.byName.isEmpty { who.append("by \(step.byName)") }
    if !step.when.isEmpty { who.append(step.when) }
    if !who.isEmpty { sentences.append(who.joined(separator: ", ")) }
    if !step.words.isEmpty { sentences.append(step.words) }
    return sentences.isEmpty ? "" : sentences.joined(separator: ". ") + "."
}

/// Split a goal (or note) on blank lines into paragraphs, keeping single line breaks
/// inside a paragraph; wrapping is left to the text views.
func fkTaskParagraphs(_ text: String) -> [String] {
    let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !trimmed.isEmpty else { return [] }
    var paragraphs: [String] = []
    var current: [String] = []
    for line in trimmed.components(separatedBy: "\n") {
        if line.trimmingCharacters(in: .whitespaces).isEmpty {
            if !current.isEmpty {
                paragraphs.append(current.joined(separator: "\n"))
                current = []
            }
        } else {
            current.append(line)
        }
    }
    if !current.isEmpty { paragraphs.append(current.joined(separator: "\n")) }
    return paragraphs
}

/// Live only: the Task detail pushed from the Tasks list. The core owns the task, its
/// refs and steps and Back-to-board; every row here is STATIC and read-only — no page
/// links, no task links, no actions, no tick/state menu. Fixture mode has no Task screen.
struct FKTaskScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var task: FKTaskDetail? { state.task }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Task", leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if let task {
                        header(task)
                        goalSection(task)
                        stepsSection(task)
                        refSection(title: "What came out of it", refs: task.made)
                        refSection(title: "Needs a yes", refs: task.needsYes)
                        refSection(title: "Waits for", refs: task.blockedBy)
                        refSection(title: "Missing results", refs: task.missing)
                        noteSection(task)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    private func header(_ task: FKTaskDetail) -> some View {
        let meta = fkTaskDetailMeta(task)
        let second = fkTaskDetailSecondMeta(task)
        return VStack(alignment: .leading, spacing: 0) {
            if !task.whereLabel.isEmpty {
                FKTag(text: task.whereLabel, tone: fkTaskWhereTone(task.whereRaw), p: p)
                    .padding(.top, 14)
            }
            Text(task.title)
                .font(.system(size: 26, weight: .bold))
                .tracking(-0.52)
                .foregroundColor(p.ink)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityAddTraits(.isHeader)
                .padding(.top, 10)
            if !meta.isEmpty {
                Text(meta)
                    .font(FKType.date.font)
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 8)
            }
            if !second.isEmpty {
                Text(second)
                    .font(.system(size: 14))
                    .foregroundColor(p.soft)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 4)
            }
        }
        .padding(.horizontal, 18)
    }

    private func goalSection(_ task: FKTaskDetail) -> some View {
        let paragraphs = fkTaskParagraphs(task.goal)
        return VStack(alignment: .leading, spacing: 12) {
            ForEach(Array(paragraphs.enumerated()), id: \.offset) { _, paragraph in
                Text(paragraph)
                    .font(FKType.body.font)
                    .foregroundColor(p.ink)
                    .lineSpacing(5)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.horizontal, 18)
        .padding(.top, paragraphs.isEmpty ? 0 : 16)
    }

    private func sectionHeading(_ title: String) -> some View {
        FKSectionHeader(title: title, p: p)
            .padding(.horizontal, 18)
            .padding(.top, 28)
            .padding(.bottom, 10)
    }

    @ViewBuilder
    private func stepsSection(_ task: FKTaskDetail) -> some View {
        let steps = task.steps
        if !steps.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                sectionHeading("What happened (\(steps.count))")
                FKCard(p: p) {
                    VStack(spacing: 0) {
                        ForEach(Array(steps.enumerated()), id: \.offset) { index, step in
                            if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                            stepRow(step)
                        }
                    }
                }
                .padding(.horizontal, 18)
            }
        }
    }

    private func stepRow(_ step: FKTaskStep) -> some View {
        let meta = fkTaskStepMeta(step)
        return VStack(alignment: .leading, spacing: 3) {
            Text(step.action)
                .font(.system(size: 15.5, weight: .semibold))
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
            if !step.words.isEmpty {
                Text(step.words)
                    .font(FKType.date.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.top, 2)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 14)
        .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(fkTaskStepLabel(step))
    }

    // Reference lists (made / needs a yes / waits for / missing): static titles only — no
    // links to pages or tasks, no actions.
    @ViewBuilder
    private func refSection(title: String, refs: [FKTaskRef]) -> some View {
        if !refs.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                sectionHeading("\(title) (\(refs.count))")
                FKCard(p: p) {
                    VStack(spacing: 0) {
                        ForEach(Array(refs.enumerated()), id: \.offset) { index, ref in
                            if index > 0 { FKHairline(p: p, leading: 14, trailing: 14) }
                            refRow(ref)
                        }
                    }
                }
                .padding(.horizontal, 18)
            }
        }
    }

    private func refRow(_ ref: FKTaskRef) -> some View {
        Text(ref.title)
            .font(FKType.value.font)
            .foregroundColor(p.ink)
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, minHeight: 56, alignment: .leading)
            .accessibilityElement(children: .combine)
            .accessibilityLabel(ref.title)
    }

    @ViewBuilder
    private func noteSection(_ task: FKTaskDetail) -> some View {
        if !task.note.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                sectionHeading("Note")
                FKCard(p: p) {
                    Text(task.note)
                        .font(FKType.date.font)
                        .foregroundColor(p.ink)
                        .lineSpacing(4)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 14)
                }
                .padding(.horizontal, 18)
            }
        }
    }
}
