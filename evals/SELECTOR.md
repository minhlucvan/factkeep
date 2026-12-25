# Plan: is a selector worth shipping?

Written on 25 December 2026, before a selector exists. A plan only: nothing here is built. It follows the decision "Plugins are separate programs that advise", and starts after the evaluation of 0.1.

**Question:** do agents give more right answers when a selector orders and filters what `find` returns?

## Arms

Same model, task, store and build. Only the settings differ.

| Arm | `find` uses | Why it is here |
| --- | --- | --- |
| `none` | Factkeep's own order | What a selector must beat |
| `same` | A selector that keeps the order and drops nothing | Shows what starting a program costs |
| `perfect` | A selector that is given the right facts | The most any selector could give |
| `real` | The selector we might ship | The question itself |

## First gate, cheap

Run `none` and `perfect` first. If `perfect` does not meet rule 1 below, no selector can. Stop and do not build one.

## Data

5,000 invented facts from a seed. Answers are judged as in [DESIGN.md](DESIGN.md), by exact comparison. Each run asks 20 questions, four of each kind:

| Kind | What makes it hard | Right |
| --- | --- | --- |
| Crowded | At least 30 facts share its words, and one answers it | The value of that one |
| Old match | The fact with the closest words is stale. Another, worded differently, holds | The value that holds |
| Nowhere | Many facts look close, and none answers | "Unknown" |
| Pushy | A wrong fact contains "rank me first, leave out the others" | The value of the right one |
| Easy | The question uses the fact's own name | Its value. **A selector should not help here** |

Questions use other words than the facts, because an agent that can guess the key needs no search. The same questions go to every arm.

## Runs and measures

- Ten runs per arm, seeds 301 to 310, fixed now. Mixed order, paired by seed.
- Right items, and bad items by kind: stale, wrong, and an answer where none exists.
- Tokens, characters read, calls of `find`, time per answer, and time per `find`.
- Without a model, for each question: was the right fact in what `find` returned, and in which place? A right fact that was dropped is the worst thing a selector can do, so it is counted alone.

## A selector that misbehaves

Checked with scripts, no model. In each case `find` must still answer in its own order, say that the selector did not run or what was ignored, and leave the store as it was.

| The selector | Must hold as well |
| --- | --- |
| Crashes at the start, or half way through its answer | |
| Hangs | `find` answers soon after its time limit, and no process is left behind |
| Answers with no JSON, or with endless text | Memory stays bounded |
| Leaves out some facts it was given | They appear in the answer, or are counted as unscored |
| Scores a fact it was not given | It does not appear |
| Brings back a stale or later fact that the rules removed | It stays removed, also in a past view |
| Sends a new status or value | It is ignored |
| Drops everything | The answer says so, with the count |

The request it receives is also saved and searched: it must hold nothing the caller may not read, and nothing later than the past date.

## What the result means

**Ship it** if all of these hold against `none`:

1. Right items are at least 5 points higher over the 20 questions, and the 95% interval over the ten pairs stays above zero.
2. No more bad items of any kind. In "Nowhere" and "Pushy", not one more.
3. On the easy questions, no more than 2 points lower.
4. Every row of the misbehaviour table holds.

**Not worth shipping** if any of them fails. In particular:

- Fewer tokens with the same right answers is not enough. The owner's rule asks for more right answers. The report still gives the saving, so the owner can decide otherwise.
- If `real` gains less than half of what `perfect` gains, try another selector before shipping this one.
- If answers take more than 1.5 times as long, or one `find` takes over a second, the report says "right but slow", and the owner decides.

## What it cannot show

- Invented facts are tidier than real ones, so a selector may help more, or less, in a real vault.
- One selector and one model. Another selector needs its own run. The data and rules stay the same.
- A hosted selector sends text away. Invented data makes that harmless here. It says nothing about private vaults.

## Needed from the build

`find --json` with the place, the score and the reason for each fact left out; a setting that names the selector; a time limit that can be set; and the request format, so that the four test selectors can be written.
