# Tasks

- [x] 1.1 The shapes. File: `crates/contract/src/page_kind.rs`. Test: `cargo test -p factkeep-contract --lib`
- [x] 1.2 A rule in plain words, and which rules fire. Failing test first. File: new `crates/core/src/kind_rules.rs`. Test: `cargo test -p factkeep-core kind_rules`
- [x] 1.3 Acting once, with the marks and brakes of triggers. Failing test first. File: new `crates/team/src/ruling.rs`. Test: `cargo test -p factkeep-team --test kind_rules`
- [x] 1.4 The yes, and asking an agent. Test: `cargo test -p factkeep --test server kinds::`
- [x] 1.5 Everything. Test: `cargo xtask verify`
