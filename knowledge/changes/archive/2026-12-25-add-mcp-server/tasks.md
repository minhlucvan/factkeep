# Tasks

- [x] 1.1 Add the crate, its import rules and the command with empty answers; `cargo xtask check` passes
- [x] 1.2 Write one test for each `mcp-server` scenario against the built program and see them fail; `cargo test -p factkeep --test mcp`
- [x] 2.1 Implement the tools that read, in every view; the same command passes their scenarios
- [x] 2.2 Implement `write`; the same command passes everything
- [x] 3.1 Call it with the MCP Inspector; `verification.md` holds the commands and output
- [x] 3.2 Break the code on purpose in a copy and see tests fail; `verification.md` lists each break
- [x] 3.3 Give it to fresh agents for journeys 1, 2 and 5, fix what confuses them, and list every wrong call in `verification.md`
- [x] 3.4 Run everything; `cargo xtask verify` passes
- [x] 3.5 Pass on facts that a vault cannot read, and write days in its offset; `cargo test -p factkeep --test mcp` passes
- [x] 3.6 Name the client as the writer, search by writer and write the guide; `cargo test -p factkeep` passes
