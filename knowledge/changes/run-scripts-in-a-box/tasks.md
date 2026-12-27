# Tasks

The owner asked for this plan on 27 December 2026 and said that nothing is built now. On 28 December 2026 the owner said to start the trial, part 1. Later that day the owner said to build the real engine: parts 2 and 3, the box and its library. They begin with Wasmi. The numbers of 1.2 decide whether Wasmtime takes its place, and the owner is asked then. Parts 4 to 7 wait for the owner. Each part ends with something that works, or with a reason to stop.

## 1. A trial that can stop it

- [ ] 1.1 Collect the real needs: ten small jobs for mandates, queries, cleaning and playbooks, with invented data. Mark those that a built-in rule or sum can do. If fewer than three are left, stop here. The list goes into `verification.md`
- [ ] 1.2 QuickJS in Wasmi and in Wasmtime, outside the workspace, with one function of `crates/core` beside it, and the same with Javy: start of a box, 10,000 short texts, a sum over 10,000 rows, memory, and the size of the program on each system. New packages are named to the owner before they are downloaded. Build `box.wasm` twice on two computers and compare the bytes. The numbers go into `verification.md`
- [x] 1.3 Dropped: agents were to write the jobs in JavaScript and in Lua, in a paid run. The owner chose JavaScript on 28 December 2026
- [ ] 1.4 The owner chooses what runs the WebAssembly, and whether to go on, with these numbers. The choice goes into `D-scripts-in-a-box`

## 2. The box

- [ ] 2.1 Contract: a script, its input and answer, its limits, and `box` for a tool of a bundle. `cargo test -p factkeep-contract`
- [ ] 2.2 The two new crates, their rules in `xtask/src/boundaries.rs`, and the outside crates in `deny.toml` after reading their licences. `cargo xtask check` and `cargo deny check`
- [ ] 2.3 A failing test for each scenario of `script-box`, with the red run in `verification.md`. `cargo test -p factkeep-script`
- [ ] 2.4 One call in a new box, with every limit, on macOS, Linux and Windows. `cargo test -p factkeep-script`
- [ ] 2.5 The process of its own: no store, no key, one space at a time, killed and started again. `cargo test -p factkeep-server`
- [ ] 2.6 Attacks: ways out, endless circles in built-in calls, memory, deep nesting, huge answers, and traces of another space. `cargo test -p factkeep-script -p factkeep-server`

## 3. The library

- [ ] 3.1 A failing test for each scenario of `script-library`. `cargo test -p factkeep-script`
- [ ] 3.2 The kinds, `needs`, and errors with the line of the script. `cargo test -p factkeep-script`
- [ ] 3.3 `box:number`, `box:text`, `box:read` and `box:facts`, each with its cases, its rules for invented input and its examples. `cargo test -p factkeep-script`
- [ ] 3.4 The second program in Python for numbers, and the comparison with `crates/core`. `cargo test -p factkeep-script`
- [ ] 3.5 The guide and the help from one source, and the check that every function has a description, cases and an example. `cargo xtask check`
- [ ] 3.6 `box.wasm` built again in CI and compared, the kept scripts on three systems, and the 20 usual jobs with their steps. `cargo xtask verify`
- [ ] 3.7 `factkeep script new`, `try`, `test`, `help` and `made-by`, and cases before a yes. `cargo test -p factkeep`
- [ ] 3.8 `box:date`, `box:rows` and `box:agree`, each only when two real scripts need it. Else it stays out, and this line says so. `cargo test -p factkeep-script`

## 4. The order of a query

- [ ] 4.1 A failing test for each scenario of `query-order`. `cargo test -p factkeep-core -p factkeep-app`
- [ ] 4.2 Core: the order as a pure rule, and the 1,000 invented queries that compare it with the written order. `cargo test -p factkeep-core`
- [ ] 4.3 App: conditions, fields and built-in sums over any store, without a script. `cargo test -p factkeep-app`
- [ ] 4.4 The script as the last step, in parts, with `each` and an early stop. `cargo test -p factkeep-app`
- [ ] 4.5 Kept answers, and one run for questions that come together. `cargo test -p factkeep-app -p factkeep-server`
- [ ] 4.6 Places, turns and the share for a day. 500 waiting routines, and a person who asks. The numbers go into `verification.md`. `cargo test -p factkeep-server`
- [ ] 4.7 `factkeep query` with a script and with `--order`, and the same over MCP inside the limit of 10,000 characters. `cargo test -p factkeep -p factkeep-mcp`

## 5. Folders, tests and updates

- [ ] 5.1 Contract: `[scripts.NAME]` with `updates` in `plugin.toml`, a case, and a case that names a fact. `cargo test -p factkeep-contract`
- [ ] 5.2 A failing test for each scenario of `script-upkeep`, with the red run in `verification.md`. `cargo test -p factkeep-core -p factkeep-team`
- [ ] 5.3 Core: what changed between two versions, and whether it may go live by itself, as pure rules. `cargo test -p factkeep-core`
- [ ] 5.4 Cases run when a version is handed in, also those that name facts, with the rights of the caller. `cargo test -p factkeep-team -p factkeep-server`
- [ ] 5.5 The comparison with the last approved version, on the server and at the runner. `cargo test -p factkeep`
- [ ] 5.6 Planted mistakes, at most 50 for each version. `cargo test -p factkeep-script`
- [ ] 5.7 The second agent for scripts that decide, and the task to mend after a correction. A test uses a stand-in. `cargo test -p factkeep-team -p factkeep`
- [ ] 5.8 The page of a waiting version: rules, cases, differences, then code. The owner looks at a drawing of it first. `cargo test -p factkeep --test server`
- [ ] 5.9 A copy for another space, and the way through a folder and back. `cargo test -p factkeep`
- [ ] 5.10 The trial: agents mend 10 scripts with planted faults. Count wrong versions that went live and good ones that waited. The rules and a limit for the cost are written first, and the owner says yes to both before a paid run

## 6. The other places

- [ ] 6.1 A tool of a bundle with `box`. `cargo test -p factkeep-team`
- [ ] 6.2 A check of a mandate, if `accept-by-mandate` is built. `cargo test -p factkeep-team`
- [ ] 6.3 Cleaning and extraction for a source, if `add-sources` is built. `cargo test -p factkeep`
- [ ] 6.4 The start of a playbook, if `run-playbooks` is built. `cargo test -p factkeep-team`

## 7. The end

- [ ] 7.1 A guide `docs/scripts.md`, `docs/limits.md`, and the words box and kept answer in the glossary. `cargo test -p factkeep --test documents`
- [ ] 7.2 Breaks on purpose, each caught by a test: no limit of steps, no limit of memory, a box that is used twice, a kept answer for another space, a condition that moves when it must not, a failed check that counts as yes, a removed case that goes unseen, differences counted from the last update and not from the last yes, and an update that widens `needs`. The runs go into `verification.md`
- [ ] 7.3 Everything. `cargo xtask verify`

## Workflow follow-up

- After the owner accepts: `D-scripts-in-a-box` becomes active, and `D-plugin-standard` links to it where it speaks of WebAssembly. `D-approve-ahead-of-time` names the one exception for code: tested updates of scripts that clean or extract.
