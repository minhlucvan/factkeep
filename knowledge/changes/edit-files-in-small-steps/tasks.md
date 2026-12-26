# Tasks

## 1. Edits

- [ ] 1.1 Words in a text: once, twice, not at all, overlapping, one after another. `cargo test -p factkeep-team`
- [ ] 1.2 Tables that keep their numbers. `cargo test -p factkeep-team`
- [ ] 1.3 As a push: version, trial, draft, scope, lock, trash, folder, yes. Over all stores. `cargo test -p factkeep-team --test editing`
- [ ] 1.4 Someone writes before each call to the store. `cargo test -p factkeep-team --test between`

## 2. The way in

- [ ] 2.1 `POST /v1/team/push` with `edits`. `cargo test -p factkeep --test server`
- [ ] 2.2 `factkeep artifact edit`, with options and with JSON. `cargo test -p factkeep --test server`
- [ ] 2.3 What one line in a page of 200 KB sends and gets back, against a whole page. The numbers go into `verification.md`

## 3. Types

- [ ] 3.1 The four kinds when they are stored and when they are downloaded. `cargo test -p factkeep-team -p factkeep-review -p factkeep`

## 4. Proof

- [ ] 4.1 The commands and the server in `docs`, and the limits. `cargo xtask verify`
- [ ] 4.2 Breaks on purpose, and the numbers in `verification.md`
