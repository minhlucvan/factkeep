# Tasks

The refusal comes first, so that no version in between shows an approval that an agent could have written.

- [x] 1.1 A failing test for each scenario, with the red run in `verification.md`. `cargo test -p factkeep`
- [x] 1.2 MCP: `write` refuses the place of a decision, with and without `dry_run`. `cargo test -p factkeep --test mcp`
- [x] 1.3 MCP: the approval in `find`, `get` and `explain`, and `proved` from whoever starts the tools. `cargo test -p factkeep --test mcp`
- [x] 1.4 Server: the decision in `read` and in the inputs of a claim, by the rule of `crates/team`. `cargo test -p factkeep --test server`
- [x] 1.5 The size of the tools is still below 5,000 and 10,000 characters, with the limits as they are. `cargo test -p factkeep`
- [x] 1.6 Guides: `docs/limits.md` no longer says that an agent does not read who approved, and `docs/for-agents.md` shows an answer with `decision`. `cargo xtask check`
- [x] 1.7 Breaks on purpose, each caught by a test: `proved` always true, an approval of another version, the refusal only without `dry_run`, and the refusal only for agents. The runs go into `verification.md`
- [x] 1.8 Three fresh agents are asked which of two prices they may rely on, one approved and one not. What they answered goes into `verification.md`, also if it is bad
- [x] 1.9 Everything. `cargo xtask verify`
