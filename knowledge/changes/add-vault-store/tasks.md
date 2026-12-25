# Tasks

- [ ] 1.1 Write a test for each scenario, and call the shared suite; `cargo test -p factkeep-store-vault` fails
- [ ] 1.2 Read notes: front matter, settings, keys; `cargo test -p factkeep-store-vault --lib` passes
- [ ] 1.3 Read history through Git, and the edits on disk; the reading tests pass
- [ ] 1.4 Commit safely; the shared suite and the commit tests pass
- [ ] 1.5 Problems and lists; `cargo test -p factkeep-store-vault` passes
- [ ] 1.6 Measure speed on invented notes; `cargo test --release -p factkeep-store-vault --test speed -- --ignored --nocapture`
- [ ] 1.7 Break it on purpose, one line at a time, and see a test fail each time
- [ ] 1.8 Run everything; `cargo xtask verify` passes
