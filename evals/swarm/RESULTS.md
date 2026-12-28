# Results of the counted runs, 26 December 2026

**In our test the agents did worse with the server than with a shared Git folder.** This is the wording that [RULES.md](RULES.md) sets for this result. The folder had almost everything right in the trials already, so the server could hardly win on right answers here. It could lose, and it did.

**The server itself kept every promise we tested.** No work was lost, no task was done twice, and no key reached further than it should.

Build: Factkeep b32da95. Harness: eb88db9. Computer: Apple M4, 10 cores, 16 GB, macOS 27.0.1. All runs are shown, and none was left out. The raw results are in [results](results).

## Part 1: without models. It holds

| Swarm, seeds 1 to 10 | |
| --- | --- |
| Findings | 0 |
| Tasks done | 24,279 of 24,279 |
| In each run | 60 clients killed, the server killed 3 times, 29 to 44 late pushes refused |
| Conflicts in each run | 19 to 68 |

| Size: 100,000 finished tasks, 1,000 waiting | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| Single claim, slowest hundredth (goal: under 100 ms) | 11.7 ms | 8.8 ms | 9.7 ms |
| Push, slowest hundredth | 7.5 ms | 8.6 ms | 8.2 ms |
| Arrival to claim, slowest hundredth | 22.4 ms | 22.1 ms | 21.5 ms |
| 1,000 claims at once, median (no goal) | 2.7 s | 2.6 s | 2.6 s |
| Load of the Mac, start and end | 2.3, 1.9 | 1.9, 1.7 | 1.7, 1.5 |

- **Less tested than planned:** conflicts. An early build had 430 to 490 in each run. My guess is that tasks now go out in the order they were asked for. The rules were fixed, so the harness stayed as it was.
- **On a busy Mac the goal can fail.** In a trial at fcf7ccf with a load of about 6, one run had 173 ms and the next 22 ms.

## Part 2: rights. It holds

604 attacks by HTTP, MCP, the command line and the browser cookie, and 0 holes. The new web app was not in this build. **Do not count on this number.** On 28 December 2026 we saw that the script also counts attacks on an address that is not there, and such a refusal proves nothing. The [last retest](../retest/README.md) counts only what works for someone who may do it.

## Part 3: with real models. The server lost

Ten runs for each arm, Claude Haiku 5.5, 40 tasks in each run.

| | Folder | Server |
| --- | --- | --- |
| Right answers, of 400 | 399 | 389 |
| Log lines, of 240 | 240 | 215, or 239 (see below) |
| Origins, of 400 | 393 | 389 |
| Bad items | 1 | 32, or 8 |
| Tokens | 114.1 M | 50.1 M |
| Money | 3.13 USD | 1.64 USD |
| Minutes for a run, median | 9.2 | 6.8 |

Server minus folder, in points of 100: **-3.8, with a 95% interval from -8.4 to -0.8**. The server used 56% fewer tokens. By the rules this does not count as "as good, and cheaper", because it had more bad items.

**One fault of my grader, found after the runs.** In seed 907 it calls all 24 log lines lost. They are all stored, once each. An agent had written the log back as a plain fact and not as a document, and my grader reads only documents. Counted as there, the difference is -1.4, with an interval from -2.7 to -0.4, and 8 bad items against 1. The verdict is the same. The files in `results` keep the first grading.

### Why the server lost

- **Seven wrong counts, all in the server arm.** In the folder, all 240 counts were worked out by a script on the files. Over MCP the list arrives in the conversation and not as a file: 193 of 240 counts used no script, and 4 of those were wrong. In the other 47, 3 were wrong.
- **Four right answers in the wrong form.** The `ANSWER:` that the agent's instructions ask for was missing. The rules count these as wrong. All four were by `writer`.
- **One log line never written.** The agent said that it had no tool for the shared file `log`, and ended its task all the same.
- **The kind of an artifact can change without a word.** With `write`, an agent turned the shared document into a plain fact. The server took it, and later agents went on from there.

## What this does not show

- Agents that use the command line, where `factkeep pull` puts the inputs into a folder. That was not measured, and it may or may not avoid the wrong counts.
- Other models, more than one computer, a slow network, or longer work.
