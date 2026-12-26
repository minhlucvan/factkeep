# Tasks

The owner said go on 26 December 2026. Task 1.1 can run at once. The rest starts when `give-tasks-a-scope` and `give-agents-a-login` are merged.

- [ ] 1.1 Try it first: ten thousand commits with their dates and versions into a vault and into SQLite, with the time each took. Stop and change the design if a vault cannot keep them. The numbers go into `verification.md`
- [ ] 1.2 Contract: the reserved key `sys/edge` and the value `_edge`. `cargo test -p factkeep-contract`
- [ ] 1.3 A failing test for each scenario, with the red run in `verification.md`. `cargo test -p factkeep-app`
- [ ] 1.4 App: the copy over the calls of a store, with its progress, for any two stores. `cargo test -p factkeep-app`
- [ ] 1.5 Command line: `factkeep edge` with `--watch`, the question before the first copy, and what `check` says at an edge. `cargo test -p factkeep`
- [ ] 1.6 Git: the push of one branch, only forward. `cargo test -p factkeep`
- [ ] 1.7 Kill the copy at many points, and compare both histories each time
- [ ] 1.8 Guide with an invented team, limits, `SECURITY.md`, and the words "Ledger" and "Edge" in the glossary. `cargo xtask verify`
- [ ] 1.9 Breaks on purpose: leave out a version, a date, the progress and the check for foreign commits, and see a test fail
