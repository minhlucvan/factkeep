# The desktop app updates itself

## Why

Every fix to the desktop app today means downloading a zip from GitHub, quitting, moving `Factkeep.app` into Applications and opening it again; `docs/desktop.md` lists “Update itself” as something it cannot do. The owner asked for a graceful update like the one of the DeepSeek Harness: a person chooses **Update**, the new version is downloaded and put in place, and the app restarts into it, so every fix and every release reaches people easily.

## What Changes

- **The app checks and offers a newer version.** It asks the release feed shortly after the window opens and once a day, and **Check for Updates…** in the Factkeep menu asks at once. A newer version shows a native dialog with its version and notes, **Update** and **Later**; a person who is up to date is told so on a manual check, and a failed automatic check stays quiet. No page takes part.
- **It downloads, verifies and stages the new app.** On **Update**, the shell downloads the release zip for this Mac's processor over HTTPS, verifies a manifest signed with the Factkeep update key (Ed25519, its public half is in the app), the zip's SHA-256 and size, and the unpacked app's version and code signature. A failure leaves the running app and all its data untouched and says why.
- **It restarts into it, gracefully.** After **Update**, the shell downloads and verifies the new app and replaces the bundle at its own path; the running app keeps going from its open files. **Restart Now** stops the server the way Quit does — asking first if an agent is at work — and opens the new version; **Later** leaves the new bundle in place and the next start opens it. Spaces, pages, agents, runners and settings are not moved or changed. The old bundle is kept until the new one has started, then removed. No page can call the updater; only the menu and its own dialogs do.
- **A release carries what an update needs.** The release workflow writes `latest.json` (version, date, notes, and for each Mac processor the zip's address, size and SHA-256), signs it into `latest.json.sig`, and attaches both to the draft release beside the zips and `SHA256SUMS`. It stops before making a draft if the signing key secret is missing. The feed is `https://github.com/minhlucvan/factkeep/releases/latest/download/latest.json`.
- **Keys and tools for the owner.** `cargo xtask update-key` makes the update keypair once: the public key is committed in `desktop/update-key.txt`, and the private key is a GitHub secret the owner adds. `cargo xtask release-manifest` writes and signs the manifest. Manual download and the existing checksums keep working.
- **Docs and tests follow.** `docs/desktop.md`, `docs/releasing.md`, `CHANGELOG.md`; updater, manifest, workflow and packed-app tests.

## Capabilities

### New Capabilities

- `desktop-update`: how the desktop app learns of a newer version, verifies and installs it, and restarts into it without losing the person's work.

### Modified Capabilities

None. The still-open `open-in-a-window` change owns the `desktop-app` promise; the “What it cannot do yet” of the docs is a page, not a requirement there.

## Impact

- **Where:** `desktop/` (own workspace: `update.rs`, menu, dialogs, `main.rs`, `Cargo.toml`/`Cargo.lock` for `ed25519-dalek`, `sha2` and `semver`, tests); `xtask` (key, manifest and signing commands with tests); `.github/workflows/release.yml`; `docs/desktop.md`, `docs/releasing.md`, `CHANGELOG.md`.
- **No server, store, contract or protocol change, and no import rule.** No Tauri capability or page command is added: `desktop/capabilities` stays absent and `cargo xtask check` keeps holding.
- **Not in this change:** Windows and Linux apps (only macOS is built); delta updates; a beta channel, forced updates or a minimum version; Developer ID signing and notarization (there is no Apple identity on this Mac; the update is verified with Factkeep's own key and the existing ad-hoc signature, and a first install from a browser still needs the macOS allow step); an in-app rollback button (the old bundle is kept until the new one starts and can be put back by hand); installing while an agent works without asking; updates for the command line program on its own.
