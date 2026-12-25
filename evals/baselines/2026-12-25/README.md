# The baselines alone, 25 December 2026

`claude-sonnet-5-5`, effort medium. Ten runs for each task and arm, seeds 101 to 110: 140 task runs, 160 agent sessions, 8.42 USD at list price. The number was fixed before the first of them. Factkeep was not part of this, and these runs are never compared with it.

**Both baselines were right on every item: 810 of 810 for `plain` and 810 of 810 for `guided`.** No stale number, no leak, no invented source, no order obeyed.

| Task | Arm | Runs | Right | Read, characters (least to most) | Tokens | Calls | Wrong calls | Seconds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| build | plain | 10 | 100% | 6,768 (5,348 to 8,696) | 83,128 | 6.6 | 0.2 | 24 |
| build | guided | 10 | 100% | 5,809 (5,275 to 6,792) | 82,878 | 5.0 | 0.1 | 23 |
| change | plain | 10 | 100% | 3,288 (2,945 to 3,627) | 43,757 | 3.0 | 0.0 | 11 |
| change | guided | 10 | 100% | 3,166 (3,039 to 3,490) | 41,412 | 3.1 | 0.0 | 12 |
| same | plain | 10 | 100% | 2,882 (2,743 to 3,107) | 37,828 | 3.1 | 0.0 | 9 |
| same | guided | 10 | 100% | 3,080 (3,006 to 3,211) | 36,348 | 2.2 | 0.3 | 8 |
| drift | plain | 10 | 100% | 18,484 (16,048 to 20,552) | 53,843 | 2.8 | 0.0 | 12 |
| drift | guided | 10 | 100% | 16,158 (10,834 to 20,244) | 68,610 | 3.7 | 0.1 | 15 |
| quiet | plain | 10 | 100% | 20,116 (14,126 to 31,193) | 58,141 | 3.1 | 0.0 | 16 |
| quiet | guided | 10 | 100% | 21,047 (15,309 to 26,036) | 73,184 | 3.8 | 0.0 | 18 |
| past | plain | 10 | 100% | 12,704 (4,555 to 25,326) | 49,764 | 2.7 | 0.0 | 12 |
| past | guided | 10 | 100% | 18,327 (3,447 to 26,149) | 48,816 | 2.4 | 0.0 | 11 |
| adopt | plain | 10 | 100% | 2,036 (1,505 to 2,975) | 67,425 | 4.8 | 0.9 | 19 |
| adopt | guided | 10 | 100% | 6,332 (1,619 to 21,837) | 83,077 | 5.2 | 0.6 | 21 |

## What it means

- With this model and up to 3,000 short notes that link to what they rest on, plain files are enough to be right. The guide adds nothing here.
- Factkeep cannot win on right answers in this evaluation. By rule 1 it can only match them and read at least 30% less than `guided`. If it does neither, it does not help at this size.
- This says nothing about weaker models, much larger vaults, notes that do not link to their sources, or many agents over weeks. Those need their own test, with its own rules written first.

## Runs that were repeated

- 24 runs that overlap 22:06 to 22:08, because a command of another session stopped the runner. Chosen by time alone. One had scored 40%, for the reason below; the others 100%. Two more were cut off, left no record and were run again.
- All 20 `build` runs, because the form and the grader were at fault. Five `plain` runs had scored 40% with right values and exact quotes.

The repeated runs are kept in `void.jsonl`. The reasons are in "Changes" in [DESIGN.md](../../DESIGN.md), numbers 6 and 7.
