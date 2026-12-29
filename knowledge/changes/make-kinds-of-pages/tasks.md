# Tasks

- [x] 1.1 The shapes and examples. Files: `crates/contract/src/page_kind.rs`, `crates/team/src/shapes/kinds.rs`. Test: `cargo test -p factkeep-contract -p factkeep-team --lib`
- [x] 1.2 The six kinds. File: `crates/core/src/page_kinds.rs`. Test: `cargo test -p factkeep-core page_kinds`
- [x] 2.1 The rule for a value. Failing test first, with random pages. File: new `crates/core/src/fitting.rs`. Test: `cargo test -p factkeep-core fitting`
- [x] 2.2 The rule before every write. Failing test first: a hand-in, a push and a round of a folder. Files: `crates/app/src/kinds.rs`, `crates/team/src/{writing,pushing,suggesting}.rs`, `crates/sync/src/send.rs`. Test: `cargo test -p factkeep-app -p factkeep-team -p factkeep-sync`
- [x] 2.3 The kind of a page and its things, in the app and in `GET /v1/page`. Files: `crates/server/src/{editor,collection}.rs`, new `crates/server/src/kinds.rs`. Test: `cargo test -p factkeep --test server kinds::`
- [x] 2.4 `GET /v1/kinds` and the actions, each with a stranger, a reader and another space. Test: `cargo test -p factkeep --test server kinds::`
- [x] 2.5 The other end, and rows of a kind. Test: `cargo test -p factkeep --test server kinds::`
- [x] 2.6 Sentences and sets. Files: `crates/core/src/{kind_words,kind_sets}.rs`. Test: `cargo test -p factkeep-core`
- [x] 2.7 A space of 0.1. Test: `cargo test -p factkeep --test server kinds::`
- [x] 3.1 The screens in `web/app/kinds`. Test: `pnpm test`
- [x] 3.2 A walk with real clicks. Test: `cargo test -p factkeep --test server walk::kinds -- --ignored`
- [x] 4.1 Everything. Test: `cargo xtask verify`
