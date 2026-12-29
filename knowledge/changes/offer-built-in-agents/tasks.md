# Tasks

The owner accepted the plan on 28 December 2026, with both changes: the pages that such an agent reads go to DeepSeek, and admin no longer sees the folder of the person. What runs an agent needs parts 2 to 4 of `run-dsh-agents`. The shapes and the templates do not.

## 1. Templates

- [x] 1.1 Contract: `runs` in `agent.toml`, and an old file that reads as before. `cargo test -p factkeep-contract`
- [ ] 1.2 A failing test for each scenario of "Agents come with the program". `cargo test -p factkeep`
- [ ] 1.3 The four folders, and taking one on the command line and in the app. `cargo test -p factkeep`

## 2. The default

- [ ] 2.1 A failing test for each scenario of "dsh runs them unless a person chooses otherwise", with the stand-in. `cargo test -p factkeep`
- [ ] 2.2 The runner reads `runs`, and the page has the choice. `cargo test -p factkeep -p factkeep-review`
- [x] 2.3 A drawing of the first setup. The owner looked at it on 29 December 2026: "Build it as drawn"
- [ ] 2.4 The first setup, with a failing test for each scenario before. `cargo test -p factkeep -p factkeep-server`
- [ ] 2.5 The page lets a person choose between two harnesses, after a drawing that the owner has said yes to. Needs `claude/our-admin`

## 3. Do they do good work?

- [ ] 3.1 Five tasks for each template, with marks, written before any run. The owner names the limit of the cost
- [ ] 3.2 Each with dsh and with Claude Code. A template that does fewer than 4 of 5, or two fewer than Claude Code, is left out. The numbers go into `verification.md`

- [ ] 3.3 admin with its two harnesses, after `claude/our-admin` is in: the same tasks in two copies of an invented space, with the same model. Marks, tokens, time, and what it did wrong. The owner names the limit of the cost
- [ ] 3.4 The two together: admin with the own agent of the owner gives a task to `agents/builder` with `dsh`, and works on with its result. First with a stand-in for the model, then with the real one inside the limit of 3.3

## 4. admin without the folder

- [ ] 4.1 A failing test for each scenario of "admin sees only what a person let in". `cargo test -p factkeep`
- [ ] 4.2 The runner looks at a named folder and keeps it in step, and admin has a new order. `cargo test -p factkeep`

## 5. The end

- [ ] 5.1 `docs/start.md`, `docs/limits.md` with what goes to DeepSeek, and the word template in the glossary. `cargo test -p factkeep --test documents`
- [ ] 5.2 Everything. `cargo xtask verify`
