# Tasks

- [ ] 1.1 Fix the shapes and the public methods, with bodies that say "not built yet"; `cargo clippy -p factkeep-team`
- [ ] 1.2 Write one test for each scenario over memory and SQLite, and see them fail; `cargo test -p factkeep-team`
- [ ] 2.1 Build the rules in `crates/core`; `cargo test -p factkeep-core`
- [ ] 2.2 Build `changed` for every store; `cargo test --workspace`
- [ ] 2.3 Build `Team`; `cargo test -p factkeep-team`
- [ ] 2.4 Leave out `sys/` in `crates/app`; `cargo test -p factkeep-app`
- [ ] 3.1 Break the code on purpose and see tests fail; `verification.md` lists each break
- [ ] 3.2 Measure a claim with 100,000 finished tasks, and several programs on one file; `verification.md` holds the numbers
- [ ] 3.3 `cargo xtask verify` passes
