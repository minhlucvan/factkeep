# Tasks

- [x] 1.1 Reading and writing a part and a tab. Failing test first: each word of the title, and what makes it a plain link. Files: new `crates/core/src/editing/shown.rs`. Test: `cargo test -p factkeep-core editing`
- [x] 1.2 Both in the document of the editor, with random pages. Files: `crates/review/src/editor.rs`. Test: `cargo test -p factkeep-review editor`
- [x] 1.3 The page of a part is no row. Files: `crates/server/src/collection.rs`, `crates/server/src/index`. Test: `cargo test -p factkeep --test server parts::`
- [x] 1.4 Everything. Test: `cargo xtask verify`
- [ ] 1.5 A table of one kind. The server refused the question of the app. Files: `crates/server/src/collection.rs`, `crates/server/src/kinds.rs`. Test: `cargo test -p factkeep --test server kinds::`, and the walk `a_list_of_one_kind_in_a_page_shows_its_rows`
