# Tasks

## 1. What a harness can ask for

- [x] 1.1 The field `calls` with its fixed list, and a refusal that names a wrong one. `cargo test -p factkeep-core --lib bundles`
- [x] 1.2 The proxy lets through only what the bundle names. `cargo test -p factkeep --bin factkeep proxy`
- [x] 1.3 Only `agents/admin` gets them, with a real runner and the real wall. `cargo test -p factkeep --test server boxed`

## 2. The program

- [x] 2.1 Hashes of programs in a lock file. `cargo test -p factkeep --bin factkeep harness`

## 3. For real

- [x] 3.1 The agent of the owner in the seat of admin, with `deepseek-flash`. The run goes into `verification.md`
- [ ] 3.2 Everything. `cargo xtask verify`
