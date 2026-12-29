# Tasks

The owner saw the drawing and said on 30 December 2026: "ok, after that we gonna have a task, assign to the agent and a plan to review and approve, give it a go". Part 1 starts now. Part 2 waits for the address for bytes, and part 3 for part 2.

## 1. A plan under a task

- [ ] 1.1 The shapes: the plan of a task, what its yes allows, and the step that a task is from. Files: `crates/contract/src/task.rs`. `cargo test -p factkeep-contract`
- [ ] 1.2 Handing in, changing, saying yes and the tasks from it, on top of `page-steps`. A failing test for each scenario first. Files: `crates/team`. `cargo test -p factkeep-team`
- [ ] 1.3 The doors: the page, Today, MCP below the limit of the descriptions, the command line. With a stranger, a reader and an agent that tries to say yes. `cargo test -p factkeep --test server`
- [ ] 1.5 Taking, handing over and nobody there: a failing test for each scenario of "The team decides who does it". The words for the agents, in `docs/for-agents.md` and the kits: take what your handbook covers. `cargo test -p factkeep-team`
- [ ] 1.4 The app as drawn, from the message on, for a job of any agent. `pnpm --dir web test`, and a walk

## 2. Files come in

Needs 2.3 and 2.4 of `write-documents-like-artifacts`.

- [ ] 2.1 Look through a folder without a model: kinds, equal files, scans, names that look private. `cargo test -p factkeep-app`
- [ ] 2.2 The words of a PDF with their page, by PDF.js, which is allowed already. First measure it with ten real layouts: columns, tables, a password
- [ ] 2.3 The box for a message takes files and folders: dropped, pasted or by the button, one line for a folder, its parts, and the sentence before sending. The same box as in "New page". `pnpm --dir web test`, and a walk
- [ ] 2.4 The scenario "Files and another model" of `task-plans`, with its wall. It waits for this part, because no files come with a message before. What the code of 0.3 does, looked up on 30 December 2026 and not tried: the model of an agent is one header, `X-Factkeep-Model`, that the caller fills as it likes, and the runner sends none. A refused claim keeps back the task and its list of files. The files themselves are read by every key of the space, so a wall has to stand where pages and files are read, and holds by key. The model behind a key stays the word of its computer. A first test, for the claim only, is `files_and_another_model` in commit 672f71dc. `cargo test -p factkeep --test server`

## 3. admin makes a space

- [ ] 3.1 The skill `build`: notes for each file, the plan, the tasks, the comparing. Files: `kits/space-admin`
- [ ] 3.2 An invented company of about 100 messy files, with planted faults and 20 questions, written before the skill is tried
- [ ] 3.3 First ten files, then all, with each runtime of admin. **Stop:** the owner names the limit of the cost first
- [ ] 3.4 The numbers go into `verification.md`, also if they are bad. Below 18 of 20 it does not come out

## 4. The end

- [ ] 4.1 `docs/start.md` begins with a folder of files, and `docs/limits.md` says what nobody reads
- [ ] 4.2 Everything. `cargo xtask verify`
