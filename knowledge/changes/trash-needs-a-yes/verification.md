# Verification

## Red

Not run. The tests of `crates/team/tests/leaving.rs`, `crates/cli/tests/server/places.rs`, `crates/sync/tests/round.rs` and of the app were written, but nothing was compiled, because the build belonged to others at that time. So there is no red output yet. It is made in the next slot: the tests against the code of `9f4eadeb`, with only the new types.

## Green

Not run.

`pnpm exec openspec validate trash-needs-a-yes --strict` says that the change is valid.

## Not run

All else: no build, no test, no `cargo clippy`, no `cargo xtask check` or `verify`, no walk, no `tsc` and no `vitest`, and no measure with 10,000 pages. `docs/openapi.json` and the built app are not made anew.
