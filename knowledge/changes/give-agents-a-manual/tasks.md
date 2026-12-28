# Tasks

Building waits for the word of the owner. A task is done when its test failed first and passes now.

## 1. Measure

- [ ] 1.1 The characters of each tool now, from a running server, for an agent and for a person, and what `manual` adds. Together with 18.1 of `describe-properties`. File: `verification.md`
- [ ] 1.2 A table: each sentence and example, and whether it stays, moves into the manual or goes. The lead sees it before anything moves

## 2. The tool

- [ ] 2.1 `manual` with the list, one topic, a wrong topic and the role, in both servers. Files: `crates/mcp/src/manual.rs`, `crates/mcp/src/calls.rs`, `crates/server/src/tools.rs`. `cargo test -p factkeep-mcp`, `cargo test -p factkeep --test server tools::`
- [ ] 2.2 A page in a space with the name of a topic changes nothing. Test: every topic is the same byte for byte before and after

## 3. The pages

- [ ] 3.1 A page for each tool. Test: it names each field of the tool, and no other. Files: `docs/manual/*.md`
- [ ] 3.2 The pages for whole jobs. The part "Over MCP" in `docs/for-agents.md` points there
- [ ] 3.4 The page `errors` with every code and the usual trouble. Test: it has each code that stands in the errors of the program, apart from a list of those that no tool gives, each with why. Asked for by the owner on 2026-12-28
- [ ] 3.5 The page `mandates`, and the code `name_taken` on the page `errors`. Test: its example is the one that the documents test follows
- [ ] 3.3 Each example is sent to a real server and is taken. Each page keeps to 4,000 characters

## 4. Help at the right moment

- [ ] 4.1 A refusal for the form of a call names its topic, and no other refusal does. File: `crates/server/src/tools.rs`, `crates/mcp/src/calls.rs`
- [ ] 4.2 The short words after the table of 1.2, under the limit of 10,000. A test names the tool that is over its share

## 5. Does it help?

- [ ] 5.1 A trial with real agents, on invented data: the same tasks with and without the manual. Count the calls, the refusals and the tasks that were done right. It needs the word of the owner, because it costs model calls
  - **Cost:** 4 tasks, with and without the manual, 5 runs each, so 40 runs with Sonnet: about 5 to 6 USD. Earlier runs of a like kind cost 0.12 to 0.14 USD each (`start-with-one-line`)
  - **Stop:** at 8 USD. Each run has a limit of 0.30 USD, and none starts if what was spent and the limits of those that run could pass 8. A trial that was stopped has no result
- [ ] 5.2 `cargo xtask verify`, and what it printed in `verification.md`
