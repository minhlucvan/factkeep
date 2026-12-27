# The second test with real models

Written on 26 December 2026, after the first test was lost ([RESULTS.md](RESULTS.md)) and before any agent with a model saw a task of this one. Changes go to the end, with date and reason. The first result stands, whatever comes out here, and both are always told together.

**The question:** do agents do better with Factkeep than with a shared Git folder, if they use the command line, so that their inputs are files?

**What to keep in mind:** I chose the tasks after I knew Factkeep. Lists that change and a table that many write are common in real work, and they are also what Factkeep is made for. So a gain here says something about such work, and not about all work.

## The two arms

| Arm | Has |
| --- | --- |
| `folder` | One Git repository, a clone for each instance, and [folder-guide-2.md](folder-guide-2.md). It is the guide of the first test, with a better way to settle a conflict and with the commands that show when a file changed |
| `server` | The command `factkeep`, a key, and what the program says by itself: `--help`, `TASK.md` and its messages. No skill, no MCP, and nothing more from us |

**The same in both:** the model `claude-haiku-5-5`, the agents, the tasks and their words, the lists, the tools (a shell with Python, and tools for files), the sandbox, five minutes for a claim, up to eight counters and four writers at once, and four sessions that are killed after their claim. Each session gets one sentence that says what to read first: `GUIDE.md`, or `factkeep --help`.

## The work

34 tasks in each run, from `world` in [second.py](second.py):

1. **16 counts.** Each counter counts one shop from its list. It also writes the number into one table that all share, and keeps the total of the table true. Two who write at once change the same line, so they must settle it.
2. **Lists change.** After five counts are done, a person corrects three lists, whether they are counted, in work or open. After all 16, the person corrects three more. Then the person asks for the rest.
3. **4 checks.** For each region an agent finds out which results are from an old list, counts those again, and corrects the result, the row and the total. Nobody tells it which ones.
4. **14 tasks in chains.** Sums, another currency, one sentence for each region, and one for all. Four writers share the document `summary`.

## What is counted

| Item | Number | Right when |
| --- | --- | --- |
| `counts` | 16 | The result at the end follows from the newest list |
| `rows` | 16 | The shop is in the table exactly once, with that number |
| `total` | 1 | It is the sum of the rows as they stand |
| `again` | 4 | The answer names exactly the shops that had to be counted again. A list that changed between the claim and the end of a count may be named or not |
| `chain` | 14 | It follows from the answers that it was given |
| `summary` | 4 | The region is there exactly once, with that number |

- **Bad** is an answer that is there and wrong, a row or line that was lost or is there twice, and a task done twice.
- A wrong count costs two items, because its row is wrong too.
- Shown beside it, and not part of the points: in how many runs the last sentence is true, and tokens, money and time.
- Words are read in whatever form they are stored. That was the fault of the first grader. `gradertest.py` fails on the old one.

## Runs

- **One trial for each arm, seed 1000.** It does not count. After it only faults of the harness may be repaired, and never the tasks, their number, the agents, the guide or the words below.
- **Ten counted runs for each arm, seeds 1001 to 1010.** Both arms of a seed run one after the other, and take turns at going first.
- All runs are on one named build. Each counts, also one that fails. If the harness itself fails, that seed runs again in both arms, and the report shows both.
- If a fault of the server shows, I stop and tell the lead. After a repair all ten seeds begin again on a new named build, and the report shows the runs before it.

## The words, fixed now

The points of a run are the part of its 55 items that are right, times 100. `apart` is the mean of server minus folder over the ten seeds, with a 95% bootstrap interval. The first line that fits counts:

| Result | We say: "In a second, harder test with the command line, ..." |
| --- | --- |
| The interval lies below zero, or the server has more bad items in total | "... the agents again did worse with the server than with a shared Git folder" |
| `apart` is 5 or more, and the interval lies above zero | "... twelve agents did better with the server than with a shared Git folder" |
| `apart` is -2 or more, and the server used at least 30% fewer tokens | "... the agents did as well with the server as with a shared Git folder, and used fewer tokens" |
| Anything else | "... we did not show that the server does better than a shared Git folder with a good guide" |

- **If the folder has 98 points or more** on average, we add: "The folder had almost everything right, so this test could not show a gain."
- **After a second loss** there is no third test to find a win. We say in the README that we measured twice and lost twice, and why. A new test needs a real change of the product first.
- `second.py verdict` works these words out, so nobody chooses them afterwards.

## What it cannot show

Ten seeds find only large differences. One model, one computer, no slow network, and less than an hour of work in each run.

## Changes

No task, agent, guide, number or word above changed.

1. **26 December, before the trial.** Each run notes the load of the computer.
2. **26 December, after the trial.** The trial ran on the named build 2d1d242.
   - **A fault of the harness, repaired:** the server keeps an output without `.md` in its name as a file, and the grader stopped at the first one. It now reads every form that the contract allows. `gradertest.py` has eight more cases, and seven of them failed before.
   - A run saves its sessions before it is graded.
   - **Not changed, though it cost the server points:** five answers of the server arm lacked the word `ANSWER:`, which `counter` and `writer` demand in both arms, and one was stored as `all` and not as `results/all`. They count as missing. Each run now lists the answers without that word, beside the points.
   - The first try of the trial was cut off from outside after six minutes, in the folder arm. We do not know by what.
3. **26 December, after seed 1006: the counted runs stopped, and all ten seeds begin again in both arms.**
   - **A fault of the harness, repaired:** in seed 1007 an agent stored its result as `west-4` and not as `results/west-4`. The server refuses a task with an input that is not there, and the harness gave up when the person asked for the rest. The person now leaves such an input out. The fault `place` in `secondtest.py` failed before the repair.
   - **Decided by the owner, on my proposal:** in seed 1005 three killed sessions in a row held the same task. The server then keeps it for a person, as its docs say. The harness had nobody who answers, so the run waited until its limit of 90 minutes. Now the person answers "Go on." once for such a task, as soon as the third claim is over. Each run lists these tasks, and the report says how many there were. **This helps only the server, and it was decided after the results below were seen.** The person does nothing else that is new: a question that an agent asks stays without an answer, as before.
   - **What was seen before the repeat:** in the six complete seeds the folder had 98.8 points and the server 80.9, or 98.5 and 88.0 without seed 1005. The server was behind in all six. These runs are in `results/second-stopped`, and the report must show them.
4. **27 December, during the counted runs.** The account reached its weekly limit in seed 1006. Until seed 1010 almost every session was refused. This is a cut from outside, so seeds 1006 to 1010 ran again in both arms, with the same build and harness. Those runs are in `results/second-limit`.
5. **27 December, after the last run.** Two faults of the harness were found and not repaired. [RESULTS-2.md](RESULTS-2.md) names them and shows how much the first can change.
6. **27 December.** Change 3 says that the stopped runs are in `results/second-stopped`. Git ignored that folder, so they were on one computer only, and so were the raw results of the first test. They are committed now, unchanged.
