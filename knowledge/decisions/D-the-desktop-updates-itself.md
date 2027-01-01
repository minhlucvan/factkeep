---
id: D-the-desktop-updates-itself
type: decision
date: 2027-01-01
status: active
title: The desktop shell updates its own bundle from a signed release manifest, and only the owner holds the signing key
---

# The desktop shell updates its own bundle from a signed release manifest, and only the owner holds the signing key

## Decision

The owner approved this on 1 January 2027 with the change `update-the-desktop-app`.

- **The shell owns the whole update.** `desktop/src/update.rs` checks the public release feed, downloads, verifies, stages and swaps the app; no page, server, store, contract or capability is involved. A build run from a folder is not a packed app and updates nothing.
- **A signed manifest decides what may be installed.** `latest.json` names the version, the date, the notes and for each Mac processor the release address, size and SHA-256 of the zip; `latest.json.sig` is a detached Ed25519 signature of its exact bytes. The app verifies it with the public key committed in `desktop/update-key.txt` before it reads the manifest, and then checks that the version is newer, that the address is a release of this repository over HTTPS, the size and SHA-256, and the app's code signature, version and `factkeep` program.
- **The owner holds the private key.** `cargo xtask update-key` makes the keypair once: the public key is committed, the private key stays outside the repository and goes into the GitHub secret `FACTKEEP_UPDATE_KEY` of the `release` environment with a required reviewer. `cargo xtask release-manifest` signs the manifest in the `draft` job; `cargo xtask check` holds the committed public key and refuses a private key in the repository. Losing the key means a manual download for the next version; rotating it needs a release signed with the old key whose app accepts both.
- **The person chooses the moment.** A newer version is offered with **Update** and **Later**; an installed update with **Restart Now** and **Later**. **Restart Now** uses Quit's path, including the question when an agent is at work, and reopens the new version from the replaced bundle. **Later** keeps the old version running; the next start opens the new one.
- **The data folder is never moved or changed, except its `updates/` staging.** The old bundle is kept at `updates/previous/Factkeep.app` until the new version starts; a failed swap restores the old app, and the paths are named in `docs/desktop.md`.
- **Notarization waits for the release owner.** The app stays ad-hoc signed and not notarized; an update is verified by Factkeep's own update key, hashes and code signature, not by Apple.

## Why

- Every fix meant a manual download, quit, move and reopen; the owner asked for the app to update itself.
- A release asset alone can be changed by whoever can write to a release channel; a separate signing key makes the app refuse an app that the owner did not sign, even if the download host is touched.
- The shell already shows native dialogs and answers the "agent at work" question for Quit; no page needs a right over the computer, which the repository forbids.
- Tauri's updater plugin, Sparkle and HTTPS with `SHA256SUMS` alone were rejected (a TLS/HTTP stack and archive format, a framework and an appcast, and no signature).

## What would reverse it

- Maintaining the swap proves unreliable across macOS versions, or a bundle in Applications needs an administrator to replace. Then the official Tauri updater or an installer replaces `update.rs` behind the same menu, dialogs and feed, or the app installs into the user's Applications folder.
- Release notes outgrow a native dialog. Then the manifest carries a short summary and a link to the release page.
- A release channel or mirror is added. Then the feed and the manifest come from the owner's service, and the app's release-address rule follows it.
- Notarization arrives: the same manifest, hash and code-signature checks accept a properly signed app; only the release workflow changes.
