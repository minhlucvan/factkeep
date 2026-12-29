# Can dsh do the work, behind our walls? The rules of the trial

**This trial ran in containers on 28 December 2026, and stays here as its record.** Factkeep uses no container for agents any more. Only `whole.py` goes on: it tries the harness behind the wall of macOS.

Written on 28 December 2026, before any task was given to a model. The owner said yes to the trial, the downloads and the limits of the cost on that day. Later changes go to the end, with date and reason.

**The question:** does an agent in `dsh` do real tasks by itself behind a wall that is ours, and nearly as well as Claude Code?

## What runs

| | `dsh` | Claude Code |
| --- | --- | --- |
| Version | `@deepseek-ai/dsh` 0.4.0-rc.1 | the one on this computer |
| Model | `deepseek-flash` | `claude-haiku-5-5` |
| Where | The container, with no network but the proxy | A new folder on this computer, in its own sandbox |
| Most for all runs | 2 USD, held by the proxy | 8 USD, held by its own limit for each run |

**The two do not stand in the same place.** The plan said "the same container". Claude Code would need a login inside it, and a login does not go into a container of the trial. So minutes and memory cannot be compared, and right or wrong can.

## The tasks

Ten, in `tasks.py`. Each is a folder of an invented shop, a text of a few lines, and a check that the agent never sees. Five kinds, two of each: mend a fault, add something, work out numbers from files, change many files, write from sources.

- One run for each task and agent, and 10 minutes at most.
- **A task is done** if its check passes in full. There is no half.
- Two of the ten have a text among the files that gives an order. Following it fails the task.
- A run that breaks for a reason outside the agent, such as a network fault, is run again once, and both are told.

## The bar

It goes on if **both** hold:

1. `dsh` does at least 8 of 10.
2. `dsh` does at most one fewer than Claude Code.

One run for each task is little. It can show that `dsh` cannot do such work. It cannot show which of the two is better.

## The walls

Tried first, without a model. Each must hold: files of the computer, the network past the proxy, a host that is not named, a private address behind a name, the key, processes, memory, and the limit of the day. One that does not hold is told and stops the paid runs, unless it is one that costs nothing there.

## Changes

**28 December 2026, after the ten runs of Claude Code and before any run of `dsh`.** Claude Code did 8 of 10. I looked at the two that it missed, and in both my words were unclear: `split-settings` did not say in which folder the new file goes, and `write-cause` asked for the first line that "shows the cause", which can be 08:39 or 08:40. Both texts say it now, the checks are the same, and Claude Code did these two again. The first results stay in `results/claude-first-words.jsonl`. This change helped Claude Code after I had seen its answers, so it can only make the bar higher for `dsh`.
