# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

- [ ] 1.1 The form of `kind.toml` and `rules.toml`, there and back, with comments. Failing test first, also with random kinds. File: new `crates/core/src/space_files.rs`. Test: `cargo test -p factkeep-core space_files`. Written, and not run yet
- [ ] 1.2 What differs between two states, in plain words. Same file. Written, and not run yet
- [ ] 1.3 `space get` and `space check`, with `begins.md`, and with what is closed to the reader. The second needs a part in `space_files.rs` first. Files: `crates/cli/src/space`. Test: `cargo test -p factkeep --test space`
- [ ] 1.4 One hand-in and one yes for many things. Files: `crates/app/src/hand_in.rs`, `crates/team`. Test: `cargo test -p factkeep-team --test space_code`
- [ ] 1.5 **Stop.** Somebody who did not write 1.4 tries to get something approved that the person did not read
- [ ] 1.6 `space try`. Test: `cargo test -p factkeep --test space try`
- [ ] 1.7 Taking back. Test: `cargo test -p factkeep-team --test space_code back`
- [ ] 1.8 How it is read in Today. Walk: `walk::space_code`
- [ ] 1.9 The guide. It says that comments stay only in the folder of whoever wrote them
- [ ] 1.10 Trial: an agent gets the task "we want to track orders" in a space it has never seen, and works only with these files. The owner allows the cost first
- [ ] 1.11 Everything. Test: `cargo xtask verify`
