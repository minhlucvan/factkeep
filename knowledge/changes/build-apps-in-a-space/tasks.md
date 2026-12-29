# Tasks

**Not started. The owner has not said go. It needs the box, `make-views` and `keep-a-space-as-code`.**

- [ ] 1.1 Five apps on paper, as files: seed counter, approval of expenses, a small CRM, a shift plan, stock-taking on a phone. **Stop** if fewer than three can be made
- [ ] 1.2 The box in the server, as `run-scripts-in-a-box` describes
- [ ] 1.3 Scripts of a space with their cases. Test: `cargo test -p factkeep-app --test logic`
- [ ] 1.4 A script in a view, and a check of a kind. Test: `cargo test -p factkeep --test server logic::`
- [ ] 1.5 What an action may do, as a pure rule. Failing test first. File: new `crates/core/src/actions.rs`. Test: `cargo test -p factkeep-core actions`
- [ ] 1.6 Doing it: once, whole, in whose name, undo. Test: `cargo test -p factkeep --test server actions::`
- [ ] 1.7 **Stop.** Somebody who did not write it tries to change through an action what they may not change, and to make a person press something they did not mean
- [ ] 1.8 A rule with an action, within a mandate. Test: `cargo test -p factkeep-team --test kind_rules`
- [ ] 1.9 Screens, buttons and the address. Walk: `walk::apps`
- [ ] 1.10 Giving an app to another space. Test: `cargo test -p factkeep --test server apps::`
- [ ] 1.11 Trial: an agent builds the five apps of 1.1 from one sentence each. The owner allows the cost first
- [ ] 1.12 Everything. Test: `cargo xtask verify`
