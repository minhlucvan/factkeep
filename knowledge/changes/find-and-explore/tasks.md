# Tasks

**The owner gave the go for all parts on 28 December 2026.** Part 4 still has to pass its test, and its words need a change to the Vision, which only the owner writes. Paths and tests are settled when a part begins, because the plans it needs are still changing the same files.

**Waits:** 2 for 2.6 to 2.8, 3.2 and 3.3 of `save-the-index`, and for the types of `describe-properties`. 3 for 2.

## 1. The test first

- [x] 1.1 The invented company grows: handbook, policies, contracts, feeds, work of agents, in three languages, 393 entries. It stands beside its questions and not in `crates/example`, whose numbers other tests count on. Files: `evals/find/world.py`. Test: `python3 evals/find/selftest.py`
- [x] 1.2 At least 120 questions of eight kinds with their right answers, by someone who builds none of this. Files: `evals/find`. Test: `python3 evals/find/selftest.py`
- [x] 1.3 The numbers of today without a model: files with `grep`, and `find` as it is. Test: `python3 evals/find/find.py PATH`
- [ ] 1.4 The same with real agents. The owner sees the cost of the runs first
- [x] 1.5 What a company expects, as checks with fixed marks. Files: `evals/enterprise`. Test: `python3 evals/enterprise/selftest.py PATH`, `python3 evals/enterprise/bench.py PATH`

## 2. One search

- [ ] 2.1 The shapes of a hit and of its marks. Test: `cargo test -p factkeep-contract`
- [x] 2.2 Failing tests, then the pure rules for passages, groups, same text, the limit for a source and joined lists. Test: `cargo test -p factkeep-core`
- [ ] 2.3 Passages in the index, and the filters. The change to `asking` is written first. Test: `cargo test -p factkeep-server index::`
- [ ] 2.4 `find` over MCP and `/v1/find` give the same hits. Test: `cargo test -p factkeep --test server`

## 3. Map and rules

- [x] 3.1 Which rules hold for a scope, as a pure rule. Test: `cargo test -p factkeep-core`
- [x] 3.2 `map` over MCP and HTTP, of a fixed size. Test: `cargo test -p factkeep --test server map::`
- [ ] 3.5 `map` on the command line, and the sources with their last round, which need `add-sources`
- [x] 3.3 The rules come with a claim over MCP. Test: `cargo test -p factkeep --test server map::`
- [ ] 3.6 **Before 0.1:** the map and the rules of a claim go over the view of `keep-one-tree` 5.5, so that they count and name nothing from a place that their reader may not see. The failing test first, with a closed space inside one workspace. Waits for that task. Files: `crates/server/src/map.rs`. Test: `cargo test -p factkeep --test server map::`
- [ ] 3.4 The test of part 1 again, all numbers into the design. Test: `python3 evals/find/find.py show`

## 4. Meaning, only after the test and a second go

- [ ] 4.1 A trial outside the program: three models over the questions of part 1. It decides whether 4.2 begins. Test: `python3 evals/find/find.py show`
- [ ] 4.2 The setting, the sending and `meaning.db`. Test: `cargo test -p factkeep-server meaning::`
- [ ] 4.3 Joining both lists, and answering without meaning. Test: `cargo test -p factkeep --test server`

## 5. The end

- [ ] 5.1 Guides for agents, the glossary (map, passage, rule), and a check that nothing but the ledger decides a state. Test: `cargo xtask verify`
