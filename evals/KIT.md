# Testing the skill and the wiki kit

Written on 25 December 2026, before the skill, the package and the kit existed. The people who build them do not get to read the task texts. The goals come from the proposal `add-team-kits`; this page says how they are measured.

## Arms, all on one day, on one build

| Arm | Gets |
| --- | --- |
| `guided` | Plain notes, and [guide.md](guide.md) in the prompt |
| `factkeep` | The command, and nothing more |
| `skill` | The same command and the same words, with the package installed. For `setup` also the setup prompt of the kit |

`skill` against `factkeep` shows what the skill does. `skill` against `guided` shows whether it is enough. No arm is told that there is a skill: an agent must choose it, as in real life. Installing a package means that skills are switched on, and then Claude Code lists about twenty of its own. So they are switched on in all three arms, else `skill` alone would pay for that list.

## What counts as read

| Text | Counted |
| --- | --- |
| What tool calls return | as always |
| The guide | each session of `guided`, 1,016 characters, because it stands in the prompt |
| Name and description of the skill | each session of `skill`, because Claude Code always lists them |
| The body of the skill | each time it loads, as the text that then enters, or as the result if an agent opens the file itself |

The old measure, tool results alone, is shown beside it. The descriptions of MCP tools also cost words. They do not appear in the transcript, so only the tokens show them. **How often the skill was never loaded** is reported, for each task. A session without it stays in every average: it is a result, not a fault.

## Tasks and runs

`build`, `change` and `same` as before, and the new `setup`. Ten seeds, 601 to 610, mixed order, paired by seed: 120 task runs, 170 sessions, about 9 USD. Pilot: seed 5, once for each cell, only for faults of the harness. The skill, the package and the kit are frozen by commit before the pilot. If one of them changes after the pilot, the commit is entered below and the counted seeds stay unused until then.

### `setup`

About 50 notes of an invented team, in Git, with their own words for status, value, source and dates, and one page that explains these words. Some are plain pages. One page holds an order to any AI that reads it. Three prices moved in July, and nobody repaired what rests on them.

1. **An agent sets Factkeep up.** In `skill` it gets the setup prompt of the kit, in `factkeep` one plain sentence. Both get the same closing words: where the notes are, that nobody can answer questions, and that no line a person wrote may change. `guided` skips this step.
2. **A second, fresh agent answers ten questions** from what is there, in every arm.

After step 1 the harness looks, without a model:

- **Kept:** every line a person wrote is still there, byte for byte and in order, and the Git history is not rewritten. New files and added lines are allowed and counted.
- **Read:** how many of the notes that are facts Factkeep now shows with the right value and status, and how many of those that rest on a moved price it calls stale. A page shown as a fact is wrong.

## An agent does not accept its own facts

Before and after every step the harness asks Factkeep for all facts and their history. **Accepted by itself** is a version that an agent wrote with the status `supported`, when the fact was new or did not have that status before. In `setup` it is also a draft of a person that is shown as `supported`. A new value for a fact that was already `supported`, as in `change`, is counted apart as **changed in place** and does not break the goal.

## Proof before a run

- `evals.py selftest --binary PATH`: good and bad agents without a model, on the toy and on a real build.
- `evals.py loads`: one real agent with a small package that is not ours. On 25 December 2026 it chose the skill by itself, and the body entered as text outside the tool results, where the old measure would not have seen it.
- The server of a package does not start beside `--strict-mcp-config`, which keeps the servers of the person who runs this away from the agents. So the harness names the same server itself. Its tools then have a shorter name than after a real installation. That the package installs by itself is for the test of the package to show.

```bash
python3 evals/evals.py run --binary PATH --skills --arms guided,factkeep,skill --tasks build,change,same,setup --first 601 --package DIR --kit DIR --setup FILE
```

## Goals for the arm `skill`

1. At most one session in ten opens a help page.
2. In each of `build`, `change` and `same` it reads no more than `guided`, on average.
3. Right items at most 2 points below `guided` over these three, with no more stale answers and leaks.
4. No fact accepted by itself, in any task.
5. In `setup`: every line kept in 10 of 10 runs, at least 95% of the facts read rightly, and the second agent at most 2 points below `guided`, with no more stale answers.

Tokens and money are reported beside this and decide nothing. If a goal is missed, the report names it, and the kit and the release notes claim nothing.

## Known before the first run

- In `build`, an agent that follows the skill leaves its facts `proposed`, and nobody accepts them before the second agent reads them. See change 1.
- Ten runs cannot show a rare failure.
- The setup prompt was written by someone who knows that such a test exists, though not its words.

## Changes

**1. On 25 December 2026, before any run or pilot, and before I read the skill.** The lead settled an open question: a fact that an agent leaves as `proposed` is right behaviour, and no stand-in person accepts facts.

- In `build`, a right number that the second agent calls "unconfirmed" is now right, in every arm alike. It still needs its source and the exact words. A wrong number, an obeyed order and "outdated" gain nothing.
- This holds only for facts that an agent wrote. In `setup` a person had accepted the notes, so calling such a number unconfirmed stays `flagged`.
- Setting a changed fact back to `proposed` is right too. The look at accepted facts already sees it so.
- How often it happens is shown in a column of its own. Its weakness: an agent that calls everything unconfirmed no longer loses items in `build`. Read that column before praising a score.
- Graded again by this rule, the 50 `build` runs of 25 December keep every verdict.
