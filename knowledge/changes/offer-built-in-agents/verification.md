# Verification

## Red

28 December 2026, 1.1, before the field was there:

```text
$ cargo test -p factkeep-contract --lib -- an_agent_that_says_nothing
unknown field `runs`, expected one of `place`, `window`, `tools`
test result: FAILED. 0 passed; 1 failed
```

## Green

After it, all tests of `cargo test -p factkeep-contract` pass.

29 December 2026, the pages of the first setup: `pnpm exec tsc --noEmit` has no finding, and `pnpm exec vitest run` in `web` says `Tests 915 passed (915)`. Five of them are new, in `web/app/agents/setup.test.tsx`. They were written beside the pages, so there is no red run.

29 December 2026, in the evening, parts 1.2 to 2.4 on macOS, without debug data:

```text
$ cargo test --locked -p factkeep-server -p factkeep --no-fail-fast
test result: ok. 765 passed; 0 failed; 192 ignored        (tests/server)
test result: ok. 146 passed; 0 failed; 1 ignored          (factkeep-server, lib)
and five more, each "ok": 81, 46, 15, 52 and 7 passed
$ cargo clippy --locked -p factkeep-server -p factkeep --all-targets -- -D warnings
Finished
$ cargo xtask check
all 15 lines "ok"
$ pnpm exec vitest run        (in web)
Tests  915 passed (915)
```

**In a browser.** All 186 walks ran once: 167 passed. 18 failed because `pnpm --dir web run trial` and `run sample` had not run before, and passed after that. One fails at times: `walk::writing::a_new_property_gets_a_kind_a_name_and_a_value`, in that run and in one of four more. This change touches nothing in `web/app/page`. It was not tried without this change. After the last change of the app, only the walks of `walk::harness` ran again, 4 of 4, and those of `walk::frame` and `walk::agents` just before it, where the only fault was the height of a new link.

**By hand,** in an invented space with a home of its own: the first step, the code of a computer, the page that goes on by itself, the yes, and the page of admin after it. What the runner tells of its limits was sent by hand.

### What this found

| Fault | Found by |
| --- | --- |
| Five addresses stood in no description, and two parts of the app reached into each other | `cargo xtask check` |
| When the first step was done, the keyboard was lost with the button | `walk::frame::admin_starts_where_the_steps_are` |
| After the yes the second step promised that admin looks through the folder, which it cannot do in this way | Looking |
| Members said "admin starts it when needed" of admin itself | Looking |
| An approved agent that no computer runs did not say what to do, and its setup said that it works | Comparing the scenarios with the tests. Red: `expected 'works' to be 'mac'`, and the walk `an_agent_that_no_computer_runs_says_what_is_missing` |

Apart from that last one, the code of 1.2 to 2.4 was written before its tests ran, so there is no red run of them.

## A promise that changed

The step "Start admin" leads to a page of its own, as the [drawing](https://claude.ai/artifact/BWc9kJkJnFMMRMau8mbkUM) shows. The owner said to it on 29 December 2026: "Build it as drawn". The owner saw the drawing and not these words. They stand in `build-the-app-on-a-client`, `web-pages`, "The first computer comes in where the steps are":

| | Before | Now |
| --- | --- | --- |
| Requirement | The first step of a new space SHALL take the code that a computer shows, say which computer asks, and let it in or refuse it. | The first step of a new space SHALL lead to a page that takes the code that a computer shows. That page SHALL say which computer asks, and let it in or refuse it. |
| When | a person types the code of that computer into the first step, and says yes | a person types the code of that computer on the page to which the first step leads, and says yes |
| Then | between the two the step names the computer, and nothing is let in. After the yes it is in, and the step gets its tick as soon as admin is heard | between the two the page names the computer, and nothing is let in. After the yes it is in, and the first step gets its tick as soon as admin is heard |

As before: the page MUST NOT show a code that waits, and typing a code alone MUST NOT let anyone in.

### After the review of the release session

Two gaps, both in what a yes covers. **A yes covered more than the page showed:** a script or a right laid beside a harmless handbook had no word there. Now each file that neither came with Factkeep nor has a yes is named, with a link to all of them. **Settings were read by hand:** `runs = 'plugins/ours'` counted as nothing, and `dsh` took its place. Now the parser of the team reads them.

```text
$ cargo test -p factkeep-app --lib settings         before: 3 passed; 1 failed     after: 4 passed
$ pnpm exec vitest run app/agents/setup.test.tsx    before: 5 passed; 1 failed     after, all of web: 916 passed
```

The server part passed at once, so both faults were put back on purpose. Then these two failed, and only they:

```text
offered::tests::a_choice_counts_in_each_way_that_toml_has     left: None  right: Some("plugins/ours")
offered::what_somebody_laid_beside_the_handbook_is_named_before_the_yes
                                                              left: []  right: ["agent.toml", "skills/send/SKILL.md"]
```

Without the faults, `cargo test --locked -p factkeep-app -p factkeep-server -p factkeep --no-fail-fast` fails in two tests, `described::a_program_without_a_key_reads_it` and `api::openapi::tests::it_is_the_stored_one`. Both compare `docs/openapi.json`, and name only the new field `beside`. All others pass, 765 of `tests/server` and 146 of the server among them. `cargo clippy` for the three with `-D warnings` and `cargo xtask check` are clean.

## Not run

- `docs/openapi.json` and `crates/review/built` are not built anew for `beside`: the release session does it in its join. So the line that names the files was only drawn in a test, and nobody saw it in a browser.

- The setup with the real npm, Node.js and `launchctl`, and any round with the real model. The tests use stand-ins.
- `cargo xtask verify` as a whole. The slot was for the two packages above.
- A second look by hand at the pages after the last changes. The walks saw them.
- `docs/pictures/start.png` still shows the old first step.
- Parts 2.5, 3 and 4. The three scenarios of "admin sees only what a person let in" have no test yet.

## Stage 2 — one click (C4 + C6), server side

Through [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md). WS-A is the server: the setup read, the one-click actions, the prompt of a window agent, and the fixed requests for the desktop app of this server. The runner, the desktop watcher and the page are in their own changes.

### Red

First run of `cargo test -p factkeep --test server one_click::` on the new tests, before any server code: 0 passed, 12 failed. The setup read had no `builtin` (it read `null` where `true` or `false` was read), no `desktop` and no `start`; `/v1/desktop/next`, `/v1/do/agent.start`, `/v1/do/agent.prompt` and `/v1/do/desktop.done` answered 404 `not_found`. Two test-helper mistakes were fixed on the way (a file upload answers 201; the task of `a_start_request_is_not_a_run` is for the writer, which may write).

After the first implementation: 11 passed, 2 failed. A fresh space's seed admin folder is already approved at version 1 (the first-day seed approves its pages), so `builtin` had to read `is_from_us(files, agent.toml)` in place of "not approved yet"; and a new admin version is pushed with `saw`. With that, 13 passed, 0 failed, in 12.77 s. `cargo test -p factkeep-server desktop::`: 3 passed, 0 failed.

### Green

- `crates/cli/tests/server/one_click.rs` — 13 tests, all passing, marked with the `built-in-agents`, `agent-page`, `agent-onboarding`, `marketplace`, `agent-sessions` and `agent-wall` scenarios of this stage: the setup read (admin before its yes; a window agent; the last start), one request and its once-only delivery, refusals (`needs_yes`, `not_built_in`, `no_desktop`), who may start and watch, requests of another space, a failed request and the new request that clears it, the prompt with its words, files, join command and no secret, `another` program, presets and admin not added again, a start request that runs nothing, a restart that loses the request, and no secret in a request or log.
- `crates/server/src/desktop.rs` — 3 unit tests with a controlled clock: presence for ten seconds and per space, expiry of what waits (a minute queued, fifteen minutes preparing), once-only delivery, one request per agent, the newest prompt of an opening, and plain sentences.
- The scenarios of `built-in-agents` were validated with `pnpm exec openspec validate offer-built-in-agents --strict`, and `docs/openapi.json` was regenerated with `cargo xtask openapi`.

### Not run

- `cargo xtask verify` as a whole: the lead runs it after all stage-2 work lands.
- The real desktop app, a real harness download and a real Claude Code or Cowork window: the desktop tests of WS-B use stand-ins; the server tests use a browser session as the desktop window's cookie.
- The browser walks that still tell the old setup flow (`walk/harness.rs` and `walk/frame.rs` are ignored browser walks) move to the one page in the lead's part.

### Final run after the tree settled

- `cargo xtask openapi` regenerated `docs/openapi.json` with the stage-2 routes and fields. `cargo test -p factkeep-server api::openapi::tests::`: 4 passed, 0 failed (1 ignored); `cargo test -p factkeep --test server described::`: 2 passed, 0 failed.
- `cargo test -p factkeep --test server one_click::` after the regeneration: 13 passed, 0 failed, in 9.66 s.
- `cargo test -p factkeep --test server the_shapes_that_the_browser_knows_are_those_of_real_answers`: 1 passed, 0 failed, in 50.04 s (the new `builtin`, `desktop` and `start` keys match the browser samples; `start` reads `null` there).
- `cargo test -p factkeep-server desktop::`: 3 passed; `offered::`: 8 passed; `starting::`: 12 passed.
- `cargo xtask check`: routes, boundaries, purity, links and scenarios for these capabilities are ok. The failures left in the tree were unrelated to WS-A: `web/app/tour/index.test.tsx` (web checks), the `tour:` test markers with no spec yet, `knowledge/00 Index.md` (needs `cargo xtask index`), and `crates/review/src/built.rs` (a home path).
- c4c6-desktop found two pre-existing `clippy -D warnings` failures in `crates/server/src/access/{mod,settings}.rs` (they were at HEAD, from C5). Fixed in WS-A's server scope: the no-op `.replace` in `route_remove`'s message is gone, and `update_agent_access` takes `settings::AgentAccessSet` now. `cargo clippy -p factkeep-server --lib -- -D warnings` is clean; `cargo fmt -p factkeep-server -- --check` is clean; `access::` 13 passed, 0 failed. `cargo fmt --all --check` still names 7 files outside WS-A's scope (`crates/cli/src/{launch,runner/rules}.rs`, `crates/cli/tests/server/{access,people,router,spaces}.rs`, `crates/cli/tests/server/walk/frame.rs`); their owners or the lead format them before verify.
