# Tasks

Each part is merged and checked before the next one that needs it. Part 3 needs part 2. Parts 4 and 6 need part 2. Part 5 needs parts 2 and 3.

## 1. Tips

- [ ] 1.1 The value `_tip`, its folder `tips`, and every name in contract, core and team. Rename the plan `learn-playbooks` to `learn-tips` and its capability to `tips`. `cargo test -p factkeep-contract -p factkeep-core -p factkeep-team`
- [ ] 1.2 Commands, MCP, routes, the page, guides, skill, glossary and `evals/playbooks`. No rule and no number of the trial changes. `cargo xtask verify`
- [ ] 1.3 A guard: the old value `_playbook` is refused, and the error says that it is a tip now. `cargo test -p factkeep-contract`

## 2. Playbook, run and the yes

- [ ] 2.1 Contract: the shape of `playbook.toml`, the value `_run`, and the run and step of a task. `cargo test -p factkeep-contract`
- [ ] 2.2 A failing test for each scenario of `playbooks` and `runs`, except the events and the stops of part 6. The red run goes into `verification.md`. `cargo test -p factkeep-team`
- [ ] 2.3 Core: whether a playbook is whole, how far a run is, whether a step is passed, and the record, as pure rules. `cargo test -p factkeep-core`
- [ ] 2.4 Team: start, claim, end, the yes and the no in one commit, skip, stop. `cargo test -p factkeep-team`
- [ ] 2.5 The folder of a task: the step, the artifacts, and the text from outside in a file of its own. `cargo test -p factkeep-team`
- [ ] 2.6 Command line, MCP and HTTP. The two limits of words stay as they are. `cargo test -p factkeep -p factkeep-mcp -p factkeep-server`
- [ ] 2.7 Many agents at once: 50 instances work on 20 runs that share artifacts, the server is killed in between, and nothing is lost or done twice. `cargo test -p factkeep --test server`
- [ ] 2.8 Breaks on purpose: each rule of the yes, of `not_by` and of stopping taken out, and a test that fails for it. The runs go into `verification.md`

## 3. Pages

- [ ] 3.1 All playbooks, one playbook and one run, as in the accepted drawing, and the same as text for agents. `cargo test -p factkeep-server`
- [ ] 3.2 The form that starts a run, and the one that changes a playbook. `cargo test -p factkeep-server`
- [ ] 3.3 Walks in a real browser: propose, approve, start, say no, say yes, skip, stop. Also at 375 pixels and with the keyboard. `cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1`

## 4. The scope and its lead

- [ ] 4.1 A failing test for each scenario of `scope-pages`, then the value `_scope`, the page, and the tasks of the lead with both limits. `cargo test -p factkeep-team -p factkeep-server`
- [ ] 4.2 A walk in a real browser, and breaks on purpose for both limits

## 5. Two examples

- [ ] 5.1 A kit with "Win a customer" and "Develop a feature", for an invented company. A test runs both to the end with stand-ins for the agents. `cargo test -p factkeep --test documents`
- [ ] 5.2 One run of each with real agents, with what went wrong and what it cost in `verification.md`

## 6. Events

- [ ] 6.1 `starts`, one run for one event, and both stops, with a failing test first. `cargo test -p factkeep-team -p factkeep`
- [ ] 6.2 An example for the CI and one for a time of day. The guide says what only the rights at the code host can enforce

## 7. Everything, and whether it helps

- [ ] 7.1 Guides, limits and glossary. `cargo xtask verify`
- [ ] 7.2 The rules of the trial: the same goals with a playbook, and with the same words in one shared document. Counted are steps left out, artifacts approved and tokens. The owner sees the rules and the cost before a paid run
- [ ] 7.3 The trial. The numbers go into the decision, also if they are bad
