# Tasks

The owner has not read this plan yet. Nothing starts before that.

- [ ] 1.1 Contract: what a document rests on, as an optional field of `Made`. An older client that does not send it still works. `cargo test -p factkeep-team`
- [ ] 1.2 A failing test for each scenario, with the red run in `verification.md`. `cargo test -p factkeep`
- [ ] 1.3 Team: the sources, the note as the text of the version, and the refusal while a task is held. First look at each place that shows the text of a fact, and that none shows this one twice. `cargo test -p factkeep-team`
- [ ] 1.4 Server: shorten the descriptions of the tools, still without the new part, and see that they are smaller. `cargo test -p factkeep --test server tools::`
- [ ] 1.5 Server: `push` without `held`, and `rests_on` for each document, below the limit as it is. `cargo test -p factkeep --test server tools::`
- [ ] 1.6 Breaks on purpose, each caught by a test: no sources asked for, sources that replace the inputs of a task, a held task that is not looked for, a lock that is not looked for, and a note that is lost. The runs go into `verification.md`
- [ ] 1.7 Real agents on a small model: three do a task of ours with the old words and three with the new ones, and three hand in a report without a task. Count who forgot the claim, and who named no source. The numbers go into `verification.md`, also if they are bad
- [ ] 1.8 Guides: `docs/agent-team.md` under "Agents without a shell", and `docs/for-agents.md`. `cargo test -p factkeep --test documents`
- [ ] 1.9 Everything. `cargo xtask verify`
