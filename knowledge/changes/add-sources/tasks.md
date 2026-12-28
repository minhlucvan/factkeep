# Tasks

The owner has not read this plan yet. Nothing starts before that, and not before `run-plugin-bundles` is archived. Part 3 waits for parts 1 and 2 of `accept-by-mandate`. Each part ends with something that works.

## 1. Rounds, with RSS

- [ ] 1.1 Contract: a source, the entries of a round and of an item, a connector in `plugin.toml`, its request and its answer. `cargo test -p factkeep-contract`
- [ ] 1.2 A failing test for each scenario of `sources`, with an invented connector that can fail at each step. The red run goes into `verification.md`. `cargo test -p factkeep-team -p factkeep`
- [ ] 1.3 Core: what is new, changed or gone, when a round is due, and how long to wait after a failure, as pure rules. `cargo test -p factkeep-core`
- [ ] 1.4 Team: a source and its approval, entries of rounds and items, pause. `cargo test -p factkeep-team`
- [ ] 1.5 The runner: allow, the tray, one round, limits, held items, clearing. `cargo test -p factkeep`
- [ ] 1.6 `source look`, `suggest`, `list`, `pause` and `resume`. `cargo test -p factkeep`
- [ ] 1.7 The connector `rss` in `kits/sources`, tried with invented feeds, also with broken and hostile ones. `cargo test -p factkeep`
- [ ] 1.8 Kill the runner after each step of a round, 100 times. No item is lost or doubled. The numbers go into `verification.md`. `cargo test -p factkeep`

## 2. Claude sessions

- [ ] 2.1 A failing test for each scenario of `claude-sessions`, on invented sessions. `cargo test -p factkeep`
- [ ] 2.2 The connector `claude-sessions`. `cargo test -p factkeep`
- [ ] 2.3 A private source in a space of one person, and the stop when a second one comes. `cargo test -p factkeep-server`
- [ ] 2.4 Stop and look: did the second connector need a change to the shape or the runner? The answer goes into `verification.md`. If it needed a special case, the shape is mended before part 3

## 3. Readers

- [ ] 3.1 A failing test for each scenario of `source-reading`. `cargo test -p factkeep-core -p factkeep`
- [ ] 3.2 Core: the check of quotes, scope and dates, as pure rules. `cargo test -p factkeep-core`
- [ ] 3.3 The runner starts a script or an agent program as a reader, checks its answer and hands it in. A test uses a stand-in for the agent. `cargo test -p factkeep`
- [ ] 3.4 The mandate in the file of a source, with one decision for both. `cargo test -p factkeep-team -p factkeep`
- [ ] 3.5 Attacks: items that give orders, name other scopes, or ask for a key. `cargo test -p factkeep`
- [ ] 3.6 The trial: 100 facts of a real agent that a mandate would accept, looked at once by the owner against the bar in `design.md`. The rules and a limit for the cost are written first, and the owner says yes to both before a paid run. The numbers go into `verification.md`, also if they are bad

## 4. The other connectors

- [ ] 4.1 `git`, with a rewritten history. `cargo test -p factkeep`
- [ ] 4.2 `folder`, with a folder that is missing, and a guide for a drive with `rclone`. `cargo test -p factkeep`
- [ ] 4.3 `rest`, with pages, a cursor, and an answer that is too large. `cargo test -p factkeep`

## 5. People

- [ ] 5.1 The page of the sources, and a failing one under "Today". `cargo test -p factkeep --test server`
- [ ] 5.2 `factkeep plugin test FOLDER` for connectors and readers. `cargo test -p factkeep`
- [ ] 5.3 A guide `docs/sources.md`, `docs/limits.md`, and the words source, item, tray, bookmark, round and reader in the glossary. `cargo test -p factkeep --test documents`
- [ ] 5.4 Breaks on purpose, each caught by a test: the bookmark before the items, no check of a quote, no check of the scope, a login in the environment of a reader, a missing item that counts as gone, and content in an entry. The runs go into `verification.md`
- [ ] 5.5 Everything. `cargo xtask verify`

## Workflow follow-up

- After the owner accepts: `D-sources-come-in-rounds` becomes active, `Q-connectors-are-folders` and `Q-first-plugin-kind` get their answers, and `D-plugin-standard` says bookmark for mark.
