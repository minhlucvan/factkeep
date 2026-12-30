# Tasks

The owner read this plan and said on 30 December 2026: "Build it for 0.3". The code is compiled and tested once part 1 of `plan-before-the-work` is joined, because both change the same files.

## 1. The server

- [ ] 1.1 The shapes: being written, the page that is the order, what it follows, what was seen, questions with answers. A space from 0.2 reads as before. Files: `crates/contract/src/task.rs`. `cargo test -p factkeep-contract`
- [ ] 1.2 Handing over and taking back. A failing test first for each scenario of "Nobody begins before it is handed over". Files: `crates/team/src/by_hand.rs`, `claiming.rs`. `cargo test -p factkeep-team`
- [ ] 1.3 The order. A failing test first for each scenario of "The page that was handed over is the order", with orders by a stranger in the page, in a page inside and in an answer. Files: `crates/team/src/workspace/words.rs`, `pull.rs`
- [ ] 1.4 What it follows, and its boxes. Files: `crates/team`, with the reading of boxes in `crates/core`
- [ ] 1.5 Several questions, and their answers on the page. Files: `crates/team/src/claiming.rs`
- [ ] 1.6 The doors: the page, the command line, and MCP without going over the limit for its descriptions. With a reader, an agent and a key of another space. `cargo test -p factkeep --test server`

## 2. The app

- [ ] 2.1 "New task" opens the page. The small window goes, and all that it could do is on the page. `pnpm --dir web test`
- [ ] 2.2 "Hand over", "Follows", and the line when somebody else wrote. A walk from an empty page to a finished letter
- [ ] 2.3 The questions, the same part for a plan. Also with keys only, and at 390 pixels
- [ ] 2.4 What was seen beside each box, with the one that is not true first
- [ ] 2.5 The first load stays below its limit

## 3. The words for agents

- [ ] 3.1 `docs/for-agents.md`, `TASK.md` and the kits: what to ask first, go through each box, say what you took for granted

## 4. Is it good

- [ ] 4.1 The checks for a table of prices, written before anything runs
- [ ] 4.2 Both trials and the 30 hard cases. The numbers go into `verification.md`, also if they are bad. Below the line in the design it does not come out. A run that costs money waits for the owner

## 5. The end

- [ ] 5.1 `docs/tasks.md` and `docs/repeated-work.md`: one example of a page that is handed over, and when to use "Start" instead
- [ ] 5.2 `docs/limits.md`: what an agent says it saw is only its word
- [ ] 5.3 Everything. `cargo xtask verify`
