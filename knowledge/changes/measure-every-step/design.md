# Design

# Part 1: speed

## What is measured

All from outside, over HTTP, as a person or an agent meets it. One file, `routes.py`, knows the addresses, so a step that changes them changes one file.

| Part | Measures | Short, about a minute | Long, by hand |
| --- | --- | --- | --- |
| `pages` | Start, first table and first search after it, then table, search, open, save, table right after a save, memory | 1,000 and 5,000 pages | Also 20,000 and 100,000 |
| `crowd` | From a save until each watcher knows it, the save itself, 20 readers of a table, memory, processor time | 100 watchers, 5 saves a second | 10, 100 and 1,000 watchers, each with 5 and 40 saves |
| `first` | The slow tables, see below | 5,000 pages | Also 20,000 |
| `history` | Opening a page with many versions | 100 versions | Also 500 |
| `agents` | 64 requests of four agents are always under way, and one person opens and saves | Yes, with 5,000 pages | With 20,000 pages |
| `app` | What a browser loads before the first screen: files, bytes, time | Yes | The same. **Not built: the first drawn screen.** It needs a browser that a program drives, and the walks of the app have one |

- **How often:** 15 times for each number in the short run and 30 in the long one. We show the middle, the slowest hundredth where there are 100 values, and the slowest.
- **A save counts from the moment it was due,** not from when it was sent. Otherwise a slow server slows the measuring too, and hides its own waits. Saves are spread over the second.
- **The watchers run in up to four processes,** and each notes how late it is itself. In the first scripts one Python process played all 1,000. If our own lateness is more than a tenth of a number and more than 5 ms, the report says that the number is about us.

## A busy computer

- **Other programs are counted,** for a moment just before each part and during it. The processor time of all programs together, less our own, gives the cores that others used. macOS and Linux keep that count, also for programs that have ended.
- Before and after each part a **ruler** also runs: the same small work for the processor and for the disk. It is shown, and judges nothing.
- **We print the counts and judge nothing with them.** Two rules for a mark `disturbed` were wrong. The first compared the ruler before and after: it marked our own watchers and missed builds. The second allowed others three quarters of a core, and marked our own load on a quiet computer. A third one, with the count at rest, is tried by `selftest.py`. It is used only after it held on a quiet computer.
- We show the lowest and the highest run beside the middle one. No number stands alone.

## Comparing a step with the one before

`compare --old A --new B` runs both programs on the same computer in the order A B, B A, A B, B A, A B. That takes about 12 minutes.

- **"Slower" or "faster"** needs all three: at least 10% in the middle of the five pairs, at least 2 ms, and all five pairs in the same direction.
- With about 25 numbers, chance alone makes one look different now and then. So a number that looks different is measured in five new pairs, and is named only if it shows again.
- Everything else is **"no difference shown"**, with the smallest difference that this run could have seen.
- Numbers from another computer or another day are never compared. That is why the build before is kept or built again.

## How a result is kept

One file for each run, `evals/speed/results/<date>-<commit>.json`: format number, commit, hash of the program, system, cores, settings, loads, rulers and all values. No name of the computer and no path. The command refuses to write a result that Git would ignore. In the second test the raw results were ignored for a day, and nobody noticed.

## The open question: the slow tables

In every trial of the lead a few tables took 0.2 to 0.7 seconds. The guess: the first list is being built while others wait. `first` runs three ways that differ in one thing each:

| Way | If the guess is right |
| --- | --- |
| 20 readers at once after a start, nobody saves | Slow, and only in the first moment |
| One reader first, then the 20, nobody saves | Nothing slow |
| The same, with five saves a second | Nothing slow |

If only the third is slow, each save makes the list again while others wait. If all are slow, the cause is something else, such as the many requests at once, and the plan says so and looks further. Each slow table is noted with its moment. The answer goes to `save-the-index`.

# Part 2: the third test

## What must be true before it

1. `keep-identity` and `save-the-index` are built, and so are the three changes of this plan.
2. The two faults of the harness are repaired, each with a test that failed before.
3. The owner has read the rules and the cost, and said yes.

**The three product changes answer what cost points:** 49 answers in the wrong form, 12 results under a wrong name, and 6 tasks that were never done, because one waited for a person. **This is also a danger.** They were made after we saw the faults, so a test with the same tasks would only show that we repaired those faults. The third test therefore has other tasks.

## Two arms

As before: `folder` with Git and a guide, and `server` with the command and what the program says by itself. The same model, agents, tools, limits and killed sessions. **The folder gets better too.** A session that did not build Factkeep improves the guide and is told to make the folder win. It knows the faults that the folder arm had: numbers converted twice, and counts from an old list.

## The work

40 tasks in each run, five of each kind. Each kind has the same number of items, so neither half weighs more.

| A server should help | A folder should help |
| --- | --- |
| Lists change during the work: say what is old now, and repair it | Change a word in 60 files at once, except in quotes |
| Use the approved version, while a newer draft lies beside it | Many agents add to one long text |
| Answer a question about 2,000 pages, with every match | Find an exact phrase, with file and line |
| Follow a page that was renamed during the work | Say what changed between two old states of ten files |

- The table is fixed before a line of the harness is written. If a guess turns out wrong, the kind stays in its half.
- The words count **all** items. The two halves are shown beside them, and never as the headline.

## Rules fixed before the run

- Seeds 2001 to 2010, both arms of a seed one after the other, taking turns at going first. Two trial seeds, 2901 and 2902, do not count.
- Points, `apart` and the interval as in [RULES-2.md](../../../evals/swarm/RULES-2.md). The first line that fits counts:

| Result | We say: "In a third test, after two losses and after we changed the product, ..." |
| --- | --- |
| The interval lies below zero, or the server has more bad items | "... the agents did worse with the server than with a shared Git folder again" |
| `apart` is 5 or more, and the interval lies above zero | "... the agents did better with the server than with a shared Git folder" |
| `apart` is -2 or more, and 30% fewer tokens | "... the agents did as well with the server as with a shared Git folder, and used fewer tokens" |
| Anything else | "... we did not show that the server does better than a shared Git folder" |

- **All three tests are always told together,** also after a win.
- Whatever else we count after the runs is marked so, and never changes the words.
- A fault of the harness after the first counted seed means that all ten seeds begin again. That is a new cost, so it needs a new yes. After a second fault there is no result, and we say so.
- We claim nothing about time.

## If we lose again

The README says in its first part about teams that we measured three times and lost three times, and why. There is no fourth test. [Vision](../../Vision.md) says that without a gain over a plain folder we do not build the shared mind further. **So a loss puts that question before the owner,** and so does a result that shows no difference. The knowledge base for people is not judged by this test.

## Cost and the hard stop

| | USD |
| --- | --- |
| The second test: 680 tasks in the 20 counted runs | 6.21 |
| Third test, 800 counted tasks at the same price | 7.3 |
| Two trial seeds, 160 tasks | 1.5 |
| If the new tasks need half as much again | 13 in all |
| **Hard stop** | **15** |

- Every session has a limit of its own. Before each session the runner adds what was spent and the limits of all that still run. If one more could pass 15 USD, it starts none, and the running ones finish.
- It also stops when the account refuses a session, when the server fails, or when a run has no real sessions.
- A test that was stopped has no result. We don't take the words from fewer than ten seeds.

# Decisions

- **Python in `evals`, not a Rust benchmark in `crates`.** It measures the program that people get, and a build from any commit. What would reverse it: our own lateness is more than a tenth of the numbers also with four processes.
- **No spec for the speed command.** A scenario in a spec needs a Rust test in `crates`, and the command promises nothing to users.
- **No limit in CI.** What would reverse it: a computer of our own that does nothing else.
- **The default claim stays at 30 minutes.** In the second test 4 killed sessions held a task that long. That cost time and no points, while a shorter time would take slow work away from its agent.
- **Rejected: guess the results from the words of the goal.** Goals are free text. A task that names its results is exact, and one that names none works as before.
- **The word is `gives`,** as in the steps of a playbook.

# Risks

- [We choose the tasks and know the product] → half of the kinds favour the folder, and somebody else writes its guide.
- [Ten seeds see only differences of about 4 points or more] → the words claim nothing smaller.
- [One small model] → a stronger one may do well in both arms. A second model would double the cost.
