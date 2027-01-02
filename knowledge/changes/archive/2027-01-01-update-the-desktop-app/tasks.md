# Tasks

## 1. Keys, manifest and release

- [x] 1.1 `xtask` commands: `update-key` (writes `desktop/update-key.txt` and a private key outside the repository), `release-manifest` (reads `dist/`, `notes.md`, the version and `FACTKEEP_UPDATE_KEY`, writes `latest.json` and `latest.json.sig`, verifies before writing; refuses a missing key with the secret's name). Tests with a test key. Test: `cargo test -p xtask`
- [x] 1.2 `cargo xtask check` verifies that `desktop/update-key.txt` is a valid public key and that no private key stands in the repository. Test: `cargo xtask check`
- [x] 1.3 Release workflow: `draft` runs `cargo xtask release-manifest`, attaches `latest.json` and `latest.json.sig` beside the zips and `SHA256SUMS`, stops before a draft when the secret is missing; local dry run over downloaded artifacts. Test: run `cargo xtask release-manifest` on two invented zips and verify the signature with the app's verifier

## 2. The updater in the shell

- [x] 2.1 Failing desktop tests first: version comparison (newer, same, older), manifest parse, signature verifies only with the right key and untouched bytes, processor choice, release-URL rule, size and SHA-256 checks. Test: `cargo test --manifest-path desktop/Cargo.toml`
- [x] 2.2 `desktop/src/update.rs`: check against the feed with `/usr/bin/curl`, download to the data folder's `updates/`, verify manifest and archive, unpack with `/usr/bin/ditto`, check `codesign`, version from `PlistBuddy` and `factkeep --version`, stage beside the target bundle, swap with a kept backup and restore on failure, clean up after the new version starts. Tests use temporary folders and a packed fake app. Test: `cargo test --manifest-path desktop/Cargo.toml`
- [x] 2.3 Menu **Check for Updates…**, check about five seconds after the window opens and once a day, one check or download at a time, native dialogs for the offer (**Update** / **Later**), the error and the ready state (**Restart Now** / **Later**); **Restart Now** uses the quit path's agent-at-work question (`at_work`), stops the server cleanly and calls `app.restart()`; **Later** keeps the app running and the next start opens the new version. File: `desktop/src/main.rs`, `desktop/src/bar.rs`, `desktop/src/mac.rs`, `desktop/src/update.rs`. Test: `cargo test --manifest-path desktop/Cargo.toml` and the packed trial test
- [x] 2.4 Only the shell: no capability, no page command, no server change; a build run from a folder and not packaged says that only the packed app updates itself. Test: `cargo xtask check` and `cargo test --manifest-path desktop/Cargo.toml`
- [x] 2.5 Trial hooks only (`#[cfg(feature = "trial")]`): answer the dialogs, override the feed address and allow a local HTTP feed; never in a release build. Test: `cargo test --manifest-path desktop/Cargo.toml` and a release build's `cargo xtask check`

## 3. Packed app and walk

- [x] 3.1 Packed trial test in `desktop/tests/packed.rs`: local feed, signed test manifest, fake newer app (the packed app copied, its version raised in `Info.plist`, its `factkeep` program reporting the new version, and ad-hoc signed); **Update**, **Restart Now** and **Later**; the bundle is swapped, the version changes, the data folder stays, a tampered archive and a wrong key are refused. Test: `FACTKEEP_APP=$(desktop/pack.sh target/release/factkeep --trial) cargo test --manifest-path desktop/Cargo.toml -- --ignored`
- [x] 3.2 Real walkthrough with a trial build, the real public key and a local signed feed: offer, Update, download, Restart Now, restart into the new version, data and a page kept; an update while an agent works asks; a tampered manifest is refused. Record it in `verification.md`

## 4. Docs, app and gate

- [x] 4.1 `docs/desktop.md` (how updates work, what happens to agents, where the kept old app is if a swap fails; remove “Update itself” from what it cannot do and state the notarization gap), `docs/releasing.md` (the one-time key, the `FACTKEEP_UPDATE_KEY` secret, the manifest and feed), `CHANGELOG.md`. Test: `cargo xtask check`
- [x] 4.2 Run the full gate with `cargo xtask verify` as a managed background job and record the output in `verification.md`, then commit on `release/0.5` without push, tag or release.

## Workflow follow-up

- After the owner reads the result, record the decision note for updates and archive the change with `cargo xtask archive update-the-desktop-app`.
