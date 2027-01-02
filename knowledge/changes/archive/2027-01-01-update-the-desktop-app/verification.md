# Verification

On 1 January 2027, on the Apple silicon Mac of this session (macOS 27.0.1), in the worktree of `release/0.5` starting from `f11a27c8`, with Node 24 and pnpm 12. The updater lives in the shell of `desktop/` and in `xtask`; no server, store, contract or page called it. The change is committed at the end, without a push, tag or release.

## Red

**The packed update walks caught two real failures of Restart Now.** The unit tests passed before them, and the packed trial tests then failed on the real app:

- **The new app exited as a duplicate.** Restart Now stopped the old app and opened the new one, but the old app still held the single-instance lock `data/app.lock` when the new one started; the new one took itself for a second copy, ran `open -b` and exited, so Restart Now quit Factkeep without reopening it. `Shell::hand_over()` now unlocks the lock immediately before `app.restart()`, after the server has stopped the way Quit stops it. The packed Restart Now walks passed after the fix.
- **Tauri 2.13's restart refuses a path with a symlink in it.** The packed tests' temporary root under `/var` (a link to `/private/var`) made `app.restart()` skip `open` and just exit the old app; the install itself had worked. The packed test canonicalizes its temporary root now; paths such as `/Applications` and a home folder are unaffected. The trial packed app is run from a real path for the walk below.

**The first try of the release dry run without the key was refused, as it should be:** `cargo xtask release-manifest` with no `FACTKEEP_UPDATE_KEY` exits 1 and names the secret; a secret whose public key is not the committed `desktop/update-key.txt` is refused too. The command's own tests cover both.

**Notes on the way:** the update key is a real Ed25519 keypair made once by `cargo xtask update-key`; the public key is committed as `desktop/update-key.txt`, the private key is outside the repository (mode 600, under the user's config folder) and is never printed, logged or committed. `cargo xtask check` gained the `update key` check for exactly that.

**The first full-gate run of this change ran out of disk.** Cargo rebuilt test binaries after the new xtask dependency changed the lock, and the disk (shared with another session's build) filled: the run stopped with `No space left on device` before the tests finished. Nothing was skipped or weakened. The same `cargo xtask verify` ran again from a fresh target directory without debug info, which is what the Green output below records.

## Green

**Focused runs, one cargo at a time per workspace:**

| Run | Result |
| --- | --- |
| `cargo xtask update-key` | wrote `desktop/update-key.txt` (base64 of the 32-byte public key) and the private key outside the repository; a second run refuses until `--replace` |
| `cargo test -p xtask --locked` | 65 passed, 0 failed (includes the release-workflow and manual-download tests and the extended scenario scan) |
| `cargo xtask check` | 18 checks ok, including the new `update key`; the `scenarios` check reads `desktop/` and `xtask/` code and tests too |
| `cargo clippy -p xtask --all-targets --locked -- -D warnings` | clean |
| `cargo test --manifest-path desktop/Cargo.toml --quiet --locked --offline` | 27 passed, 0 failed, 19 ignored (the packed walks) |
| `cargo fmt --manifest-path desktop/Cargo.toml --check` | clean |
| `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --all-features -- -D warnings` | clean (the trial hooks included) |
| `FACTKEEP_APP=desktop/target/tested/Factkeep.app cargo test --manifest-path desktop/Cargo.toml --test packed -- --ignored --test-threads=1` | 19 passed, 0 failed (the 13 existing packed walks and the 6 new update walks) |
| the same packed run without `--test-threads=1` | 19 passed, 0 failed |
| `cargo xtask release-manifest` dry run on two invented zips (version 9.9.9, invented notes) with the real key | `latest.json` (761 bytes) and `latest.json.sig` (89 bytes, 88 base64 + newline); the signature verified with the committed key in Node's Ed25519 and in the desktop verifier, and not after tampering or with another key; sizes and SHA-256 matched; missing zips or notes failed naming the file |
| `cargo test --manifest-path desktop/Cargo.toml --test packed` with the real dry-run manifest sample (real public key) | the desktop verifier accepted version 9.9.9 with both downloads |

**The full gate passed on the tree of this change.** `cargo xtask verify` ran as a managed background job on 1 January 2027 (about 20:11–20:27), from a fresh target directory without debug info because the old one had filled the disk:

```text
CARGO_TARGET_DIR=/tmp/fk-upd-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo xtask verify
```

Its output, shortened to the headings, the checks and the totals, is below; the full log had 1084 lines and no `FAILED`, and the last line says `verify passed`:

```text
== format
== lint
== checks
ok    desktop      does not prove: what the shell does by itself. The walks of the packed app try a call from a page
ok    update key   does not prove: that the private key is kept outside the repository in a form this check does not read, or that an update signed ...
ok    boundaries   does not prove: that code sits in the right crate
ok    purity       does not prove: that an outside crate they use is pure
ok    routes       does not prove: that a route answers what its description says: the tests of the server compare that
ok    page links   does not prove: that no link is compared under another name than `link`, `source` or `about`
ok    web          does not prove: that code sits in the right folder
ok    web words    does not prove: that nobody puts such a word together from two parts
ok    web keys     does not prove: that the reason of a file on the list still holds, or that a key does what its name says
ok    web hands    does not prove: a click that a part of ours passes on, and whether the way with keys is a good one
ok    packages     does not prove: that a package on the list is harmless, or that its licence is the one written there
ok    scenarios    does not prove: that the named test really checks what the scenario says
ok    notes        does not prove: that a note is true
ok    evidence     does not prove: that the pasted output is real
ok    links        does not prove: that web links work
ok    index        does not prove: that the notes are worth reading
ok    constitution does not prove: that the rules are good ones
ok    private      does not prove: that no private name or number is mentioned: a person must read for that
== app types
== app types of the views
== app tests
 Test Files  221 passed (221)
      Tests  1348 passed (1348)
== app
the first load: 199494 bytes packed, of 200000
== tests
running 95 tests (factkeep bin)
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.53s
...
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s   (xtask)
...
running 1195 tests (factkeep server)
test result: ok. 974 passed; 0 failed; 221 ignored; 0 measured; 0 filtered out; finished in 257.09s
... (all other packages and test binaries: 0 failed)
== desktop format
== desktop lint
== desktop tests
running 27 tests
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.26s
running 19 tests
test result: ok. 0 passed; 0 failed; 19 ignored; 0 measured; 0 filtered out; finished in 0.00s
== specs
✓ change/update-the-desktop-app
...
Totals: 91 passed, 0 failed (91 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

**Archiving.** Before the archive the `scenarios` check was extended to read code and tests under `desktop/` and `xtask/` (never a build folder), with a unit test of its own; the four release scenarios got markers and tests (`A draft release` and `Manual download still works` as new tests in `xtask/src/update.rs`, `A manifest made by hand` and `The signing key is missing` on the existing manifest and missing-secret tests). `cargo test -p xtask --locked` then had 65 passed and `cargo xtask check` 18 ok. The decision note `D-the-desktop-updates-itself` was written, and `cargo xtask archive update-the-desktop-app` was run: verify passed before and after, and the change moved into `knowledge/changes/archive/`.

```text
VERIFY_EXIT=0
```

## Walkthrough

**A real-key walk of the trial packed app, with the real public key and a local signed feed.** A trial build (`desktop/pack.sh target/release/factkeep --trial`) was copied to a real (non-symlinked) folder beside a temporary data folder; a space and a page (`walk/seed-page`, title “The page to keep”, text “Peas count: 12.”) were made. A fake newer app 0.4.1 was built from the trial app (version raised in `Info.plist`, its `factkeep` reporting `factkeep 0.4.1`, ad-hoc signed) and two invented zips named for the two Mac processors were made; `FACTKEEP_UPDATE_KEY` held the real private key (trimmed, read from the owner's out-of-repo key file) and `cargo xtask release-manifest --version 0.4.1 …` wrote `latest.json` and `latest.json.sig`. For the local HTTP feed the two download URLs were rewritten to the loopback address and the exact bytes re-signed with the same real key; the app used no test key override. Dialog answers came from the existing trial answers (`FACTKEEP_TRIAL_ANSWERS`), and the menu was clicked once through System Events; the other paths (Restart Now with an agent at work's “yes”, the alert wording, the duplicate-lock and symlink cases) are covered by the 19 packed tests.

- **Offer → Update → Restart Now.** Old app 0.4.0 and its server exited (code 0); the new app and server started from the replaced bundle; the bundle's `Info.plist` said 0.4.1 and `factkeep --version` said `factkeep 0.4.1`; `updates/` was removed; the page answered 200 with its title and text kept; the data files (`facts.db`, `settings.db`, the file blobs) were unchanged; the notes said `Factkeep 0.4.1 is available` and `Factkeep 0.4.1 is ready`; the feed saw `/latest.json`, `/latest.json.sig` and the `aarch64-apple-darwin` zip, all 200.
- **An agent at work.** A task was claimed by `agents/walker`; with the answer `at work=Cancel` the offer and ready dialogs came, then `walker is at work`; the old app and server stayed running, the bundle already 0.4.1, `updates/previous/Factkeep.app` (0.4.0) and `updates/` kept, the page answered 200 and the data was unchanged. The “yes” branch is the packed test `restarting_with_an_agent_at_work_after_a_yes_opens_the_new_version`, which passed.
- **A tampered manifest.** After signing, one word of the manifest changed (`keeps the page` → `keeps the PAGE`). The automatic check wrote `Factkeep could not check for updates: The update manifest is not signed by Factkeep. The update was refused; nothing was changed.` to the log; clicking **Check for Updates…** on the real menu showed the same alert. The bundle stayed 0.4.0, no `updates/` or backup was made, the page still answered 200, and the feed saw only the manifest and its signature twice (auto and manual), never a zip.

The walk's temporary folders, apps, servers and scripts were removed afterwards.

## Not run

- **The real GitHub release workflow was not run.** No tag was pushed, no draft release was made and no secret was set in GitHub. The workflow's `draft` job was changed and parsed (jobs: check, verify, build, desktop, draft); `cargo xtask release-manifest` was exercised locally with the real key on invented zips, and with a missing or wrong key. A published draft still needs the owner's `FACTKEEP_UPDATE_KEY` secret in the `release` environment.
- **No real pointer click on the dialogs.** The dialogs were answered through the existing trial answers of a trial build; the menu item was clicked through System Events; the key, the manifest and the signature were real. A release build (without the `trial` feature) was not clicked through by hand; its hooks are compiled out and `cargo xtask check` holds it.
- **No notarized or Developer ID-signed app.** The app is ad-hoc signed and not notarized, as before; an update is verified by Factkeep's update key, its size and SHA-256, the version and the app's own code signature, not by Apple. A first install from a browser still needs the allow step; a Mac can treat a replaced, not-notarized app more strictly on some versions.
- **No Windows or Linux app.** Only macOS is built, and a non-macOS build says that Factkeep updates itself on macOS only.
- **Nothing was pushed, tagged, released or published.**
