# Tasks

For 0.1, by the word of the owner on 28 December 2026. Start from the newest main line, which has the page of mandates since the sixth join. The order is 1, 2, 3.1 to 3.3, then 4. Each part ends green and joins alone. Only the owner may leave out 3.3. Tests that name `sys/mandates` change their address and nothing else: no promise of `accept-by-mandate` gets weaker.

## 1. The folder

- [x] 1.1 Contract: the place `mandates/`, the shape of `mandate.toml`, the allowed files. `sys/mandates` and `_mandate` go. `cargo test -p factkeep-contract`
- [x] 1.2 A failing test for each scenario of the first two requirements, with the red run in `verification.md`
- [x] 1.3 Core: `mandates` is a place with power, with its words for the list of fixed rules. `cargo test -p factkeep-core`
- [x] 1.4 Team: read the file once for each approved version, check it when it is handed in, keep counts and pause by the id of the page. `cargo test -p factkeep-team`
- [x] 1.5 Commands: `mandate suggest FOLDER` and `mandate try FOLDER`. The help names every property, which are needed, and that `agents` means all of them. `cargo test -p factkeep`
- [x] 1.6 A place that always needs a person is refused as scope, and so is never told as "counts at once". Found in the trial with the handbook
- [x] 1.7 Each way in from the table in the [design](design.md), with one attack for each. `cargo test -p factkeep-team -p factkeep`
- [x] 1.8 Old ones at `sys/mandates` count no more, and the list says so. `cargo test -p factkeep-team`
- [x] 1.9 Measure 1,000 saves with 100 approved mandates and with none, before and after this change: time, calls of the store, files read. The numbers go into `verification.md`
- [x] 1.10 `factkeep approve` without `--saw` shows the whole mandate, and `artifact put --approve` is refused for one. `cargo test -p factkeep`

## 2. Nesting

- [x] 2.1 The rule as a pure function in the core, with a test for each scenario and one with random trees: with an inner mandate added, never more is accepted. `cargo test -p factkeep-core`
- [x] 2.2 Team: count for each mandate around, pause from above, the question before one is taken away. `cargo test -p factkeep-team`

## 3. Contributing, and walls

- [x] 3.1 The result of a task is a mandate folder, and names its task. The words of the task say so. `cargo test -p factkeep-team -p factkeep`
- [x] 3.2 A name that is taken is refused. `cargo test -p factkeep-team`
- [x] 3.3 Mandates in a bundle, handed in with the yes to the plugin. `cargo test -p factkeep-team -p factkeep`
- [ ] 3.4 A mandate works where it stands, and stops when its place is closed. The rule for who sees it comes from `claude/mandates-behind-walls`, also for the empty desk. It needs nothing new from `keep-one-tree`. The scenarios about closed places wait for its walls, and are listed as waiting until then

## 4. The page

- [x] 4.1 A mandate opens as a page: sentence, properties, words. Properties are one line each and are changed in place, without a form. Saving makes a version that asks for its yes. `pnpm test`
- [x] 4.2 The list shows the tree, and where each came from. The page of an inner one shows the limits around it
- [x] 4.3 Walks in a real browser, wide and on a phone
- [ ] 4.4 What somebody typed stays, whatever comes meanwhile, and the list tells one origin. The code stands. `cargo test -p factkeep` and the walks have to run on it

## 5. The end

- [ ] 5.1 Attacks: an agent moves an inner mandate out, writes one past the team, changes a file after the yes, brings one in a plugin under a name that is taken. `cargo test -p factkeep --test server`
- [ ] 5.2 The texts in `accept-by-mandate` and `show-policies-and-mandates` that name the old place. `docs/mandates.md`, `docs/commands.md`, `docs/limits.md` and the Glossary
- [ ] 5.3 Everything. `cargo xtask verify`

## A mandate stops with the right of who gave it

Decided by the owner on 28 December 2026: "Yes, stop it". It goes on only after a new yes, also if the same person gets the right back.

- [x] Scenarios, and the failing tests in `crates/team/tests/folders.rs`
- [x] The team asks at each save, only for the mandates that cover a change: `Team::with_approvers`
- [x] The page, the list and Today name the person and say why it stopped, and the page, the list and the manual how it goes on
- [x] The server answers from its keys: `Keys::approves_since`, and format 10 of `keys.db`. `cargo test -p factkeep-server --lib keys`, `cargo test -p factkeep --test server mandates`
- [ ] When places have rights of their own (0.2): the question to `approves_since` also names the place where the mandate stands. Today a role is one for the whole space.
- [ ] A suggestion, not decided: whoever lowers a role or ends a key is told before which mandates stop
