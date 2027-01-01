# Google Play — Data safety form (DRAFT answers + notes)

> **Draft for the owner to confirm with counsel / Play policy.** Google's form changes and its “collection” definition is fact-specific; treat this as the factual map of what the app does, not as a submitted answer. Package: `dev.factkeep.mobile.mvp`; versionCode 2 / versionName 0.2.0-web (R26 artifact).

## What the app actually does (verified in the R25 security review + R26 evidence)

- No analytics, ads, tracking, attribution or crash-reporting SDK; no Google Play services library; no Firebase; no third-party network endpoint. Only the `INTERNET` permission (+ AndroidX's internal dynamic-receiver permission).
- The app connects **only** to the Factkeep server address the user enters. Account sign-in uses a **person key** issued by that server; the session is an `HttpOnly; SameSite=Strict; Secure` cookie (HTTPS).
- Data sent to that server: sign-in key (in the sign-in form body, HTTPS), the session cookie, and the workspace content the user opens/edits/captures (pages, facts, comments, tasks, searches, shared text).
- Data on the device: server address, the person key encrypted with Android Keystore (AES-256-GCM; the key itself never leaves the keystore), session cookie, WebView local storage/cache, small preferences. `allowBackup=false` and data-extraction rules exclude the app's data from cloud backup and device transfer.
- Data deletion: shell Sign out clears the stored key, cookies, web storage/cache/history on the device; the server key and session stay valid until the key is ended in the server's Devices & keys (local-only sign-out, stated in-app). Uninstalling removes device data.
- No data is sold; no advertising; no data shared with third parties by the app.

## Suggested form answers (owner to confirm)

| Form question | Suggested answer | Why |
| --- | --- | --- |
| Does your app collect or share any of the required user data types? | **No** *if the owner treats the customer/self-hosted server as outside the developer's collection*, **or** disclose “User content / App activity” as collected-but-not-shared if Play support/legal treats sending data to a user-operated server as collection by the app. **Owner/legal decision — the one genuinely ambiguous point.** | The developer (Factkeep) operates no server and receives no data. Every request goes to the server address the user configures. |
| Is all of the user data collected by your app encrypted in transit? | **Yes** | Release builds accept HTTPS addresses only; the release network-security-config forbids cleartext; the R26 HTTPS walk ran over TLS with a Secure `__Host-factkeep` cookie. (Debug-lab builds allow loopback HTTP only.) |
| Does your app collect or share any of the required user data types? (device identifiers, location, etc.) | None beyond the above | No location, contacts, camera, microphone, advertising ID, phone state, or installed-app list; no access to external storage; no `QUERY_ALL_PACKAGES`. |
| Do you provide a way for users to request that their data is deleted? | **Yes** (via the server operator; the app's local sign-out clears local data) | In-app sign-out clears local key/cookies/cache; the server operator controls server-side content/keys. Add the privacy-policy URL/contact once hosted. |
| Is your app designed for children? | **No** | Workplace/notes tool; confirm the target-audience section in Play Console with counsel. |
| Ads / in-app purchases / accounts | No ads, no IAP. The app has no developer-run account system (the user enters a key issued by their server). | — |

## Data types to consider if the owner chooses to disclose

- **User content / Files and docs** (pages, facts, notes, comments, shared text) — sent to the user's server; not shared by the developer; encrypted in transit; deletable via the server operator.
- **App activity** (searches, pages viewed/edited) — part of the same workspace requests; no separate analytics.
- **Personal info** — the “person key” is a device credential, not a name/email; the display name (e.g. “Ana”) is workspace data typed by the workspace's operator. No email/phone/address is required by the app itself.

## Security practices section

- Data encrypted in transit: yes (HTTPS/TLS; TLS 1.2+).
- Users can request data deletion: yes (server operator; local sign-out).
- Independent security review: **not yet** (an internal release security review exists: `mobile/out/architecture/r25/SECURITY-REVIEW.md` — 0 High/Critical, 5 Medium, 8 Low, 6 Info; not a third-party audit).
- Data collected is not required for the app to function beyond the server the user configures.

## Still needed before submitting

1. A hosted privacy-policy URL (owner) and the contact/legal entity.
2. Owner/legal decision on the self-hosted-server “collection” question above.
3. The final store-signed build (owner upload key / Play App Signing) and a closed-testing run; the draft answers describe the R26 artifact and must be re-confirmed on the shipped build.
4. A content-rating questionnaire (see the listing draft).
