import Foundation
import Security

/// Keychain-backed saved sign-in for live mode: one generic-password item per
/// service/account (macOS + iOS) holding the server address + key as JSON. The key is
/// never logged, printed, or put in AppState; it goes from the Keychain straight into
/// `LiveApp`. `--remember` saves it after a successful connect; a live session that
/// ends (`signedOut`) forgets it.
enum FKKeychain {
    /// The app’s default Keychain item.
    static let service = "dev.factkeep.mobile.live"
    static let account = "device"

    struct Saved: Equatable {
        let address: String
        let key: String
    }

    enum Failure: LocalizedError {
        case security(OSStatus)
        case encoding

        var errorDescription: String? {
            switch self {
            case .security(let status):
                return "The Keychain refused (OSStatus \(status): \(FKKeychain.describe(status)))."
            case .encoding:
                return "The saved sign-in could not be encoded."
            }
        }
    }

    /// A short human description of an OSStatus (no secrets). e.g. 100001 →
    /// "UNIX[Operation not permitted]".
    static func describe(_ status: OSStatus) -> String {
        (SecCopyErrorMessageString(status, nil) as String?) ?? "unknown"
    }

    private static func query(service: String, account: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
        ]
    }

    /// Saves the address + key for a live URL, replacing any existing item for this
    /// service/account. Throws FKKeychain.Failure on a Security refusal.
    static func save(address: String, key: String, service: String = service, account: String = account) throws {
        guard let data = try? JSONSerialization.data(withJSONObject: ["address": address, "key": key]) else {
            throw Failure.encoding
        }
        // Round 26 (L-02): this-device-only, after first unlock: never synced or restored from
        // a backup to another device; usable after a reboot once the user has unlocked.
        var attributes: [String: Any] = [kSecValueData as String: data]
        attributes[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        let updated = SecItemUpdate(query(service: service, account: account) as CFDictionary, attributes as CFDictionary)
        if updated == errSecSuccess { return }
        if updated == errSecItemNotFound {
            var add = query(service: service, account: account)
            add[kSecValueData as String] = data
            add[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            let added = SecItemAdd(add as CFDictionary, nil)
            if added == errSecSuccess { return }
            if added == errSecDuplicateItem {
                let again = SecItemUpdate(query(service: service, account: account) as CFDictionary, attributes as CFDictionary)
                if again == errSecSuccess { return }
                throw Failure.security(again)
            }
            throw Failure.security(added)
        }
        throw Failure.security(updated)
    }

    /// The saved sign-in for a service/account, or nil when none is stored (or it cannot
    /// be decoded / the Keychain denies the read). Callers show a clear error.
    static func load(service: String = service, account: String = account) -> Saved? {
        var request = query(service: service, account: account)
        request[kSecReturnData as String] = true
        request[kSecMatchLimit as String] = kSecMatchLimitOne
        var item: CFTypeRef?
        let status = SecItemCopyMatching(request as CFDictionary, &item)
        guard status == errSecSuccess, let data = item as? Data,
              let object = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
              let address = object["address"] as? String,
              let key = object["key"] as? String,
              !key.isEmpty else { return nil }
        return Saved(address: address, key: key)
    }

    /// Forgets the saved sign-in (confirmed sign-out, or a live session that ended).
    static func clear(service: String = service, account: String = account) {
        SecItemDelete(query(service: service, account: account) as CFDictionary)
    }
}
