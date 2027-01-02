# Verification

On 1 January 2027, on the Apple silicon Mac of this session, in the worktree of `release/0.5`, with Node 24 and pnpm 12. The worktree started from `70c77fac` and the change is uncommitted until the last step below. The folder of the tests is a fresh `Folder::new` in a temporary folder, and every server test is started with a test `FACTKEEP_VAULT_KEY` (64 hex digits), so no test touches the login Keychain or a real key file.

## Red

**The route guard caught the access module's own method first.** `cargo xtask check` failed `routes` on `crates/server/src/access/mod.rs` at ten `state.route(...)` calls: the check reads every `.route(` outside the table as a router address and the access state method had that name. `State::route` was renamed to `State::route_of` (its settings method and call sites); the same check then passed. The index check also failed on the new change until `cargo xtask index` ran.

**The launch tests did not compile.** `cargo check --workspace --all-targets` stopped the server test binary on `crates/cli/tests/server/launch.rs:160`:

```text
error[E0271]: type mismatch resolving `<&[&str] as IntoIterator>::Item == &str`
   --> crates/cli/tests/server/launch.rs:160:83
error[E0599]: the method `collect` exists for struct `std::iter::Chain<...>`, but its trait bounds were not satisfied
   --> crates/cli/tests/server/launch.rs:160:89
```

The fixture chained `more` (a `&[&str]`) instead of `more.iter().copied()`, and the `Seeded` fields had an unused `model`. Fixed in the fixture; the whole workspace then compiled.

**Every profile write returned 500 `storage` until the grants query was fixed.** On the first integration runs, router's e2e file had 14 tests and 0 passed, launch had 6 failed and 1 passed, `set_up` had 1 failed and 7 passed, and `access::a_run_and_a_launch_get_a_profile_token_and_never_a_provider_key` failed at `POST /v1/do/vault.add` with `500 {"code":"storage"}`. The server log said:

```text
no such column: rowid in SELECT profile, entry, how FROM grants ORDER BY rowid
```

`grants` (and `usage`, `assignments`) are `WITHOUT ROWID` tables. `State::load` and `uses_of_day` now order by `profile, entry` and by `route, profile`; the same files and tests passed afterwards (counts below).

**Clippy with warnings denied failed.** `cargo clippy --quiet --workspace --all-targets --locked -- -D warnings` exited 101: five errors in `crates/server/src/access` (an unused `seal::Where` import in the token tests, `too_many_arguments` on `update_profile` and `add_use`, `type_complexity` on the seven-field `Fields` tuple of `add_in`, a useless `format!`), then one more in `crates/cli/src/launch.rs` (`needless_return` on the `exec` error). The two wide helpers carry a justified `#[allow(clippy::too_many_arguments)]`, the tuple became a local struct, and the return was dropped. The same command then exited 0.

**Formatting was not clean.** `cargo fmt --all --check` exited 1 with diffs in the new and edited files; `cargo fmt --all` was run and the check is clean.

**The full gate found three more guards to satisfy, one at a time** (each was fixed, then the test was re-run):
- `command_line::the_help_is_short_and_whole` failed with `3049 characters`: the new `launch` row in `help.txt` pushed `factkeep --help` over its limit of 3,000. The check was left as it is; `help.txt` was shortened (the `find`, `add`, `set`, `--due`, `--store` and `For a team` lines say the same in fewer words), and the test passed.
- `reads::every_read_has_a_mark_and_refuses_what_it_does_not_know` panicked at `reads.rs:110` (`Option::unwrap()` on `None`): the new query-less reads (`/v1/vault`, `/v1/models`, `/v1/profiles`) answered `200` to `?colour=red` instead of refusing it. Their three handlers now read their query as `Nothing` with the same `asked` guard as the other reads (the launch preview already did), and the test passed; the server suite is 974 passed, 221 ignored.
- `factkeep-review`'s `pages_stay::the_pages_of_this_repository_stay_as_they_are` reported “a part is unknown” for the API table of `design.md`: two cells held a bare `|` (`route: string|null`, `program=claude|codex`) and broke the table. The cells were reworded (`string or null`, `claude (or codex)`), and the test passed.

**Verify was retried after disk-full attempts.** Runs of `cargo xtask verify` stopped in the tests step with `No space left on device` while linking test binaries: this worktree's build and another session's filled the disk. Nothing in the code was weakened or skipped; deleting this worktree's `target/debug/incremental` (a build cache of its own) made room, and the same command then passed. A first `cargo xtask check` run had also failed on disk full before that.

**The builds ran out of disk.** While several cargo builds ran together, linking failed with `No space left on device` and the cargo target folders were cleared. The tree was checked again from a cold target (`cargo check --workspace --all-targets`), then built one target at a time. No code was changed for this; the disk was the limit.

## Green

**Focused runs, one cargo at a time:**

| Run | Result |
| --- | --- |
| `cargo test -p factkeep --bin factkeep` | 95 passed, 0 failed (runner, profile, rules, proxy and launch unit tests) |
| `cargo test -p factkeep-server --lib access` | 8 passed, 0 failed |
| `cargo test -p factkeep-server --lib router` | 9 passed, 0 failed |
| `cargo test -p factkeep-server --lib api::openapi` | 4 passed, 1 ignored (the write test) |
| `cargo test -p factkeep --test server access` | 11 passed, 0 failed |
| `cargo test -p factkeep --test server router` | 14 passed, 0 failed |
| `cargo test -p factkeep --test server launch` | 7 passed, 0 failed |
| `cargo test -p factkeep --test server set_up` | 8 passed, 0 failed (the legacy four questions and the profile path's three) |
| `cargo test -p factkeep --test server boxed::` | 17 passed, 0 failed (including `an_agent_in_a_box_runs_with_its_profile`) |
| `cargo test -p factkeep --test server described` | 3 passed, 0 failed |
| `cargo test -p factkeep --test server shapes` | 1 passed, 0 failed |
| `cargo test -p factkeep --test documents the_reference_names_everything` | 1 passed |
| `cargo xtask check` | 17 ok, exit 0 |
| `pnpm --dir web test` | 221 files, 1348 tests passed |
| `pnpm --dir web run types` | no errors |
| `cargo xtask app` | 565 files; the first load is 199,494 bytes packed, of 200,000 |

**The full gate passed on the tree of this change.** `cargo xtask verify` ran as a managed background job; the output is below, and the last line says `verify passed`.

```text
== format
== lint
== checks
ok    desktop      does not prove: what the shell does by itself. The walks of the packed app try a call from a page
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
app/settings/index.tsx: 27908 bytes packed, of 160000
... (each part of the app, all within its own limit)
== tests
running 95 tests (factkeep bin)
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.59s
...
running 1195 tests (factkeep server)
test result: ok. 974 passed; 0 failed; 221 ignored; 0 measured; 0 filtered out; finished in 256.38s
...
(all other packages and test binaries: 0 failed)
== desktop format
== desktop lint
== desktop tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
...
== specs
✓ change/secrets-models-and-profiles
...
Totals: 89 passed, 0 failed (89 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

The job ended with `VERIFY_EXIT=0`. The output above is shortened to the headings, the checks, the app counts and the test totals; the full log had 1046 lines and no `FAILED`.

```text
VERIFY_EXIT=0
```

## Walkthrough

**The CLI and the server were walked by the integration tests, with the real `factkeep` binary and a real server over sockets, not by hand:**

- **Vault.** A known service, a general secret and a plain value are added and listed; the secret is never returned, and the sealed `vault.db` and a server backup hold no secret in clear; a read-only person sees no value; an agent is refused; a writer cannot change the vault; a missing master key and a wrong key are clear refusals while the rest of the server goes on. `the_vault_and_a_backup_hold_no_secret_in_clear` makes a real `server backup` and searches the copy.
- **Models and routes.** A route is added, a mixed door is refused, adding a provider to a used route needs a yes, and a key is chosen from the route; custom providers are added with `protocol` and `base_url` (loopback HTTP allowed only for loopback). Router tests use loopback stand-in providers and try: the provider key added, fallback to the next model, no fallback on 400, no fallback after a stream begins, streaming passed as it arrives, errors with no key, and token and call counts per route and profile.
- **Profiles.** Grants are environment or tools-only; a reserved env name and a model provider's host are refused; an agent gets Default or its own profile, its page and setup say which; removing a used profile is refused; a removed grant is absent from the next start. The preview has names and a command and no value; the launch environment of Claude carries `ANTHROPIC_BASE_URL` and a `fkp_` token, not a provider key; an agent's login is refused.
- **Runner and setup.** A real runner, proxy and router start an agent in a box with a profile and a loopback provider, and its next start has no removed grant. The old `runner.toml` path (model, model_at and key) still runs directly in its 16 legacy boxed tests. `factkeep runner setup` takes three questions and writes no key, model or model address with a profile that resolves, and its four-question legacy test still passes.
- **`factkeep launch`.** With fake `claude` and `codex` programs that record their environment: the model variables point at the router with a profile token, the profile's environment grants are there, inherited model and Factkeep variables are gone, no provider key appears, `--show` lists names without values, `--json` without `--show` is refused, and an agent or session is refused.
- **The browser part.** `web/app/access/*.test.tsx` covers Vault, Add a service, Models, Profiles and the launch dialog; the agent page's profile row and menu, the new-agent profile, setup copy, the settings deep links and the shape samples are typed against `web/client/shapes.ts` and compared with real answers in `crates/cli/tests/server/shapes.rs` (now including `vault`, `models`, `profiles` and `launch`).

**The browser was not walked by hand,** and no real Claude Code or Codex program or real provider was called: the loopback stand-ins played the provider and the fake programs played the CLIs. The screens are covered by the component tests, `tsc` and the app build check instead.

## Not run

- **The packed desktop walks:** `verify` prints “not run: the walks of the packed desktop app, see desktop/tests/packed.rs”. Nothing in `desktop/` was changed.
- **The macOS login Keychain path for the master key**, and creating a key file on first use: the tests set `FACTKEEP_VAULT_KEY`, so the Keychain (`dev.factkeep.vault`), the `security -i` creation and the key-file fallback are untested through the real desktop; the seal, the key id and a missing or wrong key are tested through the environment key and a wrong one.
- **A real model call.** No DeepSeek, Anthropic, OpenAI or OpenRouter key was used; every router, proxy and runner test calls a loopback stand-in, and the token and call counts are checked there.
- **The browser walk of the built app by hand.** See the end of the walkthrough.
- **Through Factkeep header injection, a pricing table, cloud accounts, hosted models, billing, sync, shared space vault, OAuth, cross-protocol translation and the desktop updater.** They are not in this pass; [design.md](design.md#narrower-than-the-concept-in-this-pass) lists the narrower places, and the desktop updater is its own pending change.
- **`cargo xtask archive`** was not run: the change stays open for the owner to read (the workflow follow-up in tasks.md).
- **Nothing was pushed, tagged, released or published.**
