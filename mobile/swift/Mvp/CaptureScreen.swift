import SwiftUI

struct FKCaptureScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var titleOK: Bool { !store.trimmedCaptureTitle.isEmpty }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Capture", isHeading: true, trailing: {
                FKButton(title: "Cancel", kind: .quiet, height: 44, p: p) { store.cancelCapture() }
            })
            FKConnectionBanner(store: store, p: p)
            // Round 18: the form sits in one card; fields per design §6.7 (persistent
            // label 13/600, 16 pt field, min 48, radius 10, 1 pt soft border, bg fill).
            ScrollView {
                FKCard(p: p) {
                    VStack(alignment: .leading, spacing: 0) {
                        fieldLabel("Title").padding(.top, 2)
                        titleField
                        helper.padding(.top, 6)

                        fieldLabel("Note").padding(.top, 18)
                        noteField
                        Text("Each non-empty line becomes a paragraph. It saves as a draft and opens the page.")
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .lineSpacing(2)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                            .padding(.top, 6)
                    }
                    .padding(.horizontal, 14)
                    .padding(.vertical, 14)
                }
                .padding(.horizontal, 18)
                .padding(.top, 8)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
            saveBar
        }
        .background(p.bg)
    }

    private func fieldLabel(_ text: String) -> some View {
        Text(text)
            .font(FKType.chip.font)
            .foregroundColor(p.soft)
            .padding(.bottom, 6)
    }

    private var titleField: some View {
        TextField("What is this about?", text: $store.captureTitle, prompt: Text("What is this about?").foregroundColor(p.soft))
            .textFieldStyle(.plain)
            .font(.system(size: 16, weight: .medium))
            .foregroundColor(p.ink)
            .padding(.horizontal, 14)
            .padding(.vertical, 12)
            .frame(minHeight: 48)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.bg))
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(p.soft, lineWidth: 1)
            )
            .accessibilityLabel("Title")
    }

    // The helper is reserved so the form does not jump when the title becomes valid.
    @ViewBuilder
    private var helper: some View {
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

    private var noteField: some View {
        ZStack(alignment: .topLeading) {
            TextEditor(text: $store.captureBody)
                .font(FKType.body.font)
                .foregroundColor(p.ink)
                .lineSpacing(4)
                .scrollContentBackground(.hidden)
                .padding(.horizontal, 10)
                .padding(.vertical, 9)
                .frame(height: 180)
                .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(p.bg))
                .overlay(
                    RoundedRectangle(cornerRadius: 10, style: .continuous)
                        .strokeBorder(p.soft, lineWidth: 1)
                )
                .accessibilityLabel("Note")
            if store.captureBody.isEmpty {
                Text("Write the note. Each non-empty line becomes a paragraph.")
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
                isEnabled: store.canSaveCapture,
                a11yHint: titleOK ? "Saves a draft note and opens the page" : "Add a title to save.",
                p: p
            ) {
                store.saveCapture()
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
            .padding(.bottom, 10)
        }
        .background(p.bg)
    }
}
