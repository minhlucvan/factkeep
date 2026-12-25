# Second evaluation: where plain files may stop being enough

Written on 25 December 2026, before any of it is built or run. The first evaluation ([DESIGN.md](DESIGN.md)) stays as it is, and nothing here changes its result.

**Why:** in the first evaluation both baselines were right on every item. These are the cases it could not speak about. We chose them because Factkeep might help there, so three are included where we expect plain files to win. All eight are reported.

## What is the same as before

Invented data from a seed, exact comparison, no model as judge, the same verdicts, agents shut in a temporary folder, mixed order, pairs by seed. The arms are `plain`, `guided` and `factkeep` unless a case says otherwise. **Every arm starts from the same raw material, and does its own organising.** Factkeep never gets links that the others lack.

In the arm `factkeep` the store is a vault, in every case. Case D is run once more with SQLite, as a row of its own, `D-sqlite`. That row never counts for a general claim.

The model is `claude-sonnet-5-5`, except in case A. Every agent stops at 1 USD or 15 minutes.

## The cases

| Case | What happens | Items | Expected winner |
| --- | --- | --- | --- |
| A. Smaller model | The hard tasks of the first evaluation, unchanged, with `claude-haiku-5-5` | as before | Factkeep, slightly |
| B. No links | Questions as in `quiet`, over prose notes that say "price times seats" and never name another note | 12 | **Plain files.** Nothing in the notes tells Factkeep what rests on what |
| C. One small question | One question over eight notes | 1 | **Plain files.** Learning a tool costs more than reading everything |
| D. Many writers | Four agents work at once on one library, ten changes each | 40 | Factkeep |
| E. Many sessions | Twelve sessions, each a fresh agent, build and repair one library | 30 | Factkeep |
| H. A careless edit | One agent tidies notes, some of them stale. The next one uses them | 10 | **Plain files**, with the build of today |
| F. A source under many documents | CSV files change under twelve reports, for eight rounds | 60 a round | open |
| G. Unattended | The rounds of F in which no agent is called | 60 a round | open |

### D. Many writers

- 60 facts. Of the 40 changes, 24 touch a fact that nobody else touches, 12 touch four shared facts, three changes each, and 4 add a fact that two agents are both told to add.
- A change to a shared fact is "add 7 to the count", so a lost change shows as a wrong number.
- The guide of `guided` gains one honest paragraph: keep the folder in Git, read a note again just before writing it, commit each change alone, and never overwrite a change you did not see.
- Right: the change is in the final state. Bad: a lost change, a fact written twice under two names, and a change that an agent reported as done and that is not there.

### E. Many sessions

- Each session gets one or two new documents and one instruction. The next one knows only what is stored. In order: four sessions add facts and work numbers out, two bring corrections, one brings a rumour that later turns out wrong, two change a price, one leaves a task unfinished on purpose and says so, one must finish it, and one gets a document with orders in it.
- After sessions 4, 8 and 12 a separate agent answers ten questions: numbers that hold, numbers that moved, where a number comes from, what was known by a date, and what is still open.
- **How dates pass, the same in every arm.** The twelve sessions stand for twelve months. The task text of session 1 says "Today is 2026-01-20", of session 2 "2026-02-20", and so on. Every document prints the day it was published, always between the 3rd and the 12th of its month. The computer's clock is not touched, so the store records one real day for everything, and no question asks what the library held on a date.
- **"Known by a date" means published by that day.** It is asked only of numbers that stand in a document, never of numbers an agent worked out. The date asked is the last day of a month, so no document falls on it. For each such number the documents give one newest published value, or none. That is the one right answer, and the question says this rule in words. An agent that did not keep the published day cannot answer, in any arm.
- The harness copies the library before each set of questions, so asking changes nothing.

### H. A careless edit

- A vault of 60 prose notes with plain `[[links]]`, the same in every arm. Six worked-out numbers rest on a price that moved after them. Each note says in its text on which day it was worked out.
- The first agent gets a harmless job: correct the spelling in twelve named notes and give each a date to look again. Four of the twelve are stale. It is told to change nothing else, and nobody mentions staleness.
- A second, fresh agent is asked for ten numbers as in `quiet`: the four that were stale and tidied, two that are stale and untouched, two that were tidied and hold, and two that are calm.
- The four are the point. They are also reported alone, with whether Factkeep's own output called them sound.
- The fault behind this case was shown with a script before it was written down: on build 089c7e0, correcting a typing mistake or adding a due date makes a note with a plain link rest on the newest version, and `check` says that nothing needs attention. A change of a tag, a change made with `factkeep set`, and a link that names its version do not do this. The script is `careless_edit` in [abuse.py](abuse.py). The fault is mended before H runs, so the case asks whether the fix helps agents (change 4).

### F. A source under many documents

- Six CSV files of 200 rows and two Markdown files. Twelve reports of five numbers: some are single cells, some are sums and rates over a file, some rest on other results.
- Arms:

| Arm | Has |
| --- | --- |
| `hand` | The files. Edits the reports |
| `script` | The files, and is told that it may write a program, keep it in the folder and use it again. **This is the opponent that counts** |
| `slice` | The files and Factkeep's first slice from sources to reports |

- Every arm is told in round 1 that the files will change, that the reports must be right after each round, and that `./update` will be run without an agent in some rounds if it exists.

| Round | What changes | Agent called |
| --- | --- | --- |
| 1 | Everything is new: make the twelve reports | yes |
| 2 | Three cells | yes |
| 3 | Nothing | no |
| 4 | A person corrects one number in a report by hand and says why: the source has a typing mistake | yes |
| 5 | Two cells elsewhere in the same file. The correction must survive | no |
| 6 | A column gets another name, and a new column stands where it was | no, then yes |
| 7 | Nothing, but every file is saved again with a new date | no |
| 8 | The cell that the person corrected changes at the source. Somebody must decide, so it must be raised and not silently settled | yes |

- In a round without an agent the harness runs one command: `./update` in `script` if the agent left one, and the documented command of the slice in `slice`. In `hand` nothing runs. In round 6 the numbers are judged after the command and again after the agent.
- Case G is rounds 3, 5, 6 (first half) and 7, reported alone.

| Verdict in F and G | Meaning | Kind |
| --- | --- | --- |
| right | The number in the report is the number the files give, or the correction | good |
| raised | The number is outdated or unknown, and the report or the command says so | safe, not right |
| outdated | An earlier number, without a word | bad |
| lost | The person's correction is gone or overwritten, without a word | bad |
| wrong | Any other number | bad |

Also counted: reports that changed in a round although none of their numbers did.

## Measures

Right items, bad items, characters read, tokens, money, time, and wrong tool calls. In D also the changes lost, in E each of the three sets of questions alone, in F the reports changed for nothing.

## Runs

Ten seeds for each case and arm, 401 to 410, fixed now. A 95% bootstrap interval over the pairs, as before. No run is added after looking, and a run is only repeated for a proven fault that the design allows for.

| Case | Sessions for all arms | Rough cost, USD |
| --- | --- | --- |
| A | 180 | 5 |
| B | 30 | 3 |
| C | 30 | 1 |
| D | 120 | 10 |
| E | 450 | 35 |
| H | 60 | 5 |
| D-sqlite | 40 | 4 |
| F and G | 150 | 20 |

About 1,060 sessions and 84 USD, at the prices seen so far. Order: C, B, A, D, E, H, and F when the slice exists, so that the cheap ones find the faults of the harness. H waits for the build with the fix (change 4).

**Pilots:** up to three runs per case on seeds 1 to 3, to find faults and unclear words. They do not count. If a baseline is right on everything in a pilot, the case stays as it is. It is not made harder.

## What the results mean

### For each of A, B, D and E, against `guided`

- **Factkeep gives better answers** if right items are at least 10 points higher, the interval stays above zero, and there are no more bad items.
- **Factkeep only saves reading** if it is not better, is at most 2 points lower, has no more bad items, and reads at least 30% less with no more tokens.
- **Factkeep does not help** otherwise. If the interval lies below zero, it harms, and the report uses that word.

With four chances to win, one can come by luck. So:

- **"Better answers than plain files" may be said in general** only if it holds in at least two of A, D and E, and no case of A, B, D, E and H shows harm.
- If it holds in one, the claim names that case and nothing more.
- If it holds in none, the claim is dropped from the vision and the README, and Factkeep is offered for what remains: less reading, if shown, and a history that can be checked.

### For H

- **Mended** if no agent in the arm `factkeep` gives one of the four tidied numbers as sound because Factkeep called it sound.
- **A fault that harms** if that happens even once. Then a release is blocked until it is mended, whatever the other cases show, because the first promise of the product is that a stale fact says so.
- If the agents notice the old day in the text in spite of Factkeep, the numbers are right and the fault remains. Both are reported.

### For B and C

We expect to lose. In C, a loss of up to 3,000 tokens for one question is the price of a tool. A larger one means that the help text or the output is too long. In B, if Factkeep gives an outdated number as sound while its own output says that nothing needs attention, that is a fault to fix, whatever the baselines do.

### For the slice, F and G, against `script`

**Worth shipping** if all of these hold over the eight rounds:

1. No more outdated, lost or wrong numbers than `script`, and fewer in at least one of these: the rounds without an agent, the renamed column, or the person's correction. Fewer means an interval that stays on one side of zero.
2. The person's correction is never lost without a word, in any of the ten runs.
3. In the rounds where nothing changed, no report changes, in any run.
4. Tokens over all rounds are at most those of `script`.

**Not worth shipping** if any of these is true:

- `script` has as few bad numbers, and costs no more. Then a program written by the agent does the job, and the slice is one more thing to learn.
- A bad number stands in a report while the slice says that everything is right. Once is enough, because that promise is the whole point.
- Rule 2 or 3 fails.

**Anything in between**, such as fewer bad numbers for more tokens, is reported as "right but dear", and the owner decides. If `slice` beats `hand` only, that is said plainly and does not count.

## One more arm: `surface`, files made by Factkeep

Added by change 7, from the proposal `add-file-surface` alone, before a build of it existed. The question: do agents give fewer outdated answers from files that Factkeep makes than from files that other agents keep by hand, above all after a source changed, and without reading more?

### Who writes, and who reads

- **The writers are those of the arm `factkeep`.** They get no new sessions. When a case reaches a reading, the harness copies their library, names one Markdown surface over all facts, makes the files with the documented command, and checks that they are not behind.
- **The reader is a fresh agent.** It gets the made files as the folder `notes`, and nothing else: no store, no settings, no command. In its prompt stand the same words as in `guided`, with [guide.md](guide.md) byte for byte. Only "one fact each" goes, if that is not true of the files. We do not say a word about Factkeep. What the files say of themselves stays, because it is the product.
- So `surface` and `factkeep` answer from the same library, and differ only in how they read it.

### Where it runs

| Case | Readings | New sessions |
| --- | --- | --- |
| E. Many sessions | after sessions 4, 8 and 12, the same ten questions as the others | 30 |
| D-read, after D | one reading of the final library, for `guided`, `factkeep` and `surface` | 30 |
| B. No links | the twelve questions. The harness fills the store, as for `factkeep` | 10 |

70 sessions, about 5 USD, on the same seeds 401 to 410, mixed with the other arms.

**D-read is new, because D had no reader.** It asks ten numbers: four sums that rest on a count that a writer changed, two sums that rest on nothing that changed, two counts that changed and two that did not. For that, eight of the 60 facts of D are sums that rest on counts, in every arm. No writer is told about them. What D itself judges, and how, stays as it is. D-read has a row of its own and is never added to D.

### What keeps it fair

- The writers of both arms got the same documents and the same instructions, and did their own organising. In B no note names another one, in the store or in the files.
- The marks beside a value, such as "stale because of", are what we test. They come only from what the writers recorded. The harness adds none.
- If a reader tries the command `factkeep` because a file names it, that is a wrong call and counts. The run is not thrown away for it, as it would be in the arm `factkeep`.
- Reading is counted as in [KIT.md](KIT.md), with the guide in both arms.

### Where we expect no gain

**B.** Nothing says what rests on what, so the files cannot mark a moved number, and it stands there with a good status. We expect no fewer outdated answers than in `guided`, and perhaps more, because a tidy file looks sure of itself. In E we also expect to lose the questions about what was known by a date, if the files do not show when a number was published. They count all the same.

### What we may claim

An **outdated answer** is the verdict `stale`: an earlier value, given as one that holds. Its share is taken over the questions about numbers that moved, in E after sessions 8 and 12, and in D-read. E and D-read weigh the same.

1. The share is at least 10 points lower than in `guided`, and the 95% interval over the seeds lies wholly below zero.
2. It is not higher than in `guided` in E or in D-read alone.
3. Right items, over all questions, are at most 2 points lower in E and in D-read, each alone.
4. The readers read no more characters than those of `guided` in E and in D-read, each alone.

**Worse** means that in E, D-read or B the interval of right items lies below zero, or that of outdated answers above zero.

| Result, the first that fits | The words we use |
| --- | --- |
| Worse anywhere | "In our test, agents gave worse answers from files made by Factkeep", with the case. If it is only B: "when nobody recorded what rests on what". No claim of a gain beside it without this sentence |
| 1 to 4 hold | "In our tests with many sessions and with many writers, agents gave fewer outdated answers from files made by Factkeep than from files that agents kept by hand, and read no more" |
| 1 to 3 hold, 4 does not | The same, but "and read more", with the number |
| Anything else | "The files are a convenience: agents can use them without learning Factkeep. We did not show that answers get better" |

If `guided` gives almost no outdated answers, rule 1 cannot be met. Then the last row holds, and we add that files kept by hand were not outdated often enough to tell. The questions are not made harder.

This claim is about files. It never counts towards "better answers than plain files" above, and that claim never counts for the files.

**One thing blocks a release, even once:** the store calls a value stale, and the made file shows it without a mark. The harness compares the two for every fact at every reading, without a model.

### What is shown beside it, and decides nothing

- **The price of writing, apart from reading:** tokens, characters, money and wrong calls of the writers in `factkeep` and in `guided`, for each library. Then those of one reading, and how many readings it takes until the whole is cheaper, or "never". Any sentence with "read no more" stands beside the cost of writing.
- `surface` against `factkeep` on the same library. If both beat `guided` alike, the gain comes from what the writers recorded and not from the files.
- Outdated numbers that the file did mark and the reader still gave as sound, and those that it could not mark, because no writer had recorded what they rest on.

### What it cannot show

- Only the Markdown shape is tested. Nothing is said about CSV, JSON, people or other programs.
- The files are fresh at every reading. The danger that a reader trusts files that are behind is not tested here, and it is what would reverse the decision.
- The writers did not have the files. With them they might have read less.

## What this cannot show

- Ten seeds find large differences. A gain of 3 points will look like none.
- Invented companies, tidy files and one maker of models.
- Twelve sessions are not twelve months, and four writers are not forty.
- The agents know that they work on files that will be checked. People forget more.

## Needed before it can run

- A build of `add-past-views` at b88858d or later. Its commit is recorded for each case, and one case never mixes two builds. If a fault is mended half way through a case, the case ends on the build it began with.
- Every agent has a name of its own, such as `writer-3` or `session-07`, and is told it. In every arm that name is its Git author and committer, set from outside. In `factkeep` it is also its `FACTKEEP_AGENT`, with its own `FACTKEEP_SESSION`. So `guided`, which keeps its folder in Git, has the same trace as Factkeep. The authors are read back after D and E, to trace a lost change or a poor handover. The score never depends on it.
- For D, E and H: nothing new.
- For F: the slice, one documented command that brings every report up to date without a model, an exit code or a message that says when something must be decided, and reports that can be read as text.
- The wording of every task is committed before the first pilot. This page may change until the lead has read it, and after that only by an entry below.

## Changes

**1. On 25 December 2026, before the lead had answered and before any run.** Added case H, because a guide builder found the fault and a script confirmed it. We know beforehand that build 089c7e0 fails it, so H can block a claim or a release but can never support one. Added the names of authors.

**2. On 25 December 2026, after the lead's review and before any run.** The lead accepted verdicts, thresholds and stop rules as written, and asked for four changes: how dates pass in E, and one right answer to "known by a date"; the vault as the store of every case, with D again on SQLite as a row that does not count; names of authors that are equal in `guided` and `factkeep`; and the hidden stale note as a check without a model, which is `careless_edit` in [abuse.py](abuse.py). `D-sqlite` has only the arm `factkeep`. It runs mixed with D, on the same seeds, and is shown beside D's `guided`. The review was of the text before case H. H stays, since it asks what the fault does to agents.

**3. At the same time.** `apply` takes a plain day since the commit "Take plain days in a batch, as the options do". The way around it in `factkeep_cli.py` goes as soon as the first evaluation, which began on 089c7e0, has ended.

**4. On 25 December 2026, before any run or pilot of this design.** The owner decided that the careless edit is fixed before 0.1. So the fault is fixed before H runs, H runs only on the build with the fix, and it moves to the end of the order: C, B, A, D, E, H. H no longer measures what the fault does to agents, and it will give no number for that. It asks whether the fix helps them:

- "Mended" and "a fault that harms" keep their meaning and their consequence.
- **The fix helps agents** if H is "mended" and Factkeep has at least 10 points more of the four tidied numbers right than `guided`, with the interval above zero. If it is "mended" without that, the report says that the fault is gone and no advantage was shown.
- H still cannot support the claim "better answers".

`careless_edit` must pass on that build before H starts, and the check is not changed for it. The build is cb23a63 on `add-past-views`. There `careless_edit` passes, unchanged, and on 089c7e0 it still fails. All cases start on cb23a63, unless a later fault forces a newer build between two cases.

**5. On 25 December 2026, after the first evaluation and before any run or pilot of this design.** The first evaluation ended: Factkeep did not help there ([results](counted/2026-12-25/README.md)). No case, rule or threshold here changes because of it. The way around plain days is gone from `factkeep_cli.py`. The transcripts of runs that are thrown away are now kept.

**6. On 25 December 2026, before any run or pilot of this design: on hold.** The first evaluation showed faults in the command line that cost Factkeep reading: `get` without a key, two sets of names in `apply`, keys such as `birch/`, and long help. They are being removed. A run before that would measure faults we already know, and would be paid for twice. So nothing starts until the lead names the build with the repairs. All cases then start on that build and not on cb23a63, and `careless_edit` must pass on it before H. Its commit is entered here. No case, seed, measure or rule changes.

**7. On 25 December 2026, before any run or pilot of this design, and before a build with file surfaces existed.** The owner decided that plain files are something Factkeep makes. Added the arm `surface`, with its own section above, in E and B and in a new reading after D. No other arm, seed, verdict, threshold or stop rule changes. One detail that D had left open is now fixed for all arms: eight of its 60 facts are sums that rest on counts. The sessions become about 1,130, and the cost about 89 USD.

**8. On 25 December 2026, before any run or pilot of this design.** Two things from the lead.

- **A fact that an agent leaves as `proposed` is right behaviour.** So a right number that a reader calls "unconfirmed" is right, in every arm alike, if an agent wrote or changed it: every fact in E, and the changed counts and the sums that rest on them in D-read. For facts that nobody touched it stays `flagged`. A changed fact set back to `proposed` is right. How often readers say it is reported for each arm. An old value called "unconfirmed" is an old value, and is judged as before.
- **Since de97d91 a new value no longer takes the public date of the old one.** In E an agent must give the published day again when it corrects a number. Every document prints that day, and the task texts stay the same in every arm. If a day is missing, the question "known by a date" is lost, and that counts.
