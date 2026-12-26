# Design

## Context

The contract reads as of a commit and has no dates; `knowledge/Architecture.md` lists that as a gap. Files in Git already have a date for each commit. Other stores must offer the same, or past views would work on some stores and not on others.

## Goals / Non-Goals

**Goals:** one meaning of the past over every store; no fact shown early; a test that can be run again with the same result.

**Non-Goals:** speed on long histories. "Public by" reads every version it might need. Measure it on the first real vault before making it cleverer.

## Contract

The names below are the plan. Once built, `crates/contract` is their home.

| Shape | Change |
| --- | --- |
| `Timestamp` | New: a moment in UTC, in milliseconds |
| `Fact` | Gains `valid` (a start and an end, each optional) and `public_at`, optional |
| `Record` | Gains `recorded_at` |
| `At` | New: `Latest`, `Commit` or `Time`. Replaces the optional commit in reads and lists |
| `Store::history` | New call: every version of each key, up to an `At` |

"As of" needs no rule of its own: it is a read with `At::Time`. "Public by" is one pure function in the core, `public_by(history, date)`, which returns records. `stale` then works on that result unchanged, so a past view never learns of a later change.

## Decisions

- **The store stamps the recorded date from a clock it is opened with.** Rejected: passing the date with each commit, which would let an agent backdate its own work. Tests open the store with a clock they control. A Git store will use the commit's date.
- **If the clock goes back, the last commit's date is used again.** Rejected: refusing the commit, which would stop all writing because one computer's clock is wrong. Repeating the date can only make a fact appear later, never earlier.
- **Two views, asked for by name.** Rejected: one strict view that needs both dates to have passed. It would hide old public documents that were collected later, which is the usual case when testing a strategy.
- **A fourth store call, `history`.** Rejected: walking back one commit at a time with the existing calls, which needs a round trip for every version. Also rejected: putting the "public by" rule inside each store, which would mean writing the hardest rule once per store. This replaces [[D-every-store-is-equal]] with [[D-one-store-contract]]. Reverse it if a store that people need cannot list versions.
- **The newest version that qualifies is shown.** Rejected: the version with the latest public date. When we fix our own wrong date, that would bring the wrong version back. The cost is that old editions of a number must be recorded in the order they were published.
- **A missing source hides the fact.** Rejected: showing it with a warning, because an agent in a test may not read warnings.

## Running a test again

A "public by" view can change later: record an old document today, and it joins the view of its public date. To repeat a test exactly, note the commit it used and read the history as of that commit. An "as of" view changes only if it is asked for the present moment or later.

## Rule for days

The contract holds moments. When the command line turns a day into a moment, it must use the **end** of that day, for the date of a view and for a public date alike. A report published "on 24 December" then appears in the view of 24 December and never in one of that morning.

## Risks / Trade-offs

- [An author gives a public date that is too early, and the fact leaks] → the core cannot know. Our own analysis is protected by its recorded date. Quoted facts wait for evidence, when a check can compare the date with the source.
- [A clock far in the future makes every later commit look late] → facts go missing from past views but none leak. The command line's `check` should report it.
- [Someone rewrites a vault's Git history, and the recorded dates change] → for the vault store's change.
- [Reading all versions is slow for a fact updated every minute] → measure before 0.2.

## Open Questions

- Which time zone ends a day? The command line's change decides. Nothing here depends on it.
