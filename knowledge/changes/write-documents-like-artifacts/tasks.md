# Tasks

- [x] 1.1 Join `crates/office`, measure its memory, set the limit, look for keys in comments and charts. Test: `cargo test -p factkeep-office`
- [x] 1.2 One shape for a part and for an edit of each kind. Files: `crates/contract`. Test: `cargo test -p factkeep-contract --lib`
- [x] 1.3 Reading a card and parts, editing, one file of several. Failing test first. File: new `crates/app/src/documents.rs`. Test: `cargo test -p factkeep-app --test documents`
- [x] 1.4 The look for keys in a new document and in an edit, and what differs since a version. File: `crates/app/src/documents`. Test: `cargo test -p factkeep-app --test document_checks`
- [x] 1.5 A folder that is kept in step takes Office files without macros. File: `crates/sync`. Test: `cargo test -p factkeep-sync`
- [x] 1.6 `factkeep folder suggest --office`, what the page of the folder says of it before the yes, `docs/folder.md`, `docs/server.md` and the changelog. Files: `crates/sync/src/begin.rs`, `crates/cli`, `web/app/thing/folder.tsx`
- [x] 2.0 A push that is refused because somebody was faster says what differs. File: `crates/team`. Test: `cargo test -p factkeep-team --test editing`
- [x] 2.1 HTTP and the command line. Test: `cargo test -p factkeep --test server documents::`
- [x] 2.2 MCP, below the limit of 10,000 characters, with the guide. Test: `cargo test -p factkeep --test server tools::`
- [x] 2.3 The address for bytes. Test: `cargo test -p factkeep --test server bytes_once::` and `cargo test -p factkeep-server --lib bytes::`. **Stop:** somebody else tries to misuse it
- [x] 2.3a Half of the uploads at most for one person. Test: `cargo test -p factkeep-server --lib bytes::` and `cargo test -p factkeep --test server bytes_once::`
- [x] 2.3b Four findings of the review of 56258ad4: a task that came later, names of key files, the clock on the wall, the name in the log. Test: as 2.3a, and `cargo test -p factkeep-core --test folder`
- [x] 2.3c Try with a real connection what becomes of the rest of a body after an early refusal, if the line stays open. Measure the memory with four files near 64 MB at once
- [x] 2.4 Putting a file in with the browser. Files: `web/app/page/put-in.ts`, `web/app/page/editor/putting.ts`. Test: `pnpm --dir web test put`
- [ ] 2.5 `/v1/me` names the largest file. Written, never compiled. Files: `crates/server/src/routes.rs`, `web/client/shapes.ts`. Test: `cargo test -p factkeep --test server files::`, `shapes::`, `described::`
- [ ] 2.6 A PDF or a picture over MCP is named and never given as text. Written, never compiled. Files: `crates/app/src/documents.rs`, `crates/server/src/tools.rs`. Test: `cargo test -p factkeep-app --test documents`, `cargo test -p factkeep --test server mcp_documents::`
- [ ] 3.1 Ten jobs, done by the same agent with our calls and with Claude artifacts: a report, five edits, a page of three files, a workbook, a conflict. Count right results, calls and tokens. The owner allows the cost first
- [ ] 3.2 Everything. Test: `cargo xtask verify`

An idea for later, not planned: a `sha256` beside the size when a file is announced, so that only those very bytes come in.

An idea for later, not planned: `--rests-on KEY` for `factkeep artifact put`.
