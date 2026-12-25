# Tasks

## 1. Contract

- [x] 1.1 Write the fact, key and store shapes; `cargo test -p factkeep-contract` passes the malformed key scenario
- [x] 1.2 Add the import rules; `cargo xtask check` passes `boundaries` and `purity`

## 2. Store

- [x] 2.1 Write the shared behaviours and see them fail against an empty memory store; `cargo test -p factkeep-store-memory`
- [x] 2.2 Implement the memory store; the same command passes

## 3. Staleness

- [x] 3.1 Write the staleness tests and see them fail; `cargo test -p factkeep-core`
- [x] 3.2 Implement the rule; the same command passes

## 4. Together

- [x] 4.1 Run everything; `cargo xtask verify` passes
