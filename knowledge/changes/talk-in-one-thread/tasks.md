# Tasks

## 1. The contract

- [x] 1.1 `to` and `mentions` of a review, `thread` and `so_far` of a question, the shapes. Files: `crates/contract/src/{artifact,task}.rs`, `crates/team/src/shapes/threads.rs`. `cargo test -p factkeep-contract`

## 2. The team

- [x] 2.1 Begin, reply, resolve, open again, with each refusal. Files: new `crates/team/src/talking.rs`, `crates/team/src/reviewing.rs`, new `crates/team/tests/talking.rs`. `cargo test -p factkeep-team --test talking`
- [x] 2.2 Agents that are named, and the answer as a reply. Files: `crates/team/src/{talking,under}.rs`. `cargo test -p factkeep-team --test talking --test questions`
- [x] 2.3 Reading, with those of before. People who are named, in Today. Files: `crates/team/src/{talking,day}.rs`. `cargo test -p factkeep-team --test talking --test day`

## 3. The ways in

- [ ] 3.1 The addresses, MCP and the command line, with a stranger, a reader and a closed page. Files: `crates/server/src/`, `crates/cli/`. `cargo test -p factkeep --test server`
