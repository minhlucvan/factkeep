# Tasks

The owner approved building without a further stop.

## 1. Shapes

- [x] 1.1 Add `Artifact`, `Body`, `Place`, `Cite` and `Review` to the contract, with tests for reading and refusing; `cargo test -p factkeep-contract`

## 2. Rules

- [x] 2.1 Write a test for each scenario over stub functions and see them fail; `cargo test -p factkeep-core`
- [x] 2.2 Read documents, tables, data and charts into blocks; the same command passes
- [x] 2.3 Find places again and list problems; the same command passes
- [x] 2.4 Work out where an artifact stands, and teach `review` about approved proposals; the same command passes

## 3. Guard and words

- [x] 3.1 Add the import rule and the decision note; `cargo xtask check`
- [x] 3.2 Add the new words to `knowledge/Glossary.md`; `cargo xtask check`
- [x] 3.3 Break the rules on purpose, one at a time, and list what caught them in `verification.md`
- [x] 3.4 Run everything; `cargo xtask verify`

## 7. The new name and folders

- [x] 7.1 Call a work an artifact in the types, the page, the documents and the specs; `cargo xtask verify` passes
- [x] 7.2 Write the scenarios about the paths of a folder as tests; see them fail with `cargo test -p factkeep-contract`
- [x] 7.3 Add the folder and the rule for its paths; the same command passes
