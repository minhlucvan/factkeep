# Tasks

Start only when the owner has agreed to this plan and to the new wording of rule 3.

## 1. Rule and words

- [x] 1.1 Put the agreed rule 3 in `AGENTS.md`; `cargo xtask check` passes
- [x] 1.2 Add valid, public and recorded date, "as of" and "public by" to `knowledge/Glossary.md`; `cargo xtask check` passes

## 2. Dates in the store

- [x] 2.1 Add `Timestamp`, the dates on `Fact` and `Record`, and `At`; `cargo test --workspace` still passes the 17 existing scenarios
- [x] 2.2 Give the shared suite a clock it controls, write the six behaviours for the recorded date and reading by date, and see them fail; `cargo test -p factkeep-store-memory`
- [x] 2.3 Implement them in the memory store; the same command passes

## 3. History

- [x] 3.1 Add `Store::history`, write its two behaviours and see them fail; `cargo test -p factkeep-store-memory`
- [x] 3.2 Implement it in the memory store; the same command passes
- [x] 3.3 Record the fourth call in a new decision note that replaces [[D-every-store-is-equal]], and update `knowledge/Architecture.md`; `cargo xtask index` then `cargo xtask check` passes

## 4. Public by

- [x] 4.1 Write one test for each of the eleven `past-views` scenarios and see them fail; `cargo test -p factkeep-core`
- [x] 4.2 Implement `public_by`; the same command passes
- [x] 4.3 Compare it with a slow, obvious version on thousands of small random histories from a fixed seed, checking that no fact appears early; `cargo test -p factkeep-core`

## 5. Together

- [x] 5.1 Break the new rules on purpose in a copy, one at a time, and see each caught; list them in `verification.md`
- [x] 5.2 Run everything; `cargo xtask verify` passes
