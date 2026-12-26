# Tasks

The texts of the server, 1.1 to 1.4, start at once. The command line and the fresh agents, 1.5 and 1.7, start after `give-agents-a-login` is merged.

- [x] 1.1 Failing tests for every scenario, with the red run in `verification.md`
- [x] 1.2 Server: `/llms.txt` without and with a key
- [x] 1.3 Server: the text of the board, a task, an artifact, the agents and the activity, and the choice between the two forms
- [x] 1.4 A test that compares the page and the text of the same thing
- [x] 1.5 Command line: the address of a page in `get`
- [x] 1.6 Attacks: orders and fences in stored texts, a second workspace, and a link to a strange server
- [x] 1.7 Five fresh agents with only the address and a login
- [ ] 1.8 Mend what led the one wrong agent astray: `factkeep get KEY` does not say at which address the page of the key is. `cargo test -p factkeep`
- [x] 1.8 Guides. Breaks on purpose. `cargo xtask verify` passes, and the walk in the browser
