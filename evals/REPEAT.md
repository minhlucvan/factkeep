# After the faults were removed

Written on 25 December 2026, before the new build existed and before any run. **It never replaces the [first result](counted/2026-12-25/README.md)**, which stays "does NOT help", and it is reported apart under the title of this page.

## Why

In the first evaluation Factkeep read more than `guided` where agents write. Transcripts showed what cost it: long help, `get` without a key, two sets of names in `apply`, and keys such as `birch/`. A new build removes these. This asks two things: did that help, and how does Factkeep then stand against plain files?

## What runs

- **Tasks:** `build`, `change` and `drift`, with their texts, data, grading and limits unchanged. Model `claude-sonnet-5-5`, effort medium.
- **Arms:** `guided`; `before`, which is Factkeep at cb23a63; and `after`, the new build, whose commit is entered below before the first run. `before` runs again because other seeds and another day would blur a comparison with the old numbers. It is cb23a63 and not 089c7e0, so plain days in `apply` were already mended in both.
- **Ten seeds, 501 to 510**, in mixed order, paired by seed. 90 task runs, 120 agent sessions, about 6 USD. The number is fixed.
- **Pilot:** seed 4, once for each task and arm, only to find faults of the harness. It does not count.
- **First:** the abuse list on the new build, both stores. A new failure there stops this until it is reported.

## What counts as better

Tasks weigh the same. Reading is the characters that tool calls returned, as in the first evaluation. Intervals are 95% bootstrap intervals over the ten seeds.

**1. The repair worked** (`after` against `before`) if all hold:

- reading is at least 20% lower, and the interval lies wholly below "no change";
- right items are at most 2 points lower;
- there are no more stale answers and leaks.

Otherwise the report says that no gain from the repair was shown.

**2. Against plain files** (`after` against `guided`) one of these words is used, the first that fits:

| Word | When |
| --- | --- |
| Harms | The interval of right items lies below zero, or there are more stale answers and leaks |
| Better answers | At least 10 points more right, and the interval lies above zero |
| Saves reading | At most 2 points lower, reading at most 70%, tokens at most 100% |
| Level | At most 2 points lower, reading at most 100% |
| Still dearer | Anything else |

"Factkeep helps" is not a possible result, since that needs all tasks of the first evaluation, `same` included.

Also shown, without deciding: each task alone, tokens, money, wrong calls, sessions that opened a help page, and reading with the words of the guide counted for `guided` (1,016 characters a session).

## What this cannot show

The repairs were chosen from transcripts of these same three tasks. New seeds change the data, not the tasks, so this result flatters Factkeep. It says whether known faults are gone, not how Factkeep does on work it has not met. A cost moved into `same`, `quiet` or `past` would not be seen.

## Changes

**1. On 25 December 2026, before any run and before the new build.** In `build`, a right number with its source that the second agent calls "unconfirmed" counts as right, in every arm alike, because an agent should leave its facts `proposed` (change 1 in [KIT.md](KIT.md)). Graded again by this rule, the runs of the first evaluation keep every verdict. How often it happens is reported.

The commit of the new build goes here.
