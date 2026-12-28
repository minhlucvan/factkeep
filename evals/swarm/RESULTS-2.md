# Results of the second test with real models, 27 December 2026

**In a second, harder test with the command line, the agents again did worse with the server than with a shared Git folder.** `second.py verdict` gave these words. They were fixed in [RULES-2.md](RULES-2.md) before any run.

**So we measured twice and lost twice.** In the first test ([RESULTS.md](RESULTS.md)) the server was 3.8 points behind, and here it is 12.2. By the rules there is no third test until the product really changes.

**Why, in short:** the agents with the server made fewer wrong answers, 1 against 10. But many of their right answers came in the wrong form, under the wrong name, or not at all.

## The numbers

Ten runs for each arm, Claude Haiku 5.5, 34 tasks and 55 items in each run. Build 2d1d242, harness 0a092c6.

| | Folder | Server |
| --- | --- | --- |
| Points of 100, mean | 97.8 | 85.6 |
| Bad items (wrong, lost or twice) | 10 | 1 |
| Missing items | 2 | 78 |
| Runs whose last sentence is true | 9 | 1 |
| Tokens | 133.7 M | 91.5 M |
| Money | 3.61 USD | 2.60 USD |

Server minus folder: **-12.2 points, with a 95% interval from -15.6 to -8.9**. The server was behind in all ten seeds. It used 32% fewer tokens, which the rules count only for a server that is at most 2 points behind.

| Seed | Folder, right of 55 | Server, right of 55 | Load, folder | Load, server | Minutes, folder | Minutes, server |
| --- | --- | --- | --- | --- | --- | --- |
| 1001 | 53 | 47 | 7.9, 2.4 | 2.4, 1.4 | 14 | 13 |
| 1002 | 55 | 46 | 2.3, 7.8 | 1.4, 2.3 | 18 | 38 |
| 1003 | 55 | 51 | 7.8, 6.5 | 6.5, 10.6 | 16 | 13 |
| 1004 | 53 | 45 | 5.2, 4.4 | 9.9, 5.2 | 15 | 13 |
| 1005 | 55 | 49 | 4.4, 11.4 | 11.1, 10.5 | 16 | 43 |
| 1006 | 54 | 44 | 8.5, 12.3 | 3.6, 9.0 | 11 | 9 |
| 1007 | 55 | 48 | 12.3, 4.6 | 4.6, 8.4 | 12 | 13 |
| 1008 | 49 | 47 | 8.7, 13.1 | 8.1, 8.7 | 11 | 13 |
| 1009 | 54 | 51 | 12.4, 7.2 | 7.2, 5.5 | 15 | 68 |
| 1010 | 55 | 43 | 3.9, 3.9 | 5.5, 3.9 | 16 | 90 |

The load is that of the computer at the start and at the end. Other work ran beside most runs, so **we claim nothing about which way is faster**. No session failed because of the load.

## Why the server lost

1. **49 answers without the word `ANSWER:`, against 2 in the folder.** The agent's instructions ask for it in both arms. In 36 of the 49 the answer was a sentence, such as `west took 77196 marks`. All 36 agents had seen the instruction before they handed in. My guess: the goal in `TASK.md` says "Your answer is the sentence ...", and the form stands in another file, `agent/writer.md`. We did not test this.
2. **12 results under the wrong name, against 0.** The goal asks for `results/all`, and the agent wrote `outputs/all`. The server stored it as `all`, said "The task is finished", and gave no warning.
3. **Six tasks not done in seed 1010.** One task waited for a person, and five came after it. See the first fault below.
4. **Four runs waited long: seeds 1002, 1005, 1009 and 1010.** `factkeep pull` without `--minutes` claims for 30 minutes, though the prompt asked for five. In each of these runs a session that had claimed this way was killed.

**The folder lost its points in another way.** In four tasks the writer converted crowns into marks a second time. That gave a wrong sentence and a wrong line in `summary` each time, so 8 bad items. The other 2 are counts from an old list. No agent with the server made the first mistake.

## Faults of my harness, found after the runs

I repaired neither. By the agreement with the lead, a repair now means that all ten seeds begin again. On 27 December, after seeing this result, the owner decided to let it stand.

- **The person did not answer in seed 1010.** The owner decided that a person answers once for a task that three claims left unfinished. My code sees this only if the third claim runs out. Here the agent gave the task back, so the server asked for a person at once and nobody came. The person answered once in all twenty runs, in seed 1005.
- **All runs shared one temporary folder.** In the server arm, agents pulled 98 tasks into it, and about 90 times the program told them that a folder there belonged to another task. They then chose another name. This cost the server some work. I found no wrong answer that came from it, but I cannot say that it cost no points.

Counted in ways that are kinder to the server, it is still behind. These lines were chosen after the runs, and are not the result:

| Counted so | Server minus folder |
| --- | --- |
| By the rules | -12.2, from -15.6 to -8.9 |
| Full points for the server in seed 1010 | -10.0, from -13.3 to -6.5 |
| `ANSWER:` not needed, in both arms | -4.9, from -8.9 to -1.3 |
| Both | -3.3, from -6.5 to -0.4 |

## What happened on the way

- **The trial, seed 1000, does not count:** folder 50 of 55, server 49. The first try was cut off after six minutes, and we do not know by what. The grader failed on the server's run and was repaired, so there is no raw file of it.
- **The first counted runs were stopped in seed 1007** because of a fault of the harness. In their six complete seeds the folder had 98.8 points and the server 80.9.
- **The rule about the person helps only the server, and it was decided after those runs were seen.**
- **The account reached its weekly limit in seed 1006.** Seeds 1006 to 1010 had almost no agents at work and ran again in both arms. Seeds 1001 to 1005 were complete and stand.
- All of it cost about 11.2 USD.

## The raw results

| Folder | Holds |
| --- | --- |
| [second-counted](results/second-counted) | The twenty counted runs |
| [second-stopped](results/second-stopped) | The first counted runs, and the folder's trial |
| [second-limit](results/second-limit) | The runs that the weekly limit cut off |

```bash
cd evals/swarm && python3 aftersecond.py results/second-counted
```

## What this does not show

- Other models, more than one computer, a slow network, or longer work. A stronger model may keep to the form in both arms.
- Work in general. I chose the tasks, and I knew Factkeep.
