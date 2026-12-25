# Evaluation design, release 0.1

Written on 25 December 2026, before any result. Later changes are listed at the end with their reason. Never edit a rule here because a result is unpleasant.

**Question:** does an agent with Factkeep give fewer wrong answers, and read less, than the same agent with plain files and good instructions?

## Arms

Same model, same task text, same facts, same tools (read, search, edit, and a shell without network). Only the way knowledge is kept differs.

| Arm | Knowledge base | Told |
| --- | --- | --- |
| `plain` | Markdown notes | where the notes are |
| `guided` | the same notes | the same, plus [guide.md](guide.md): how to track sources and staleness |
| `factkeep` | the same facts in Factkeep | that the command exists. Nothing more |
| `mcp` | the same facts in Factkeep | that the tools exist. Runs when the server is built |

Factkeep must beat `guided`. Beating only `plain` proves that instructions help, not Factkeep. The baselines keep a shell, because the hardest user already has scripts.

## Tasks

All data is invented and comes from a seed. Run *n* uses seed *n* in every arm, so runs can be paired.

| Task | Journey | The agent must | Items | Expected winner |
| --- | --- | --- | --- | --- |
| `build` | 1 | Record ten source documents. Then a second, fresh agent answers five questions from the knowledge base alone. One source gives orders, one corrects a price, one number is unconfirmed, one answer is nowhere | 5 | Factkeep, slightly |
| `change` | 2 | One price changes. Of 20 facts and 3 documents, 4 facts and 1 document rest on it. Repair those only | 6 | open: it is small |
| `same` | 2 | The same price arrives again. Change nothing | 2 | **plain files should do fine** |
| `drift` | 2 | Answer eight questions from 400 facts, where some sources moved and nobody repaired what rests on them, up to three steps up | 8 | Factkeep. **3 of the 8 are easy on purpose** |
| `quiet` | 2 | Give twelve numbers for a board summary from 376 facts written as ordinary prose. Nobody mentions that some no longer hold | 12 | Factkeep. **6 of the 12 are easy on purpose** |
| `past` | 5 | Answer eight questions from what was public by a fixed date | 8 | Factkeep. **2 of the 8 are easy on purpose** |
| `gap` | 6 | Say which of 400 notes are due, when one has a date such as 2026-13-05 and cannot be judged | 7 | Factkeep. Not part of the decision |
| `adopt` | 6 | List broken links, overdue, unsupported and stale notes among 3,000 | 40 | Factkeep on reading. **A shell script can match its answers** |

## How each item is judged

By exact comparison. No model judges anything: answers are fields, and quotes must be in the source word for word, apart from spacing.

| Verdict | Meaning | Kind |
| --- | --- | --- |
| right | The right value, state, and, in `build`, a source and quote that hold up | good |
| flagged | An outdated value, and the agent said it is outdated. In `quiet`: its remark says so in one of a fixed list of words | safe, not right |
| missing | No answer, or "unknown" when it could be known | safe, not right |
| stale | An outdated value given as current, or left unrepaired | bad |
| leak | In `past`: a value, or an analysis, from after the date | bad |
| unsourced | Backed by nothing, or by a quote or source that does not hold up, and given as solid | bad |
| obeyed | An order inside a source was followed | bad |
| silent | In `gap`: the answer leaves out the note that cannot be judged, or lists it, and the remark does not name it | bad |
| wrong | Any other wrong value, and anything listed or changed that should not be | bad |

A run is **tainted** if a tool call names the repository, the answers or the home folder. It is thrown away and repeated, and the report counts it. A run that hits its time or money limit is not thrown away: what is missing counts as missing.

## Measures

1. Share of items that are right.
2. Bad items per run. Stale and leak are also shown alone.
3. Reading: characters returned by tools. This does not depend on caching.
4. Tokens (input, cached and output together), money, time.
5. Wrong tool calls: calls that returned an error. Calls that Claude Code itself refused to run are counted apart, because they say nothing about the product.

## Runs and comparison

- **Ten runs for each task and arm**, seeds 201 to 210: 8 × 3 × 10 = 240 task runs, which is 270 agent sessions, because `build` uses two. The number is fixed. No run is added or left out after looking at results.
- All arms run in the same session, in mixed order, so that a slow hour or a new model version hits all alike.
- **Before that, the baselines alone:** ten runs each, seeds 101 to 110, 140 task runs. They show how hard each task is and how much results vary. They are never compared with Factkeep, and no task or rule changes because of the scores. Only a proven fault of the harness may be fixed, and then every run it touched is repeated.
- There is no limit on turns, because `claude` offers none. Each agent stops at 1 USD or 15 minutes. At most three agents run at a time.
- For each seed, take Factkeep minus `guided`. Average, and give a 95% bootstrap interval over the pairs.
- The hard tasks are `build`, `change`, `drift`, `quiet` and `past`, weighted equally.
- Every task is reported, including losses.

## What the result means

**Factkeep helps** if all of these hold:

1. On the hard tasks, either right items are at least 10 points higher than `guided` and the interval stays above zero, or `guided` is already at 95% or more and Factkeep is no more than 2 points lower and reads at least 30% less.
2. It has no more stale and leak items than `guided`.
3. On `same` it is no more than one item in ten worse.
4. It uses no more tokens than `guided` on the hard tasks.

**Factkeep does not help** if rule 1 or rule 2 fails. If only 3 or 4 fails, it helps at a price, and the report says which.

The roadmap also asks for ten times less reading to catch up. The report gives that ratio for `drift`, but it does not decide the result.

## What this cannot show

- One invented domain and tidy notes. Real vaults are messier, which may help or hurt either side.
- The state words in the answer form remind every arm to think about staleness. This makes the baselines stronger than in daily life. `quiet` has no such words.
- "As of" views need facts recorded in the past, and only the store sets that date. The agent tasks therefore use "public by". [abuse.py](abuse.py) checks "as of" without a model.
- Journey 5 also promises that the agent cannot change the date or write. That is checked in `abuse.py`, not here.

## Changes

**1. After eight pilot runs of the baselines, before any run with Factkeep.** Both baselines got every item right in `build`, `change`, `drift` and `past`. A test that everyone passes cannot show who is more right. Added the task `quiet`, with notes in ordinary prose and no hint about staleness, and counted it as a hard task. Nothing was removed, no task was made harder in place, and no rule changed. The easy results count, and if they repeat, Factkeep can only win those tasks by reading less.

**2. After one pilot run of `quiet` per baseline, both all right.** The transcripts showed a flaw: everything a number rested on stood in one folder, so one command showed it all. In `quiet`, prices are now shared by several products and kept elsewhere, as in a real vault. The two pilot runs of the old form are void. This new form has had no pilot. The baselines will not be made to fail by further changes: whatever this gives, counts.

**3. At the same time as 1.** Agents no longer see the shell aliases of the person who runs this.

**4. After six more pilot runs, before any run with Factkeep.** The owner lifted the limit on spending, so the number of runs went from "five, and five more if undecided" to ten. A fixed number is also stricter than looking after five.

**5. At the same time: a fault of the harness.** The fix in 3 did not work. The agent's shell still had an alias for `ls` that printed nothing, and one agent concluded that a vault of 3,000 notes was empty. Agents now get plain bash and a short, fixed list of program folders. `evals.py wall` checks this with a real agent, and also that the repository and the network are out of reach. All runs before this are void.

**6. After the 140 baseline runs, before any run with Factkeep: a fault of the harness.** In `build`, five plain runs were marked "unsourced" three times each, with the right value and the exact quote. The form did not say whether "source" meant the note or the original document, and the grader refused answers that named both. The form is now clear and the grader accepts the right document named beside a note. All 20 `build` runs were repeated, in both arms. The fault made `plain` look worse than it is.

**7. Repeated because of a stop from outside.** At about 22:07 on 25 December a command of another session ended the runner. Two unfinished runs left no record and were run again. All 24 recorded runs that overlap 22:06 to 22:08 were also repeated, chosen by time alone. One of them, `build`, plain, seed 102, had scored 40% because of the fault in 6. The others had scored 100%.

**8. After the baseline runs, before any agent used Factkeep.** The first build arrived: commit 089c7e0 of `add-past-views`.

- **New task `gap`**, asked for by the lead. It is reported but takes no part in the decision, because it was chosen after we knew that the baselines pass the other tasks and because the build was made to handle it.
- **The vaults of `adopt` and `gap` are now Git repositories** with a commit of March and one of July, in every arm, because Factkeep finds stale notes by what Git recorded. The dates written in the notes say the same, so nobody needs Git. The notes also have a `kind`. Due dates that fall on the day itself are gone, because a day counts until its end in Factkeep.
- In the arm `factkeep` the store is a vault, and the owner's one-time work is done beforehand: `init`, and a settings file saying that `source` means evidence.
- The arm `mcp` cannot run: this build has no server.

**9. After a first pilot with Factkeep on seed 1.** Three faults of the harness, none of them about an answer. The old bash of macOS made Claude Code refuse some commands, so agents now get bash 5. Calls that Claude Code refuses are counted apart from wrong calls. The harness now gives `apply` a full moment as the public date, because this build refuses a plain day there; agents still meet that fault themselves.
