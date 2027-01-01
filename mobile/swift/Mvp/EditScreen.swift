import SwiftUI

/// The soft line at the top of the editor: "Based on version N".
func fkEditBasedOnText(_ version: Int) -> String {
    "Based on version \(version)"
}

/// What the editor announces when it appears: "Edit page. Based on version N." (or just
/// "Edit page." when there is no edit baseline to show).
func fkEditAnnouncement(_ edit: FKPageEdit?) -> String {
    guard let edit else { return "Edit page." }
    return "Edit page. Based on version \(edit.version)."
}

/// The title the editor saves: trimmed; empty means Save page is disabled.
func fkEditTrimmedTitle(_ title: String) -> String {
    title.trimmingCharacters(in: .whitespacesAndNewlines)
}

/// Live only: the page editor opened from a live Page. Back cancels like cancelEdit (the
/// cached page stays). The draft (title + whole Markdown) is host view state in the store
/// (`editTitle`/`editBody`), keyed by `edit.key@edit.version`: a conflict or failure toast
/// leaves the same `edit` in place, so the draft persists; a newer baseline or leaving the
/// editor resets it from `edit`. (The draft lives in AppStore like Capture’s: the host
/// build has no SwiftUI macro plugin, so view state macros are unavailable and banned by
/// the gate.) Fixture mode has no Edit page button and never reaches this screen.
struct FKEditScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var edit: FKPageEdit? { state.edit }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Edit page", isHeading: true, leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            if let edit {
                FKEditForm(store: store, p: p, edit: edit)
            } else {
                FKEmptyState(
                    icon: .pencil,
                    title: "The editor is not open",
                    message: "Open a page and choose Edit page to change its title and words.",
                    p: p,
                    primaryTitle: "Go back",
                    primaryIcon: .back,
                    primaryAction: { store.goBack() }
                )
                Spacer(minLength: 0)
            }
        }
        .background(p.bg)
    }
}

/// The editor form: Title + Body (Markdown), bound to the store’s editor draft (initialised
/// from the loaded baseline, kept across toasts on the same edit). Save page sends the
/// trimmed title + whole Markdown through `store.saveEdit` with the baseline version.
private struct FKEditForm: View {
    @ObservedObject var store: AppStore
    let p: FKP
    let edit: FKPageEdit

    private var titleOK: Bool { !fkEditTrimmedTitle(store.editTitle).isEmpty }
    private var canSave: Bool { titleOK && !store.actionLocked }

    var body: some View {
        VStack(spacing: 0) {
            ScrollView {
                FKCard(p: p) {
                VStack(alignment: .leading, spacing: 0) {
                    Text(fkEditBasedOnText(edit.version))
                        .font(FKType.label.font)
                        .foregroundColor(p.soft)
                        .padding(.top, 8)
                    fieldLabel("Title").padding(.top, 16)
                    titleField
                    titleHelper
                    fieldLabel("Body (Markdown)").padding(.top, 12)
                    bodyField
                    Text("The body is Markdown. Every save keeps an older version.")
                        .font(FKType.helper.font)
                        .foregroundColor(p.soft)
                        .lineSpacing(2)
                        .multilineTextAlignment(.leading)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(.top, 6)
                        .padding(.horizontal, 2)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 14)
                .padding(.top, 14)
                .padding(.bottom, 14)
                }
                .padding(.horizontal, 18)
                .padding(.top, 8)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
            saveBar
        }
    }

    private func fieldLabel(_ text: String) -> some View {
        Text(text)
            .font(FKType.chip.font)
            .foregroundColor(p.soft)
            .padding(.bottom, 6)
    }

    private var titleField: some View {
        TextField("What is this page called?", text: $store.editTitle, prompt: Text("What is this page called?").foregroundColor(p.soft))
            .textFieldStyle(.plain)
            .font(.system(size: 16, weight: .medium))
            .foregroundColor(p.ink)
            .padding(.horizontal, 14)
            .frame(minHeight: 48)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.bg))
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(p.soft, lineWidth: 1)
            )
            .accessibilityLabel("Title")
    }

    // Reserved so the form does not jump when the title becomes valid (Capture pattern).
    @ViewBuilder
    private var titleHelper: some View {
        if titleOK {
            Color.clear.frame(height: 18)
        } else {
            HStack(spacing: 5) {
                FKIcon(name: .info, size: 13, color: p.ink, lineWidth: 1.9)
                Text("Add a title to save.")
                    .font(FKType.label.font)
                    .foregroundColor(p.ink)
            }
            .frame(height: 18, alignment: .leading)
            .accessibilityElement(children: .combine)
            .accessibilityLabel("Add a title to save.")
        }
    }

    private var bodyField: some View {
        ZStack(alignment: .topLeading) {
            TextEditor(text: $store.editBody)
                .font(FKType.body.font)
                .foregroundColor(p.ink)
                .lineSpacing(4)
                .scrollContentBackground(.hidden)
                .padding(.horizontal, 10)
                .padding(.vertical, 9)
                .frame(height: 240)
                .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.bg))
                .overlay(
                    RoundedRectangle(cornerRadius: 10, style: .continuous)
                        .strokeBorder(p.soft, lineWidth: 1)
                )
                .accessibilityLabel("Body (Markdown)")
            if store.editBody.isEmpty {
                Text("Write the page in Markdown.")
                    .font(FKType.body.font)
                    .foregroundColor(p.soft)
                    .lineSpacing(4)
                    .padding(.horizontal, 15)
                    .padding(.vertical, 17)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
        }
    }

    private var saveBar: some View {
        VStack(spacing: 0) {
            FKHairline(p: p)
            FKButton(
                title: "Save page",
                icon: .check,
                kind: .primary,
                fullWidth: true,
                height: 48,
                isEnabled: canSave,
                a11yHint: titleOK ? "Saves the title and Markdown as a new version" : "Add a title to save.",
                p: p
            ) {
                store.saveEdit(title: store.editTitle, body: store.editBody)
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
            .padding(.bottom, 10)
        }
        .background(p.bg)
    }
}
