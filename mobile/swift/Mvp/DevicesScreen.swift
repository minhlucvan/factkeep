import SwiftUI

/// One accessible label for a device key row: "Ana, manage, this device, key 0715952a,
/// made just now." — name, role, this-device when it is ours, key id, made, ends/ended.
func fkDeviceRowLabel(_ key: FKDeviceKey) -> String {
    var parts: [String] = [key.name]
    if !key.role.isEmpty { parts.append(key.role) }
    if key.you { parts.append("this device") }
    if !key.id.isEmpty { parts.append("key \(key.id)") }
    if !key.made.isEmpty { parts.append("made \(key.made)") }
    if !key.ends.isEmpty { parts.append("ends \(key.ends)") }
    if !key.ended.isEmpty { parts.append("ended \(key.ended)") }
    if !key.active && key.ended.isEmpty { parts.append("not active") }
    return parts.joined(separator: ", ") + "."
}

/// The soft meta line under a key row: made · ends · ended (empty parts drop).
func fkDeviceKeyMeta(_ key: FKDeviceKey) -> String {
    var parts: [String] = []
    if !key.made.isEmpty { parts.append("made \(key.made)") }
    if !key.ends.isEmpty { parts.append("ends \(key.ends)") }
    if !key.ended.isEmpty { parts.append("ended \(key.ended)") }
    return parts.joined(separator: " · ")
}

/// Spoken status for Devices: the key count, or "No keys".
func fkDevicesStatusText(_ devices: FKDevices?) -> String {
    let count = devices?.keys.count ?? 0
    if count == 0 { return "No keys" }
    return "\(count) \(count == 1 ? "key" : "keys")"
}

/// Live only: the Devices & keys screen pushed from live Settings. Round 18 layout
/// (mobile/design/polish-r18.md §5): a quiet "N keys" caption, a This device card (teal
/// lock tile 40, name 17/600, This device chip, role, monospaced Key pill + made meta, the
/// helper note, and a quiet Sign out on this device row), then Other keys (N) — each key its
/// own card with the small red-tint End button while active, or the Ended chip when ended.
/// The core owns the keys, their order (this device first, then others by name) and
/// Back-to-Settings. The server refuses ending the key you are signed in with, so This
/// device only offers Sign out on this device. Fixture mode has no Devices row and never
/// reaches this screen.
struct FKDevicesScreen: View {
    @ObservedObject var store: AppStore
    let p: FKP

    private var state: FKAppState { store.state }
    private var devices: FKDevices? { state.devices }

    var body: some View {
        VStack(spacing: 0) {
            FKTopBar(p: p, title: "Devices", isHeading: true, leading: {
                FKIconButton(icon: .back, label: "Back", p: p) { store.goBack() }
            })
            FKConnectionBanner(store: store, p: p)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if let devices {
                        Text(fkDevicesStatusText(devices))
                            .font(FKType.caption.font)
                            .foregroundColor(p.soft)
                            .padding(.horizontal, 18)
                            .padding(.top, 8)
                        thisDeviceSection(devices)
                        otherKeysSection(devices)
                    } else {
                        FKCard(p: p) {
                            FKEmptyState(
                                icon: .lock,
                                title: "No devices to show",
                                message: "Go back to Settings and open Devices & keys again.",
                                p: p,
                                primaryTitle: "Go back",
                                primaryIcon: .back,
                                primaryAction: { store.goBack() }
                            )
                        }
                        .padding(.horizontal, 18)
                        .padding(.top, 12)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.bottom, 26)
            }
            .scrollIndicators(.never)
        }
        .background(p.bg)
    }

    // The monospaced Key pill: "Key be0ec804", monospace 12.5, grey tint, radius 6, 2×6
    // padding, ink (polish §5). Keep the visible “Key …” string and the row label "key …".
    private func keyPill(_ id: String) -> some View {
        FKKeyPill(text: "Key \(id)", p: p)
    }

    // "This device": the key this session uses — teal lock tile 40, name 17/600, the
    // This device chip (sel tint + ink), role 13.5 soft, Key pill + made meta 12.5 soft, the
    // helper sentence, then a quiet Sign out on this device row (46 high, no border box).
    private func thisDeviceSection(_ devices: FKDevices) -> some View {
        let me = devices.keys.first(where: { $0.you })
        return VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "This device", p: p)
                .padding(.horizontal, 18)
                .padding(.top, 16)
            FKCard(p: p) {
                VStack(alignment: .leading, spacing: 0) {
                    if let me {
                        let meta = fkDeviceKeyMeta(me)
                        HStack(alignment: .top, spacing: 12) {
                            FKIconTile(icon: .lock, tone: .teal, p: p, size: 40)
                            VStack(alignment: .leading, spacing: 4) {
                                HStack(spacing: 6) {
                                    Text(me.name)
                                        .font(FKType.deviceName.font)
                                        .foregroundColor(p.ink)
                                        .multilineTextAlignment(.leading)
                                        .fixedSize(horizontal: false, vertical: true)
                                    FKTag(text: "This device", tone: .teal, p: p, fill: p.sel)
                                    Text(me.role)
                                        .font(FKType.helper.font)
                                        .foregroundColor(p.soft)
                                    Spacer(minLength: 0)
                                }
                                HStack(spacing: 8) {
                                    keyPill(me.id)
                                    if !meta.isEmpty {
                                        Text(meta)
                                            .font(FKType.meta.font)
                                            .foregroundColor(p.soft)
                                            .multilineTextAlignment(.leading)
                                            .fixedSize(horizontal: false, vertical: true)
                                    }
                                    Spacer(minLength: 0)
                                }
                            }
                        }
                        .padding(.horizontal, 14)
                        .padding(.top, 14)
                        .padding(.bottom, 12)
                        .accessibilityElement(children: .combine)
                        .accessibilityLabel(fkDeviceRowLabel(me))
                    } else {
                        Text("This session’s key is not listed.")
                            .font(FKType.summary.font)
                            .foregroundColor(p.soft)
                            .padding(.horizontal, 14)
                            .padding(.top, 14)
                    }
                    HStack(alignment: .top, spacing: 6) {
                        FKIcon(name: .lock, size: 13, color: p.soft, lineWidth: 1.8).padding(.top, 2)
                        Text("Signing out forgets this key on this device. The server does not end the key you are signed in with — end it from another key that may manage.")
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                            .lineSpacing(2.5)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .padding(.horizontal, 14)
                    .padding(.bottom, 12)
                    FKHairline(p: p, leading: 14, trailing: 14)
                    signOutRow
                }
            }
            .padding(.horizontal, 18)
            .padding(.top, 10)
        }
    }

    // Full-width quiet row (not a border box): sign-out icon + “Sign out on this device”
    // 15/600 ink + soft chevron, 46 high, pressed hover. Confirm dialog unchanged.
    private var signOutRow: some View {
        Button {
            store.requestSignOut()
        } label: {
            HStack(spacing: 8) {
                FKIcon(name: .signOut, size: 16, color: p.ink, lineWidth: 1.9)
                Text("Sign out on this device")
                    .font(FKType.quiet.font)
                    .foregroundColor(p.ink)
                    .multilineTextAlignment(.leading)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 6)
                FKIcon(name: .chevronRight, size: 14, color: p.soft, lineWidth: 2)
            }
            .padding(.horizontal, 14)
            .frame(maxWidth: .infinity, minHeight: 46, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(FKPressStyle(wash: p.hover, radius: 0))
        .disabled(store.actionLocked)
        .accessibilityLabel("Sign out on this device")
        .accessibilityHint("Asks once, then signs out and forgets this key on this device")
    }

    private func otherKeysSection(_ devices: FKDevices) -> some View {
        let others = devices.keys.filter { !$0.you }
        return VStack(alignment: .leading, spacing: 0) {
            FKSectionHeader(title: "Other keys (\(others.count))", p: p)
                .padding(.horizontal, 18)
                .padding(.top, 28)
            if others.isEmpty {
                FKCard(p: p) {
                    Text("No other keys.")
                        .font(FKType.summary.font)
                        .foregroundColor(p.soft)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 14)
                }
                .padding(.horizontal, 18)
                .padding(.top, 10)
            } else {
                VStack(spacing: 12) {
                    ForEach(others) { key in
                        otherKeyCard(key)
                    }
                }
                .padding(.horizontal, 18)
                .padding(.top, 10)
            }
        }
    }

    // One other key = its own card: grey key tile 36, name 16/600, role 13.5, Key pill +
    // made/ended meta 12.5; active → small red-tint End (38 high, radius 10, 13.5/600, 44 pt
    // touch target, existing a11y label/hint); ended → Ended chip, no button, name/meta soft.
    private func otherKeyCard(_ key: FKDeviceKey) -> some View {
        let meta = fkDeviceKeyMeta(key)
        let endedTag = !key.active && !key.ended.isEmpty
        let nameColor = key.active ? p.ink : p.soft
        return FKCard(p: p) {
            HStack(alignment: .top, spacing: 12) {
                FKIconTile(icon: .key, tone: .grey, p: p, size: 36)
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 6) {
                        Text(key.name)
                            .font(FKType.rowTitle.font)
                            .foregroundColor(nameColor)
                            .multilineTextAlignment(.leading)
                            .fixedSize(horizontal: false, vertical: true)
                        if endedTag { FKTag(text: "Ended", tone: .grey, p: p) }
                        Text(key.role)
                            .font(FKType.helper.font)
                            .foregroundColor(p.soft)
                        Spacer(minLength: 0)
                    }
                    HStack(spacing: 8) {
                        keyPill(key.id)
                        if !meta.isEmpty {
                            Text(meta)
                                .font(FKType.meta.font)
                                .foregroundColor(p.soft)
                                .multilineTextAlignment(.leading)
                                .fixedSize(horizontal: false, vertical: true)
                        }
                        Spacer(minLength: 0)
                    }
                }
                .accessibilityElement(children: .combine)
                .accessibilityLabel(fkDeviceRowLabel(key))
                if key.active {
                    FKButton(
                        title: "End",
                        kind: .danger,
                        height: 38,
                        radius: 10,
                        fontSize: 13.5,
                        isEnabled: !store.actionLocked,
                        a11yHint: "Ends that key; it will stop working",
                        a11yLabel: "End \(key.name)'s key",
                        p: p
                    ) {
                        store.requestEndKey(key.id, name: key.name)
                    }
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 14)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}
