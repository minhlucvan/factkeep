# Factkeep — privacy policy (DRAFT)

> **Draft — not legal advice.** Placeholders in `[brackets]` must be filled by the owner; this text should be reviewed by counsel before it is hosted at the public privacy-policy URL. Last updated: `[DATE]`.

## Who we are

`[LEGAL ENTITY]` (“we”, “us”) provides the Factkeep mobile app (the “app”). Contact: `[CONTACT EMAIL / ADDRESS]`. This policy explains what the app does with information on your device and what it sends to the Factkeep server you choose to use.

## The short version

- The app is a native shell around the Factkeep web app. It connects **only** to the Factkeep server address you enter (your own server or your organisation's). We do not operate that server and do not receive your content.
- The app has **no analytics, advertising, tracking, or crash-reporting SDK**. It sends nothing to us or to any third party.
- On your device the app stores: the server address; your person key, encrypted with the device keystore (Android Keystore / Apple Keychain); the web session cookie and the web app's local storage/cache while you use it.
- When you use the app, the web app sends your requests (pages you open or edit, shared text you capture, comments, searches, and similar) to **your** Factkeep server over HTTPS, together with your person key or session cookie so the server can check your permissions.

## What the app sends, and to whom

| Data | Sent to | Why |
| --- | --- | --- |
| The server address you enter | The device only (saved for next time) | To reach your server |
| Your person key (a device key from your Factkeep server) | Your server, in the sign-in request over HTTPS | To sign you in; the server decides what you may see and do |
| Pages, facts, comments, tasks, search terms, files and other content you open, write or capture (including text you share from another app) | Your server, over HTTPS | To show and change the workspace you asked for |
| Session cookie (`HttpOnly`, `SameSite=Strict`, `Secure` over HTTPS) | Your server, with each web request | So you stay signed in until the session ends |

The server operator (you or your organisation) is responsible for that server, its data retention, access controls and backups. We do not receive any of this data. The app has no third-party servers, no advertising identifiers, no location access, no contacts access, no camera/microphone access and no push notifications in this version.

## What is stored on your device

- The server address and **encrypted** person key (AES-256-GCM key held in Android Keystore; Keychain on Apple platforms — the iOS build is not released yet).
- The web session cookie and the web app's local storage / cache for the chosen server, so pages load while you are signed in.
- App preferences (for example that you chose the web view).

Signing out on the device forgets the stored key, cookies and web data on that device. **Signing out is local-only:** the device key and the server session remain valid on the server until the key is ended (in the web app's Devices & keys, or by the server administrator). To revoke a lost device, end its key on the server.

## Retention and deletion

- **On the device:** sign out clears the stored key, cookies, web storage, cache and history (some cache index files may remain until the app is uninstalled); uninstalling the app deletes the app's data on the device.
- **On your server:** how long content, keys and sessions are kept is decided by the server operator. Ask the operator to delete your key/content or use the server's own deletion tools.

## Security

The app uses HTTPS/TLS to your server (release builds accept HTTPS addresses only; plain HTTP is allowed only in debug-lab builds on loopback). The person key is kept in the platform keystore, is never placed in the web view, and is redacted from logs. See the project's release notes and security review for the verified limits; no method of transmission or storage is perfectly secure.

## Children

The app is a workplace/notes tool and is not directed to children. `[CONFIRM target audience / age rating with counsel and the store forms.]`

## International transfers

We do not transfer your data. Your server operator decides where the server runs.

## Changes and contact

We may update this policy; the “last updated” date will change and `[WHERE NOTICE IS GIVEN]` will say how. Questions: `[CONTACT EMAIL]`.

## For the owner before hosting

1. Fill `[LEGAL ENTITY]`, `[CONTACT EMAIL / ADDRESS]`, `[DATE]`, jurisdiction, complaint route and children's section.
2. Host it at a public URL and put that URL in Play Console and App Store Connect.
3. Confirm the “no data collected by us” framing is right for your store answers (the Data safety draft discusses the self-hosted-server question).
