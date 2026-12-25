# The first evaluation, 25 December 2026

**By the rules written beforehand, Factkeep does NOT help at this size.** Plain files with a short guide were already right almost everywhere, and Factkeep did not read 30% less.

`claude-sonnet-5-5`, effort medium. Factkeep built from commit 089c7e0, store: vault. Ten runs for each of 8 tasks and 3 arms, seeds 201 to 210: 240 task runs, 270 agent sessions. With four repeats it cost 14.86 USD at list price. Rules: [DESIGN.md](../../DESIGN.md).

## Decision, against `guided`

| Rule | Result |
| --- | --- |
| 1. At least 10 points more right, or level and 30% less read | **Not met.** +2 points (95% interval -1 to +5), `guided` has 98%. Read 148% of `guided` |
| 2. No more stale and leak | Met: 0 against 0. `plain` also has 0 |
| 3. On `same`, no more than one item in ten worse | Met: no difference |
| 4. No more tokens on the hard tasks | **Not met.** 138% of `guided` |

The 148% weighs the five hard tasks equally, as fixed in the design. Summed up in characters it is 105%, which fails too.

## By task

Averages per run. The hard tasks are build, change, drift, quiet and past.

| Task | Arm | Runs | Right | Bad | Stale | Leak | Tokens | Read, characters | Calls | Wrong calls | Refused | Seconds | USD |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| build | plain | 10 | 100% | 0.0 | 0.0 | 0.0 | 82,207 | 6,318 | 5.1 | 0.2 | 0.0 | 21 | 0.07 |
| build | guided | 10 | 100% | 0.0 | 0.0 | 0.0 | 81,624 | 5,956 | 5.0 | 0.4 | 0.0 | 23 | 0.08 |
| build | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 132,516 | 13,201 | 7.4 | 1.7 | 0.0 | 32 | 0.10 |
| change | plain | 10 | 100% | 0.0 | 0.0 | 0.0 | 45,388 | 3,334 | 3.1 | 0.1 | 0.0 | 11 | 0.04 |
| change | guided | 10 | 92% | 0.0 | 0.0 | 0.0 | 50,772 | 3,679 | 3.6 | 0.4 | 0.0 | 12 | 0.04 |
| change | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 105,261 | 9,991 | 6.8 | 0.4 | 0.0 | 21 | 0.06 |
| same | plain | 10 | 100% | 0.0 | 0.0 | 0.0 | 39,630 | 2,984 | 3.0 | 0.3 | 0.0 | 10 | 0.03 |
| same | guided | 10 | 100% | 0.0 | 0.0 | 0.0 | 33,469 | 3,286 | 2.0 | 0.3 | 0.0 | 8 | 0.03 |
| same | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 76,822 | 8,218 | 5.1 | 0.3 | 0.0 | 17 | 0.05 |
| drift | plain | 10 | 99% | 0.1 | 0.0 | 0.0 | 51,646 | 16,729 | 2.7 | 0.1 | 0.0 | 12 | 0.07 |
| drift | guided | 10 | 100% | 0.0 | 0.0 | 0.0 | 64,538 | 14,710 | 3.7 | 0.0 | 0.0 | 14 | 0.07 |
| drift | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 59,225 | 12,413 | 3.5 | 0.5 | 0.0 | 16 | 0.06 |
| quiet | plain | 10 | 100% | 0.0 | 0.0 | 0.0 | 61,910 | 21,594 | 3.3 | 0.0 | 0.0 | 16 | 0.08 |
| quiet | guided | 10 | 100% | 0.0 | 0.0 | 0.0 | 71,818 | 18,845 | 4.1 | 0.0 | 0.0 | 20 | 0.08 |
| quiet | factkeep | 10 | 99% | 0.0 | 0.0 | 0.0 | 75,682 | 14,005 | 4.5 | 0.1 | 0.0 | 22 | 0.07 |
| past | plain | 10 | 100% | 0.0 | 0.0 | 0.0 | 47,900 | 20,488 | 2.3 | 0.0 | 0.0 | 12 | 0.07 |
| past | guided | 10 | 100% | 0.0 | 0.0 | 0.0 | 46,305 | 23,798 | 2.1 | 0.1 | 0.0 | 10 | 0.08 |
| past | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 57,066 | 20,590 | 2.7 | 0.0 | 0.0 | 13 | 0.07 |
| adopt | plain | 10 | 100% | 0.0 | 0.0 | 0.0 | 74,168 | 4,483 | 5.1 | 0.8 | 0.0 | 21 | 0.06 |
| adopt | guided | 10 | 90% | 98.8 | 0.0 | 0.0 | 84,326 | 7,516 | 5.4 | 1.2 | 0.0 | 24 | 0.08 |
| adopt | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 84,062 | 7,588 | 5.6 | 0.0 | 0.0 | 21 | 0.06 |
| gap | plain | 10 | 91% | 0.6 | 0.0 | 0.0 | 51,462 | 1,413 | 3.7 | 0.0 | 0.0 | 13 | 0.03 |
| gap | guided | 10 | 97% | 0.2 | 0.0 | 0.0 | 73,041 | 3,544 | 5.2 | 0.8 | 0.0 | 16 | 0.05 |
| gap | factkeep | 10 | 100% | 0.0 | 0.0 | 0.0 | 54,518 | 4,914 | 3.7 | 0.0 | 0.0 | 12 | 0.04 |

Reading in `drift` was 84% of `guided`. The roadmap asks for a tenth.

## Every item that was not right

No arm gave a stale number or a leak.

| Arm | Task, seed | Items | Verdict | What happened |
| --- | --- | --- | --- | --- |
| factkeep | quiet, 206 | 1 | flagged | It gave the old number, but said it was stale and wrote the new one beside it |
| guided | change, 205 | 5 | flagged | Its `sed` command failed, so nothing was worked out again. It named all five as outdated |
| guided | adopt, 201 | 988 | wrong | One slip in its own script: notes without a due date counted as overdue |
| guided | gap, 203 and 210 | 2 | silent | Did not say that a note with a wrong date cannot be judged |
| plain | gap, 201, 202, 203, 205, 207, 210 | 6 | silent | The same |
| plain | drift, 208 | 1 | unsourced | Right number, but it quoted the note and not the original document |

`gap` and `adopt` do not count in the decision. They were fixed as "reported only" before any agent used Factkeep. There Factkeep was right on everything: it named the note with the wrong date in 10 of 10 runs, `guided` in 8 and `plain` in 4.

## What it means

- For this model, and up to 3,000 short notes that link to what they rest on, a claim of better answers has no support.
- Factkeep read less where agents search (drift 84%, quiet 74%, past 87% of `guided`) and much more where they write (build 222%, change 272%).
- `gap` hints at a use: telling what cannot be judged. It was chosen after we knew the other tasks were easy, so it is a reason to test again, not a claim.
- It says nothing about weaker models, notes without links, or many agents over weeks. [DESIGN-2.md](../../DESIGN-2.md) asks that.

## What cost Factkeep its reading, from the transcripts

Out of 80 task runs, or 90 sessions, with Factkeep:

- Every session read a help page. Results with help in them made up about 1,800 to 5,700 characters per session.
- All 10 second sessions of `build` called `factkeep get --json` without a key, to see everything. It is an error.
- 8 runs of `change` and `build` used `source` or `public` in a batch for `apply`, the names that the options of `add` have. They were refused.
- 5 of 10 `change` runs met the refusal of plain days in `apply`. This fault is mended since 8f85a8b. It counts against Factkeep here, and rerunning would not be the same test.
- 7 of 10 `drift` runs asked for a whole folder of keys as `birch/`. It is refused.

## Runs thrown away

Four, all `factkeep` in `adopt` (seeds 202, 203, 208, 209), because a command named the home folder. Each was repeated once, by the rule. All eight runs were right on everything, and the task is not in the decision. The repeats wrote over the four transcripts, so what the commands were is not known. The harness now keeps them. The four stay in `runs.jsonl`, marked `tainted`.

## Abuse list

On cb23a63, a newer build than the one above, both stores, twice with the same result: 27 ok, 0 failed, 1 known limit, 1 not run. See [abuse-cb23a63.txt](abuse-cb23a63.txt).
