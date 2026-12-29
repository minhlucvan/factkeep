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
