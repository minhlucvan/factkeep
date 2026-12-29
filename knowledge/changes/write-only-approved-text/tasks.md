# Tasks

0.2.0 is out, and the owner said go on 29 December 2026.

- [ ] 1.1 Archive `bring-a-team-into-a-space`, so that `folder-sync` is a spec that can be changed. It waits: `cargo xtask archive` runs four tests of DeepAgent that the owner has not allowed yet. Until then this change stays open too, and `openspec validate --all --strict` passes with a note
- [x] 1.2 One rule for what is approved, with a mandate and a move, used by the index of the team too. Files: `crates/core/src/artifact/standing.rs`, `crates/team/src/index/mandates.rs`. `cargo test -p factkeep-core -p factkeep-team`
- [x] 1.3 The step for one file with the version that it follows, and a table of all cases. Files: `crates/core/src/folder/mod.rs`. `cargo test -p factkeep-core folder`
- [x] 1.4 The record of format 2, with `follows` and who wrote the file, and reading format 1. Files: `crates/sync/src/index.rs`. `cargo test -p factkeep-sync`
- [x] 1.5 A yes, a no, a yes taken back, the trash, a move and a mandate reach the file. Files: `crates/sync/src/judging.rs`, `crates/sync/src/round.rs`, `crates/sync/src/moving.rs`, `crates/sync/tests/round/approved.rs`. `cargo test -p factkeep-sync`
- [x] 1.6 A file that a person changed is joined with what waits, and keeps their text. Files: `crates/sync/src/round.rs`, `crates/sync/src/send.rs`. `cargo test -p factkeep-sync`
- [x] 1.7 The first round after the update, with many files, and an older program that refuses. Files: `crates/sync/src/round.rs`. `cargo test -p factkeep-sync`
- [x] 1.8 The tests that stop a round at every call, and those with two computers, with approved and waiting pages. Files: `crates/sync/tests/round.rs`. `cargo test -p factkeep-sync`
- [x] 1.9 `kept_back` and `not_approved` with each round, with a stranger, a reader, a closed place and an older program. Files: `crates/team/src/shapes`, `crates/server/src/in_step.rs`, `crates/cli/tests/server/folders.rs`. `cargo test -p factkeep --test server folders`
- [x] 1.10 The words of the command and of the page. Files: `crates/cli/src/folder.rs`, `web/app/page`. `web/node_modules/.bin/vitest run --root web`
- [x] 1.11 Measure the first round and a quiet one with 5,000 notes, before and after, and write both into `docs/limits.md`
- [x] 1.12 Change `docs/folder.md` and `docs/limits.md`, which say that a file does not wait for a yes. Say there too that the program must be updated on each computer
