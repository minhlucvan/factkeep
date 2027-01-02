# Verification

On 2 January 2027, in the `factkeep-0.5` worktree on the Apple silicon Mac of this session; debug builds, warm shared target. Stage 2 was built in parallel by c4c6-server (server/prompt), c4c6-desktop (runner/CLI/desktop watcher), c4c6-web (agent page/add-agent/setup UI) and c4c6-walks (ignored walks), on top of C1, C5 and C7 (HEAD 4bc25c2e). No commits were made by the teammates; the lead integrated and ran the gate.

## Red

- Server (`c4c6-server`): before the server code, `cargo test -p factkeep --test server -- one_click::` → 0 passed, 12 failed (missing `builtin`/`desktop`/`start` fields and 404 on `/v1/do/agent.start`, `/v1/do/agent.prompt`, `/v1/desktop/next`, `/v1/do/desktop.done`). A first implementation run had 11 passed / 2 failed (admin seed `approved=1` made `builtin` false; admin push needed `saw`); rule and test fixed.
- Runner/CLI (`c4c6-desktop`): before `--click`, `set_up::one_click` → 3 failed (`unexpected argument --click` / usage instead of `needs_login`). Desktop mutation test (rules removed, then restored): `errand` tests 6 passed / 2 failed (`only_the_three_fixed_programs_are_opened`, `a_runner_starts_with_the_bundled_program_and_a_login_of_this_computer`).
- Web (`c4c6-web`): before the new modules, `pnpm --dir web exec vitest run app/agents app/space` → 8 files failed / 8 passed (16), 11 tests failed / 33 passed (44): missing new modules and the old page failing the new promises (no `/s/tea/agents/admin` link, no Add agent/presets, no With for admin).
- Walks (`c4c6-walks`): the server test target failed to compile first at `walk/agents.rs:449` (`line("writer")` not imported; fixed by importing `line` from `frame` and renaming the local); then compiled and clippy-clean.

## Green

Stage 2, as integrated (all runs in the `factkeep-0.5` worktree):

- Server: `one_click::` 13 passed; `desktop::` 3 passed; `offered::` 8 passed; `starting::` 12 passed; `shapes::` 1 passed; `api::openapi` 4 passed (1 ignored); `described::` 2 passed; `access::` 13 passed; `rename::` 8 passed; `create_space::` 5 passed; `set_up::` 11 passed (the one disk-wall test passes when at least 5 GB is free); `one_click_desktop::` 3 passed; `launch::` 6 passed; `app::` 29 passed; `walk::` compiled (ignored browser walks; `cargo clippy -p factkeep --test server -- -D warnings` clean).
- Web: `pnpm --dir web test` → 230 files / 1390 tests passed (after C3 and the tour); `pnpm --dir web types` → clean. Budget probe: first load 185,220 packed bytes of 200,000; create-space later part 47,807 packed of 160,000.
- Built app: `cargo xtask app` built the web into the server; first load under 200,000; `crates/review/built` includes the six tour pictures (561 files).
- Desktop: 35 unit tests passed; `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --all-features -- -D warnings` clean; `cargo check --features trial` ok; the 2 new packed tests are ignored (need a rebuilt trial app).
- Browser walks on the built app (headless Chrome, ignored): `walk::frame::a_new_space_is_made_in_one_form_and_no_key_is_shown` and `walk::a_person_looks_after_spaces` passed (by c3-create-space); the tour walk (six steps, Try it targets, read-only) passed (by c2-tour). Other updated browser walks are compiled but not run.
- Repo checks: `cargo xtask check` → every check ok (including scenarios, links, private, index, web, web words, web keys, web hands, packages); `cargo fmt --all --check` clean; `cargo clippy -p factkeep-server --lib -- -D warnings` clean.
- `pnpm exec openspec validate <change> --strict` for every touched open change (offer-built-in-agents, give-an-agent-its-page, add-from-a-marketplace, bring-a-team-into-a-space, run-dsh-agents, open-in-a-window, make-agents-ordinary-pages, build-the-app-on-a-client) → valid; this change has no spec of its own (all owners are updated in place).
- `cargo xtask verify` (the whole gate) and the archives are recorded in the lead's final report; the lead runs them after integration.

## Not run

- The desktop app itself by hand: the desktop watcher, a real Claude Code/Cowork/Codex window, a real npm download of the DeepSeek Harness, `launchctl bootstrap`, and the two new packed tests. `c4c6-desktop` tested the watcher with stand-ins and the CLI `--click` path on this Mac; no real harness was downloaded in tests.
- A Docker/boxed run and Windows/Linux; only macOS was tried.
- The journey walk (`walk/journey.rs` + `walk.js::journey`) still describes the old first-day form/admin text; it is updated with the journey refresh after C3 and C2 (open in `open-without-setup` task 7.1).
- `docs/film` scripts and `docs/plans/onboarding-ux` screenshots are refreshed separately; the new `docs/film/tour.mjs` captured the six tour pictures (real captures of the final stage 2+3 screens, invented Fernhill data).

## Final gate (lead)

On 2 January 2027 the lead ran the full gate on the integrated tree (`cargo xtask verify` with `CARGO_INCREMENTAL=0` and no debug info in the test profile):

```text
== format
== lint
== checks
== app types
== app types of the views
== app tests
== app
== tests
== desktop format
== desktop lint
== desktop tests
== specs
Totals: 98 passed, 0 failed (98 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

The server test binary: 1019 passed, 0 failed, 221 ignored. Web: 230 files, 1390 tests passed. Desktop unit tests: 35 passed, 21 ignored. The two prerequisite changes `add-a-three-minute-tour` and `create-a-space-with-an-assistant` were archived after this gate (their post-archive checks found only plan links to the moved folders, which were fixed); this change's delta is re-validated against the new main specs before its own archive.
