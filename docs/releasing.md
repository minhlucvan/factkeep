# Releasing

Only the owner releases. A version tag builds a draft on GitHub, and a person publishes it. crates.io is done by hand for the first version, because [crates.io requires it](https://crates.io/docs/trusted-publishing): "Your crate must already be published to crates.io (initial publish requires an API token)".

## Once, before the first release

On GitHub:

1. Make the repository public. On the Free, Pro and Team plans, [required reviewers](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments) and [build attestations](https://github.com/actions/attest) need that.
2. Create an environment named `release`. Add yourself as a required reviewer, and allow only tags that match `v*`. Do this before the first tag: GitHub [creates a missing environment by itself, with no protection](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
3. Add a ruleset for `main` that requires the `verify`, `windows` and `dependencies` jobs, and one for tags `v*` that lets only you create, move or delete them.
4. Turn on [private vulnerability reporting](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/configuring-private-vulnerability-reporting-for-a-repository). SECURITY.md depends on it.

On crates.io: sign in and confirm your email address. The crates must have their publish metadata, including the real repository address.

## Each release

1. On a branch, set the version in `Cargo.toml`: once under `workspace.package`, and once for each Factkeep crate under `workspace.dependencies`. Run `cargo update --workspace`.
2. In `CHANGELOG.md`, rename `Unreleased` to `## [0.1.0] - YYYY-MM-DD`. Complete every line marked for the lead. The release stops if one is left.
3. Run the gate and a practice publish. The second command uploads nothing.

   ```bash
   cargo xtask verify
   cargo publish --workspace --dry-run --locked
   ```

4. Merge to `main`, wait for CI, then tag that commit.

   ```bash
   git switch main && git pull
   git tag -a v0.1.0 -m "Factkeep 0.1.0"
   git push origin v0.1.0
   ```

5. The [release workflow](../.github/workflows/release.yml) checks the tag, runs CI again, and builds and starts the program on five systems. Then it waits for your approval and creates the draft.
6. Download the file for your computer from the draft and try it.
7. Publish the crates, as below. This cannot be undone, so it comes after the draft has been tried.
8. Publish the draft.

**If the workflow fails** before the draft, fix the cause on `main`, delete the tag and tag again. Once a crate is published, never move the tag: release a new patch version. Delete a leftover draft before you run the workflow again.

## Publish the crates

Create an API token on crates.io with the scopes `publish-new` and `publish-update`, and a short life. `cargo login` asks for it.

Order matters, because each crate needs the ones before it. For the first version, so does the pace: crates.io accepts [five new crates at once, then one every ten minutes](https://crates.io/docs/rate-limits).

```bash
git switch --detach v0.1.0
cargo login
cargo publish --locked -p factkeep-contract -p factkeep-core -p factkeep-store-memory -p factkeep-store-sqlite -p factkeep-store-vault
```

Ten minutes later:

```bash
cargo publish --locked -p factkeep-app
```

Ten minutes after that:

```bash
cargo publish --locked -p factkeep
cargo logout
```

Then delete the token on crates.io, and check the result with `cargo install factkeep --locked --version 0.1.0`.

`factkeep-conformance` and `xtask` are not published. A crate added later goes in before the first crate that uses it.

**If it stops halfway**, run the command again with only the crates that are not on crates.io yet. A [published version is permanent](https://doc.rust-lang.org/cargo/reference/publishing.html). `cargo yank` only stops new projects from choosing it.

## After the first version

[Trusted Publishing](https://crates.io/docs/trusted-publishing) can replace the token. It gives the workflow a key that lasts 30 minutes, so no secret is stored. For each crate on crates.io, open Settings, then Trusted Publishing, and name this repository, the workflow `release.yml` and an environment. Then add a job to the workflow that uses `rust-lang/crates-io-auth-action` and runs `cargo publish --workspace --locked`. It is not there yet, because it could not work for the first version.

## What the downloads need

| File | Runs on |
| --- | --- |
| `*-unknown-linux-musl.tar.gz` | Any Linux with the same processor. The C library is built in |
| `*-apple-darwin.tar.gz` | macOS. The program is not signed by Apple, so macOS blocks it when a browser downloaded it, until the person allows it in System Settings |
| `*-pc-windows-msvc.zip` | Windows on x64. The C runtime is built in |

The Markdown store also needs `git` on the computer.
