# Tasks

## 1. What is true about staleness

- [x] 1.1 A test whether a yes makes something stale. It does not. Test: `cargo test -p factkeep-team --test control a_new_version_makes_stale`

## 2. The server

- [x] 2.1 The shape, and a route that gives nothing yet. Failing tests for each scenario. Files: `crates/server/src/graph.rs`, `crates/cli/tests/server/graph.rs`. Test: `cargo test -p factkeep --test server graph::`
- [x] 2.2 All rests and links of a space from the index. Test: `cargo test -p factkeep-server index::`
- [x] 2.3 Who made and who approved each thing, and what waits, from the team. Test: `cargo test -p factkeep-team`
- [x] 2.4 Joining them, how each thing stands, one place, and what a reader may not see. Test: `cargo test -p factkeep-server graph::`
- [x] 2.5 Numbers for 5,000 pages and 20,000 lines. The most, `docs/limits.md`, `docs/openapi.json`. Test: `cargo test -p factkeep-server api::`

## 3. The page

- [x] 3.1 `web/app/graph`, loaded only when it is opened, drawn as the design. Test: `pnpm test`
- [x] 3.2 A walk with real clicks against the server. Test: `cargo test -p factkeep --test walk`

## 4. The end

- [ ] 4.1 Everything. Test: `cargo xtask verify`
