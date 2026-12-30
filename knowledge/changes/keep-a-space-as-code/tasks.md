# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

- [x] 1.1 The form of `kind.toml` and `rules.toml`, there and back, with comments. Failing test first, also with random kinds. File: new `crates/core/src/space_files.rs`. Test: `cargo test -p factkeep-core space_files`
- [x] 1.2 What differs between two states, in plain words. Same file
- [x] 1.3a What is closed to the reader, the title, and a check of all kinds together that names the line. Failing tests first. Files: `crates/core/src/space_files`. Test: `cargo test -p factkeep-core space_files`
- [x] 1.3b `space get` and `space check` for kinds and rules, over any store. Failing tests first. Files: `crates/app/src/space.rs`, `crates/cli/src/space.rs`. Tests: `cargo test -p factkeep-app --test space` and `cargo test -p factkeep --test space`
- [x] 1.3c The same for views and mandates. The form of a view in a folder is agreed with make-views, see the design. Written and green: the text of a view with the words of now, and reading it in a world that is only handed in. The folder itself needs the store of a view from 3.5 of make-views. Failing tests first: a folder that nobody touched after a rename is no change, and a word that another property took since is refused. Files: `crates/core/src/views` for the words in a text, `crates/app/src/views/text.rs`, `crates/app/src/space.rs`. Test: `cargo test -p factkeep-app --test space`
- [x] 1.4a What a hand-in holds: its form, and the parts that a folder would write. Files: `crates/contract/src/hand_in.rs`, `crates/app/src/space.rs`. Tests: `cargo test -p factkeep-contract hand_in` and `cargo test -p factkeep-app --test space`
- [x] 1.4b The doors and the one yes. It writes all parts and the yeses of their rules in one commit, or nothing. Nobody reads or writes the fact below `sys/hand-ins/` past them, with a failing test for each door: read, history, search, `space get` and the yes. The five ways past them have a test each: opening, history, search, a copy, and keeping in step. Files: `crates/team/src/hand_ins.rs`, `crates/server/src/workspace.rs`, `crates/cli/src/space.rs`. Tests: `cargo test -p factkeep-team --test space_code`, `cargo test -p factkeep-server workspace`, `cargo test -p factkeep --test server hand_ins`
- [x] 1.5 **Stop.** Somebody who did not write 1.4 tries to get something approved that the person did not read. Attack tests on 31 December 2026: `cargo test -p factkeep-team --test attack_hand_in` — 36 passed, 10 ignored over a vault
- [x] 1.6 `space try`. Test: `cargo test -p factkeep --test space try` — green on 31 December 2026 (`cargo test -p factkeep --test space`: 10 passed; team `space_try`: 14 passed, 7 over a vault ignored)
- [x] 1.7 Taking back. Test: `cargo test -p factkeep-team --test space_code back`
- [x] 1.8 How it is read in Today. Walk: `walk::space_code` — passed in Chrome on 31 December 2026 (`cargo test -p factkeep --test server -- --ignored walk::space_code`)
- [x] 1.9 The guide. It says that comments stay only in the folder of whoever wrote them — `docs/space-code.md` and `docs/commands.md`, 31 December 2026
- [ ] 1.10 Trial: an agent gets the task "we want to track orders" in a space it has never seen, and works only with these files. The owner allows the cost first
- [ ] 1.11 Everything. Test: `cargo xtask verify`
