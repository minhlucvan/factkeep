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

## A promise that changed

The step "Start admin" leads to a page of its own, as the [drawing](https://claude.ai/artifact/BWc9kJkJnFMMRMau8mbkUM) shows. The owner said to it on 29 December 2026: "Build it as drawn". The owner saw the drawing and not these words. They stand in `build-the-app-on-a-client`, `web-pages`, "The first computer comes in where the steps are":

| | Before | Now |
| --- | --- | --- |
| Requirement | The first step of a new space SHALL take the code that a computer shows, say which computer asks, and let it in or refuse it. | The first step of a new space SHALL lead to a page that takes the code that a computer shows. That page SHALL say which computer asks, and let it in or refuse it. |
| When | a person types the code of that computer into the first step, and says yes | a person types the code of that computer on the page to which the first step leads, and says yes |
| Then | between the two the step names the computer, and nothing is let in. After the yes it is in, and the step gets its tick as soon as admin is heard | between the two the page names the computer, and nothing is let in. After the yes it is in, and the first step gets its tick as soon as admin is heard |

As before: the page MUST NOT show a code that waits, and typing a code alone MUST NOT let anyone in.

## Not run

- **The five addresses for these agents stand in the described table** since `cargo xtask check` named them: `/v1/offers`, `/v1/agent/setup`, and the actions `offer.take`, `agent.begin` and `agent.window`. Two parts of the app reached into each other, and what both need is beside them now. The text of `docs/openapi.json` is not renewed yet, and this newer state is not compiled.
- **The Rust of parts 1.2 to 2.4 compiled before that, and none of its tests was compiled or ran.** `cargo check --locked -p factkeep --bin factkeep --keep-going` ended with 0 on 29 December 2026, as the session of `claude/our-admin` told, which has this branch in its own. The three comments that it missed are there now. Not run yet: `offered.rs` and `set_up.rs` in `crates/cli/tests/server`, and the unit tests of `offered.rs` and `runner/setup.rs`. The large build waits for its slot beside 0.3. The code was written before a test failed.
- The browser walks, which were changed for the new pages.
- The setup with the real npm, Node.js and `launchctl`. The tests use stand-ins.
- `docs/openapi.json` does not have `runs` yet. The program writes that file, and its build waits for a slot beside the release of 0.1. Until then a test of `factkeep` that compares the two would fail.
- Parts 3 and 4.
