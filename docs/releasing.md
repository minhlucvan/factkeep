# Releasing

Only the owner releases. A version tag builds a draft on GitHub, and a person publishes it. crates.io is done by hand for the first version, because [crates.io requires it](https://crates.io/docs/trusted-publishing): "Your crate must already be published to crates.io (initial publish requires an API token)".

## Once, before the first release

### The name

Release 0.1 is called Factkeep: [the decision](../knowledge/decisions/D-first-release-is-factkeep.md). A name on crates.io stays for ever, so look at its limits before the first crate goes there. Look again whether the crate names are free.

### The crates

`Cargo.toml` is not ready to publish yet:

1. Under `workspace.package`, take out `publish = false` and add `repository`. Put `publish = false` into `crates/conformance/Cargo.toml`, `crates/example/Cargo.toml` and `xtask/Cargo.toml`, which stay here.
2. Under `workspace.dependencies`, give each Factkeep crate a `version` beside its `path`, but not `factkeep-conformance` and `factkeep-example`. With a version, Cargo would look for it on crates.io.
3. In `crates/store-remote/Cargo.toml`, change the dependency for tests to `factkeep-server = { path = "../server" }`. The server needs `store-remote`, and the tests of `store-remote` need the server. With a version, neither can be published first.
4. Give each published crate `repository`, `readme`, at most five `keywords`, `categories` and the two licence files.

The lead keeps a script for these four outside this repository. On 26 December 2026 it ran on a copy that had another name: `cargo xtask verify` passed, and `cargo package --workspace` packed and built all crates on macOS. Under this name nobody has tried it yet. Nothing was sent to crates.io.

### The app

Two things nobody has tried so far. Both have to happen before the first release, and [limits](limits.md) say so until then:

1. Someone who knows a screen reader goes through the app with it. [The steps](../knowledge/changes/build-the-app-on-a-client/listening.md) take about 20 minutes.
2. The app is opened and used in Safari.

### GitHub

1. Make the repository public. On the Free, Pro and Team plans, [required reviewers](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments) and [build attestations](https://github.com/actions/attest) need that.
2. Create an environment named `release`. Add yourself as a required reviewer, and allow only tags that match `v*`. Do this before the first tag: GitHub [creates a missing environment by itself, with no protection](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
3. Add a ruleset for `main` that requires the `verify`, `windows` and `dependencies` jobs, and one for tags `v*` that lets only you create, move or delete them.
4. Turn on [private vulnerability reporting](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/configuring-private-vulnerability-reporting-for-a-repository). SECURITY.md depends on it.

### The update key

The desktop app installs an update only when its manifest is signed with the Factkeep update key. Make the keypair once:

```bash
cargo xtask update-key
```

The command writes the public key to [desktop/update-key.txt](../desktop/update-key.txt), which is committed. It writes the private key outside the repository, by default to `~/.config/factkeep/update-key.secret`, and prints that path; `--key-file` chooses another place outside the repository. It refuses to run when `desktop/update-key.txt` already exists, so a second run cannot quietly replace the key. `--replace` overrides that for a key that was never released: an app that has the old public key refuses updates signed with a new one.

Copy the contents of the private key file into a GitHub secret named `FACTKEEP_UPDATE_KEY` in the `release` environment, which has a required reviewer. Both the public key file and the secret are one line of base64: the public key is 32 bytes, and the secret is the 32-byte private key. They must belong together: `cargo xtask release-manifest` refuses to sign when the secret's public key is not the one committed in `desktop/update-key.txt`. The key is made on your computer, not in CI, so a repository compromise alone cannot sign updates. Keep the private key out of the repository and never paste it into an issue, a log or a chat.

If the private key is lost, there is no signed update for the next version: people install that version by hand from the release, whose zips and `SHA256SUMS` still work. Changing the key needs a release signed with the old key whose app accepts both keys; this change uses one key, so a new key alone would be refused by an installed app. Keep a safe copy of the private key file.

### crates.io

Sign in and confirm your email address.

## Each release

1. On a branch, set the version in `Cargo.toml`: once under `workspace.package`, and once for each Factkeep crate that has one under `workspace.dependencies`. Set it too in `desktop/Cargo.toml`, `desktop/tauri.conf.json` and `desktop/Info.plist`; the release check stops if they differ, or if `Cargo.lock` or `desktop/Cargo.lock` kept the old version. Run `cargo update --workspace` and `cargo update --manifest-path desktop/Cargo.toml --workspace`.
2. In `CHANGELOG.md`, rename `Unreleased` to `## [0.1.0] - YYYY-MM-DD`. Complete every line marked for the lead. The release stops if one is left.
   For the first release, and whenever `PROTOCOL` in `crates/contract/src/wire.rs` went up since the last one, copy `docs/openapi.json` to `docs/openapi-N.json` with that number. Nobody changes this copy afterwards. A test compares each later description with it, and fails if an old program would miss something.
3. Run the gate and a practice publish. The second command uploads nothing.

   ```bash
   cargo xtask verify
   cargo publish --workspace --dry-run --locked
   ```

4. Walk through the web app in a real browser. The gate cannot do this, because it must not need a browser.

   ```bash
   cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
   ```

   It takes less than a minute after the build. It uses Chrome, Chromium or Edge if one is on your computer, without a window and with an empty profile, and downloads nothing. Without a browser it fails and says what it looked for. `FACTKEEP_TEST_BROWSER` can hold the whole path of another one of these. Do this also after each change to the files in `crates/review/page` and `crates/server/page`. Safari, Firefox and a real phone still need a look by hand.

5. Merge to `main`, wait for CI, then tag that commit.

   ```bash
   git switch main && git pull
   git tag -a v0.1.0 -m "Factkeep 0.1.0"
   git push origin v0.1.0
   ```

6. The [release workflow](../.github/workflows/release.yml) checks the tag, runs CI again, builds and starts the program on five systems, and builds the Mac app for Apple silicon and Intel. Then it waits for your approval. The `draft` job writes `SHA256SUMS`, runs `cargo xtask release-manifest` with `FACTKEEP_UPDATE_KEY` and the version from the tag, and attaches `latest.json` and `latest.json.sig` beside the two desktop zips and `SHA256SUMS`. When the `FACTKEEP_UPDATE_KEY` secret is missing, the job fails before making a draft and names the secret.
7. Download the program, and on a Mac the app, for your computer from the draft and try them.
8. Publish the crates, as below. This cannot be undone, so it comes after the draft has been tried.
9. Publish the draft.

**If the workflow fails** before the draft, fix the cause on `main`, delete the tag and tag again. Once a crate is published, never move the tag: release a new patch version. Delete a leftover draft before you run the workflow again.

## The update feed

The desktop app reads its update feed from the public repository:

- `https://github.com/minhlucvan/factkeep/releases/latest/download/latest.json`
- `https://github.com/minhlucvan/factkeep/releases/latest/download/latest.json.sig`

`latest.json` has this shape:

```json
{
  "version": "0.5.1",
  "published_at": "2027-01-15T00:00:00Z",
  "notes": "…the changelog text of this version…",
  "downloads": {
    "aarch64-apple-darwin": { "url": "https://github.com/minhlucvan/factkeep/releases/download/v0.5.1/factkeep-desktop-0.5.1-aarch64-apple-darwin.zip", "size": 35366789, "sha256": "…" },
    "x86_64-apple-darwin": { "url": "https://github.com/minhlucvan/factkeep/releases/download/v0.5.1/factkeep-desktop-0.5.1-x86_64-apple-darwin.zip", "size": 38325279, "sha256": "…" }
  }
}
```

`version` is the tag without its `v`; `published_at` is the UTC time the draft job signs the manifest; `notes` is the changelog section for the version; each download's `url` points at the release zip, with its size in bytes and its lowercase hex SHA-256. `latest.json.sig` is base64 of the 64-byte Ed25519 signature over the exact bytes of `latest.json`. The app checks the signature with the public key in [desktop/update-key.txt](../desktop/update-key.txt) before it reads the manifest, then checks that the version is newer, that the URL starts with `https://github.com/minhlucvan/factkeep/releases/download/`, and that the zip's size and SHA-256 match the manifest. The zips and `SHA256SUMS` are the same files as before; the manifest is added beside them.

To make and sign the manifest by hand for a dry run, without the draft job:

```bash
VERSION=0.5.1 FACTKEEP_UPDATE_KEY="$(cat ~/.config/factkeep/update-key.secret)" cargo xtask release-manifest
```

It reads `dist/factkeep-desktop-<version>-<target>.zip` for both Mac processors and `notes.md`, verifies the signature before writing, and writes `dist/latest.json` and `dist/latest.json.sig`. It refuses missing notes, missing zips, a missing secret, or a secret that does not match the committed public key.

The app is still signed ad-hoc and not notarized. An update is checked with Factkeep's update key and the app's own code signature, and the shell downloads it without a browser's quarantine mark, so updating does not need the first-install allow step. A first install from a browser still needs it, and Apple may treat a replaced, non-notarized app more strictly on some macOS versions. Developer ID signing and notarization remain the release owner's work: the same manifest, hash and `codesign` checks accept a properly signed app, and the workflow can sign and notarize the bundle before `pack.sh` zips it without changing the update manifest.

## Publish the crates

Create an API token on crates.io with the scopes `publish-new` and `publish-update`, and a short life. `cargo login` asks for it.

Fourteen crates are published. Order matters, because each crate needs the ones before it. For the first version, so does the pace: crates.io accepts [five new crates at once, then one every ten minutes](https://crates.io/docs/rate-limits). So the first version takes more than an hour.

```bash
git switch --detach v0.1.0
cargo login
cargo publish --locked -p factkeep-contract -p factkeep-core -p factkeep-store-memory -p factkeep-store-sqlite -p factkeep-store-vault
```

Then these, one at a time and in this order, with ten minutes before each:

```bash
cargo publish --locked -p factkeep-store-remote
cargo publish --locked -p factkeep-office
cargo publish --locked -p factkeep-app
cargo publish --locked -p factkeep-sync
cargo publish --locked -p factkeep-team
cargo publish --locked -p factkeep-mcp
cargo publish --locked -p factkeep-review
cargo publish --locked -p factkeep-server
cargo publish --locked -p factkeep
```

At the end:

```bash
cargo logout
```

Then delete the token on crates.io, and check the result with `cargo install factkeep --locked --version 0.1.0`.

`factkeep-conformance`, `factkeep-example` and `xtask` are not published. A crate added later goes in before the first crate that uses it.

**If it stops halfway**, run the command again with only the crates that are not on crates.io yet. A [published version is permanent](https://doc.rust-lang.org/cargo/reference/publishing.html). `cargo yank` only stops new projects from choosing it.

## After the first version

[Trusted Publishing](https://crates.io/docs/trusted-publishing) can replace the token. It gives the workflow a key that lasts 30 minutes, so no secret is stored. For each crate on crates.io, open Settings, then Trusted Publishing, and name this repository, the workflow `release.yml` and an environment. Then add a job to the workflow that uses `rust-lang/crates-io-auth-action` and runs `cargo publish --workspace --locked`. It is not there yet, because it could not work for the first version.

## What the downloads need

| File | Runs on |
| --- | --- |
| `*-unknown-linux-musl.tar.gz` | Any Linux with the same processor. The C library is built in |
| `*-apple-darwin.tar.gz` | macOS. The program is not signed by Apple, so macOS blocks it when a browser downloaded it, until the person allows it in System Settings |
| `*-pc-windows-msvc.zip` | Windows on x64. The C runtime is built in |
| `factkeep-desktop-*-aarch64-apple-darwin.zip` | `Factkeep.app` for macOS on Apple silicon. Unzip it and move the app to Applications. It is not signed by Apple, so macOS blocks it when a browser downloaded it, until the person allows it in System Settings |
| `factkeep-desktop-*-x86_64-apple-darwin.zip` | `Factkeep.app` for macOS on Intel. As above |

The Markdown store also needs `git` on the computer.

**0.4.0 is the first release that runs this workflow.** Since it was written, the program got a client and a server for teams. They bring a second library in C, `aws-lc-sys`, for TLS. It needs a C compiler for each system, and on Windows the release build uses its prebuilt assembler (`AWS_LC_SYS_PREBUILT_NASM=1`), as its own README says.

The files for a service, a container and a proxy in `deploy` are not part of a release. They are used from a copy of the repository.
