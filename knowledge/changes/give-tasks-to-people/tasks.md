# Tasks

Each begins with its failing test, and puts the red run into `verification.md`.

## 1. The contract

- [x] 1.1 Optional fields of a task and a claim, and the shapes of the addresses. A task of before reads and writes the same. Files: `crates/contract/src/task.rs`, `crates/team/src/shapes/tasks.rs`, `crates/contract/tests/shapes.rs`. `cargo test -p factkeep-contract`

## 2. The team

- [x] 2.1 Moving, with each refusal and the way back. Files: new `crates/team/src/by_hand.rs`, `crates/core/src/fixed.rs`, new `crates/team/tests/by_hand.rs`. `cargo test -p factkeep-team --test by_hand`
- [x] 2.2 Changing words, day, person and page, also while an agent holds it. Files: `crates/team/src/{by_hand,claiming,pushing,team}.rs`. `cargo test -p factkeep-team --test by_hand --test claiming`
- [x] 2.3 Its own page and one title. Files: `crates/team/src/{by_hand,writing,moving}.rs`. `cargo test -p factkeep-team --test by_hand`
- [x] 2.4 Lists by page, person and word, and the tasks of a person. Files: `crates/team/src/{team,index}.rs`. `cargo test -p factkeep-team --test by_hand`

## 3. The ways in

- [ ] 3.1 The addresses, with a stranger, a reader and a closed page. Files: `crates/server/src/api/`, `crates/cli/tests/server/`. `cargo test -p factkeep --test server`
- [ ] 3.2 MCP and the command line. Files: `crates/server/src/tools.rs`, `crates/cli/src/team/`. `cargo test -p factkeep --test server`
