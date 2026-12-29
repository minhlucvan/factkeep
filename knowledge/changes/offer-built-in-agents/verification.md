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

## Not run

- **No Rust of parts 1.2 to 2.4 is compiled yet**, and so none of its tests ran: `offered.rs` and `set_up.rs` in `crates/cli/tests/server`, and the unit tests of `offered.rs` and `runner/setup.rs`. The large build waits for its slot beside 0.3. The code was written before a test failed.
- The browser walks, which were changed for the new pages.
- The setup with the real npm, Node.js and `launchctl`. The tests use stand-ins.
- `docs/openapi.json` does not have `runs` yet. The program writes that file, and its build waits for a slot beside the release of 0.1. Until then a test of `factkeep` that compares the two would fail.
- Parts 3 and 4.
