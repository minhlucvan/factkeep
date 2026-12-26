# Verification

## Red

```text
an_open_store_does_not_read_old_commits_again: "the commit may have been made, but reading it failed:
  `git log` failed: fatal: unable to read tree"
```

The test takes the folder of the first commit out of Git after the store has read it. `an_open_store_agrees_with_a_fresh_one` holds what must not change, so it passes with the old code too.

## Times

Milliseconds for one small commit on a history that Git made, with other programs running. Before is the [trial](../copy-to-edge-stores/verification.md), and each has two runs:

| History | Before | After |
| --- | --- | --- |
| 100 | 70, 64 | 62, 110 |
| 1,000 | 88, 104 | 86, 228 |
| 3,000 | 124, 158 | 121, 261 |
| 10,000 | 331, 313 | 154, 130 |

The load of the computer was between 13 and 14 in the runs after the change, and 4 to 5 before, so the second column is on the high side.

The whole replay of the trial, once:

| Commits | Seconds in all | ms for each commit since the line above |
| --- | --- | --- |
| 100 | 19 | 190 |
| 1,000 | 309 | 323 |
| 2,000 | 520 | 210 |
| 4,000 | 843 | 162 |
| 6,000 | 1,192 | 175 |
| 8,000 | 1,411 | 110 |
| 10,000 | 1,608 | 98 |

Before, 3,323 commits took 1,200 seconds and each new one took longer. Now it does not get slower. The first 1,000 are slow because our own builds and tests ran beside them. All 15,747 versions and 123 past views agree with the ledger.

## Broken on purpose

A test failed for each:

- it reads everything each time
- any commit that Git can name counts as going on
- it does not look at the main line at all
- it goes on although the settings changed. This was missed at first, because no old note got another meaning. The test has such a page now
- the numbers of commits begin again

## Not run

- Linux and Windows.
- A quiet computer for the times.

## Green

`cargo xtask verify` with both changes: 1183 passed, 0 failed, 143 ignored
Totals: 32 passed, 0 failed (32 items), `verify passed`.
