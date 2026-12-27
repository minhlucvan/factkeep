# Tasks

## 1. Contract and failing tests

- [x] 1.1 The crate, its import rule, and the public types without behaviour. `cargo check -p factkeep-office`
- [x] 1.2 Invented files, made by the tests. A failing test for every scenario, with the red run in `verification.md`. `cargo test -p factkeep-office`

## 2. What needs no library

- [x] 2.1 The package: parts, limits, names, and copying parts to the byte. `cargo test -p factkeep-office package`
- [x] 2.2 The XML reader with the place of every byte. `cargo test -p factkeep-office xml`
- [x] 2.3 Excel: read and set cells. `cargo test -p factkeep-office --test excel`
- [x] 2.4 Word: read and change words, also tracked. `cargo test -p factkeep-office --test word`
- [x] 2.5 PowerPoint: read and change words. `cargo test -p factkeep-office --test powerpoint`
- [x] 2.6 Compare two versions. `cargo test -p factkeep-office compare`

## 3. Packed files. The owner said yes to `miniz_oxide` on 27 December 2026

- [x] 3.1 A failing test with parts packed by another program, then unpacking and packing. `cargo test -p factkeep-office`
- [x] 3.2 Numbers for a packed sheet of 100,000 rows, in `verification.md`
- [x] 3.3 Files that other programs made. `cargo test -p factkeep-office --test by_others`

## 4. Guard

- [x] 4.1 Lints in the crate against code that can panic, and the purity check over it. `cargo xtask check`
- [x] 4.2 Breaks on purpose: each guard taken out once, with the test that then fails, in `verification.md`
- [x] 4.3 `cargo xtask verify`

## Workflow follow-up

- Files from real Excel, Word and PowerPoint must be read, changed and opened again before piece 3 offers changes to people.
