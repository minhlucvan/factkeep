# Tasks

Two parts that do not wait for each other. **1 and 2 can start when the owner says go. 4 needs a second yes, for the money.**

## 1. Speed (checker, only `evals/speed` and the two lines named here)

- [x] 1.1 `fake_server.py` and `selftest.py`: a small server with known times. The faults: every table 30% slower, only the first list slow, news that never arrives, and a measuring program that is itself late. Red first: `python3 evals/speed/selftest.py`
- [x] 1.2 `speed.py run`: the parts `pages`, `crowd`, `first`, `history` and `app`, short and long, from the trial script. `selftest.py` turns green, and the short run takes at most 90 seconds
- [x] 1.3 `speed.py compare` and `show`. The self-test finds the 30%, and finds nothing between two equal servers in 20 of 20 tries
- [ ] 1.4 `README.md`, `results/`, and the exception in `evals/.gitignore`. `git ls-files evals/speed/results` lists the starting numbers. **`crowd` and `first` have no good numbers yet: see the README**
- [ ] 1.5 One line in `AGENTS.md` under "Before you call it done", if the owner agrees: a step of the architecture brings its `compare`

## 2. The product (not the checker)

Touches `crates/team/src/shapes.rs`, which `describe-one-interface` changes too. **So it comes after that change, or its owner takes these tasks.**

- [ ] 2.1 `crates/team/src/shapes.rs`: what a task gives, with name and form. Failing tests for all eight scenarios, red run in `verification.md`: `cargo test -p factkeep-team`
- [ ] 2.2 `crates/team`: asking, `TASK.md`, and ending a task: `cargo test -p factkeep-team`
- [ ] 2.3 `crates/cli`, `crates/mcp`, `crates/server`: the field, the refusal and the corrected time on every way in: `cargo test -p factkeep`
- [ ] 2.4 `docs/`, the skill for agents and the glossary. `cargo xtask verify`

## 3. The harness for the third test (checker, only `evals/swarm`)

- [x] 3.1 The person also answers a task that was given back for the third time. New fault `giveback` in `secondtest.py`: red, then green
- [x] 3.2 Each session gets a temporary folder of its own. A fake session that leaves a file, and a next one that looks for it: red, then green
- [x] 3.3 `third.py`, `thirdtest.py`: the eight kinds of work, the grader, the words. Sound work and each known fault in both arms, without a model
- [x] 3.4 The hard stop: a fake model with a price, and proof that no session starts that could pass the limit
- [ ] 3.5 `folder-guide-3.md`, read by a session that did not build Factkeep and is told to make the folder win
- [ ] 3.6 `RULES-3.md` from the design, with the named build. Stop and show it to the owner

## 4. The paid test (needs the owner's yes to rules and cost)

- [ ] 4.1 Two trial seeds, which do not count
- [ ] 4.2 Ten counted seeds, then `third.py verdict`, `RESULTS-3.md` and the raw results, whatever comes out
