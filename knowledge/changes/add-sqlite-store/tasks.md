# Tasks

## 1. Failing tests

- [ ] 1.1 Run the shared suite and one test for each `sqlite-store` scenario against the empty store, and keep the red output; `cargo test -p factkeep-store-sqlite --no-fail-fast`

## 2. The store

- [ ] 2.1 Open, create, mark and refuse files; the same command passes the file scenarios
- [ ] 2.2 Read, list and commit; the same command passes everything

## 3. Guard

- [ ] 3.1 Check that every query uses its index, and compare listing with a plain filter on awkward names; the same command passes
- [ ] 3.2 Break the store on purpose, one way at a time, and see each caught; list them in `verification.md`
- [ ] 3.3 Measure 100,000 facts with 5 versions each; `cargo test --release -p factkeep-store-sqlite --test speed -- --ignored --nocapture`
- [ ] 3.4 Run everything; `cargo xtask verify` passes
