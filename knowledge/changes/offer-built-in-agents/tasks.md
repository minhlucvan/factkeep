# Tasks

The owner accepted the plan on 28 December 2026, with both changes: the pages that such an agent reads go to DeepSeek, and admin no longer sees the folder of the person. What runs an agent needs parts 2 to 4 of `run-dsh-agents`. The shapes and the templates do not.

## 1. Templates

- [x] 1.1 Contract: `runs` in `agent.toml`, and an old file that reads as before. `cargo test -p factkeep-contract`
- [x] 1.2 A failing test for each scenario of "Agents come with the program". `cargo test -p factkeep`
- [x] 1.3 The four folders, and taking one on the command line and in the app. `cargo test -p factkeep`

## 2. The default

- [x] 2.1 A failing test for each scenario of "dsh runs them unless a person chooses otherwise", with the stand-in. `cargo test -p factkeep`
- [x] 2.2 The runner reads `runs`, and the page has the choice. `cargo test -p factkeep -p factkeep-review`
- [x] 2.3 A drawing of the first setup. The owner looked at it on 29 December 2026: "Build it as drawn"
- [x] 2.4 The first setup, with a failing test for each scenario before. `cargo test -p factkeep -p factkeep-server`
- [ ] 2.5 The page lets a person choose between two harnesses, after a drawing that the owner has said yes to. Needs `claude/our-admin`

## 3. Do they do good work?

- [ ] 3.1 Five tasks for each template, with marks, written before any run. The owner names the limit of the cost
- [ ] 3.2 Each with dsh and with Claude Code. A template that does fewer than 4 of 5, or two fewer than Claude Code, is left out. The numbers go into `verification.md`
- [ ] 3.3 admin with its two harnesses, after `claude/our-admin` is in, as `comparison.md` says. The owner names one limit of the cost for both together
- [ ] 3.4 The two together: admin with the own agent of the owner gives a task to `agents/builder` with `dsh`, and works on with its result. First with a stand-in for the model, then with the real one inside the limit of 3.3

## 4. admin without the folder

- [ ] 4.1 A failing test for each scenario of "admin sees only what a person let in". `cargo test -p factkeep`
- [ ] 4.2 The runner looks at a named folder and keeps it in step, and admin has a new order. `cargo test -p factkeep`

## 5. The end

- [ ] 5.1 `docs/start.md`, `docs/limits.md` with what goes to DeepSeek, and the word template in the glossary. `cargo test -p factkeep --test documents`
- [ ] 5.2 Everything. `cargo xtask verify`

## 6. Stage 2 — one click (C4 + C6), server side

Stage 2 of [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md): one agent page for admin and every agent, and one-click setup. This part is the server side of the click: the setup read, the fixed requests for the desktop app of this server, and the prompt of a window agent; the runner, the desktop watcher and the page are in their own changes.

- [x] 6.1 The setup read gains `builtin`, `desktop` and `start`; admin reads as Built-in before its first yes; a window agent does not; the last request reads queued, preparing, failed with its plain sentence, or none. Files: `crates/server/src/{offered,desktop}.rs`. `cargo test -p factkeep-server desktop::`; `cargo test -p factkeep --test server one_click::`
- [x] 6.2 `POST /v1/do/agent.start` records one fixed `runner-start` request for an approved built-in agent, only by a person who may approve, only after the yes and only when a desktop app of this server is there; `GET /v1/desktop/next` and `POST /v1/do/desktop.done` carry the fixed requests (`runner-start`, `open`), give each once, and report back, in memory only. Files: `crates/server/src/{desktop.rs,api/actions/desktop.rs,api/actions/offers.rs,api/table.rs}`. Same tests
- [x] 6.3 The prompt of a window agent: space title and address, the agent, `factkeep login <address> --as agents/<name>` with what to do if a code is shown, its handbook first, and the waiting work — the words of "Set up this space" cut to 1200 characters and its files' titles and names, the other tasks' titles. No key, no person's name, no secret-looking token. File: `crates/server/src/start.rs`. `one_click::the_prompt_*`
- [x] 6.4 Scenarios of `built-in-agents` updated in place: one click starts it, the desktop app carries out fixed requests, the key only when none is saved and the default limit of 5,000,000 tokens, admin before its yes, the click sets the runner up with no questions. `pnpm exec openspec validate offer-built-in-agents --strict`
- [ ] 6.5 The gate: `cargo xtask openapi` (run by WS-A after the routes), `cargo xtask check`, and `cargo xtask verify` in a slot
