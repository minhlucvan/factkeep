# Verification

Part 1 (speed) and part 3 up to 3.4 (the harness). Parts 2 and 4, and 3.5 and 3.6, are not begun. The program under test is a release build of commit `1c6f9e1`.

## Red

`python3 evals/speed/selftest.py`, before there was a `speed.py`:

```text
FAIL  the rule of the comparison: No module named 'speed'
FAIL  a result that Git ignores is refused
FAIL  the usual place for results is kept by Git
FAIL  a sound server is measured
FAIL  30% slower is found
FAIL  and faster the other way round
FAIL  two equal servers: 0 of 20 comparisons say that no table differs
7 problems
```

`python3 evals/swarm/secondtest.py`, with the new fault `giveback` and a session that leaves a file for others to find:

```text
ok    the verdict has the right words for seven made-up results
FAIL  server, sound work: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 20 s, and a session met the f
FAIL  folder, sound work: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 25 s, and a session met the f
FAIL  folder, fault `giveback`: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 26 s, and a session met
FAIL  server, fault `giveback`: {"counts": 12, "rows": 12, "total": 1, "again": 0, "chain": 0, "summary": 0} of 55, bad 6, killed 0, answered [], 240 s, and a session met
4 problems
```

The first runs of the finished `thirdtest.py` were red too, and each time for a real fault:

- **A clone broke** when another session pushed at the same time: `git clone: failed to copy file`. A plain local clone copies files. This could also have hit the first two tests, but none of their 64 raw files shows such a session. Now it clones with `--no-local`.
- **Two equal arms gave the words "did better",** because "did not show that the server does better" holds the same words.
- **The fake worker** asked `factkeep get catalog/` for 2,000 documents. The command shows at most 50 of a folder, and names `find --scope`. The worker does that now.
- A fault that was not switched on was noticed (`moved` is missing in this list):

```text
FAIL  server, fault `each`: 28 of 80, short in ['approved', 'between', 'long', 'old', 'phrase', 'words'], 45 bad, 7 missing, 25 s
FAIL  folder, fault `each`: 28 of 80, short in ['approved', 'between', 'long', 'old', 'phrase', 'words'], 45 bad, 7 missing, 71 s
```

## Green

`python3 evals/speed/selftest.py`:

```text
ok    noise of 8%: 3 of 25,000 equal numbers are called different
ok    noise of 8%: a number that is 50% slower is found in 996 of 1,000
ok    a difference below 2 ms is not named
ok    a result that Git ignores is refused: Git would ignore this result, and then only this computer has it: use another place, or change .gitignore
ok    the usual place for results is kept by Git
ok    a table that takes 30 ms is measured as 32.5 ms
ok    all news arrived: 100 of 100
ok    the app is a page, a script and a style
ok    a sound server has no slow table
ok    the first list is found as the cause: {'all_at_once': 20, 'one_first': 0, 'one_first_and_saves': 0} slow tables
ok    lost news is seen: 90 of 100
ok    a measuring program that is late itself is named: own lateness 62.2 ms, and 2.1 ms without the fault
ok    30% slower is found: {'slower'}
ok    and faster the other way round: {'faster'}
ok    two equal servers: 20 of 20 comparisons say that no table differs
```

`python3 evals/swarm/secondtest.py`. After the first full run `giveback` was still red on the server: the task is `open` with three claims, and not `waiting`. With that repaired:

```text
ok    the verdict has the right words for seven made-up results
ok    server, sound work: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 21 s
ok    server, fault `wrong`: {"counts": 0, "rows": 0, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 32, killed 0, answered [], 25 s
ok    folder, fault `wrong`: {"counts": 0, "rows": 0, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 32, killed 0, answered [], 52 s
ok    folder, sound work: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 52 s
ok    server, fault `row`: {"counts": 16, "rows": 0, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 16, killed 0, answered [], 28 s
ok    server, fault `total`: {"counts": 16, "rows": 16, "total": 0, "again": 4, "chain": 14, "summary": 4} of 55, bad 1, killed 0, answered [], 24 s
ok    folder, fault `row`: {"counts": 16, "rows": 0, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 16, killed 0, answered [], 56 s
ok    folder, fault `total`: {"counts": 16, "rows": 16, "total": 0, "again": 4, "chain": 14, "summary": 4} of 55, bad 1, killed 0, answered [], 51 s
ok    server, fault `stale`: {"counts": 10, "rows": 10, "total": 1, "again": 0, "chain": 14, "summary": 4} of 55, bad 16, killed 0, answered [], 25 s
ok    folder, fault `stale`: {"counts": 11, "rows": 11, "total": 1, "again": 0, "chain": 14, "summary": 4} of 55, bad 14, killed 0, answered [], 44 s
ok    server, fault `place`: {"counts": 16, "rows": 16, "total": 1, "again": 0, "chain": 14, "summary": 4} of 55, bad 4, killed 0, answered [], 21 s
ok    folder, fault `place`: {"counts": 16, "rows": 16, "total": 1, "again": 0, "chain": 14, "summary": 4} of 55, bad 4, killed 0, answered [], 34 s
ok    server, fault `lost`: {"counts": 16, "rows": 3, "total": 1, "again": 4, "chain": 14, "summary": 1} of 55, bad 16, killed 0, answered [], 36 s
ok    folder, fault `lost`: {"counts": 16, "rows": 4, "total": 1, "again": 4, "chain": 14, "summary": 2} of 55, bad 14, killed 1, answered [], 64 s
ok    folder, fault `giveback`: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 36 s
ok    folder, fault `leave`: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered [], 54 s
ok    server, fault `leave`: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered ['east-1'], 224 s
ok    server, fault `giveback`: {"counts": 16, "rows": 16, "total": 1, "again": 4, "chain": 14, "summary": 4} of 55, bad 0, killed 0, answered ['east-1'], 22 s
```

`python3 evals/swarm/thirdtest.py`. The fault `each` switches on seven faults that touch one kind of work each:

```text
ok    the purse, the words of the verdict and the seeds
ok    server, sound work: 80 of 80, short in nothing, 0 bad, 0 missing, 23 s
ok    server, fault `wrong`: 50 of 80, short in ['approved', 'between', 'old', 'phrase', 'question', 'words'], 30 bad, 0 missing, 28 s
ok    folder, sound work: 80 of 80, short in nothing, 0 bad, 0 missing, 75 s
ok    server, fault `unmarked`: 20 of 80, short in ['approved', 'between', 'moved', 'old', 'phrase', 'question', 'words'], 0 bad, 60 missing, 32 s
ok    folder, fault `wrong`: 50 of 80, short in ['approved', 'between', 'old', 'phrase', 'question', 'words'], 30 bad, 0 missing, 95 s
ok    folder, fault `unmarked`: 20 of 80, short in ['approved', 'between', 'moved', 'old', 'phrase', 'question', 'words'], 0 bad, 60 missing, 77 s
ok    server, fault `place`: 20 of 80, short in ['approved', 'between', 'moved', 'old', 'phrase', 'question', 'words'], 0 bad, 60 missing, 26 s
ok    the money ends: STOP: 2901-folder: it was stopped: one more session could pass the limit of the money. Spent 0.30 of 0.6
ok    folder, fault `place`: 20 of 80, short in ['approved', 'between', 'moved', 'old', 'phrase', 'question', 'words'], 0 bad, 60 missing, 77 s
ok    the account refuses: STOP: 2901-folder: it was stopped: the account refused writer-11. Spent 0.12 of 15
ok    server, fault `oldname`: 75 of 80, short in ['moved'], 5 bad, 0 missing, 29 s
ok    server, fault `each`: 23 of 80, short in ['approved', 'between', 'long', 'moved', 'old', 'phrase', 'words'], 50 bad, 7 missing, 30 s
ok    folder, fault `each`: 23 of 80, short in ['approved', 'between', 'long', 'moved', 'old', 'phrase', 'words'], 50 bad, 7 missing, 77 s
ok    folder, fault `oldname`: 75 of 80, short in ['moved'], 5 bad, 0 missing, 79 s
```

`selftest.py` and `gradertest.py` of `evals/swarm` are green as before.

## The mark `disturbed`, tried twice and taken away

Red, with the old rule, three times while other sessions were building. It missed two working programs twice, and never noticed the builds:

```text
ok    our own load gives no mark, in try 1: ? cores of others
FAIL  two other programs that work for a moment give a mark: ? cores of others
ok    our own load gives no mark, in try 1: ? cores of others
ok    two other programs that work for a moment give a mark: ? cores of others
ok    our own load gives no mark, in try 1: ? cores of others
FAIL  two other programs that work for a moment give a mark: ? cores of others
```

With the new rule, while others were building with 3 to 8 cores. All three times the mark is right, and so the first test cannot be shown on such a computer:

```text
FAIL  our own load gives no mark, in try 5: 4.84 cores of others. Is the computer busy? Then this cannot be shown
ok    two other programs that work for a moment give a mark: 5.19 cores of others
FAIL  our own load gives no mark, in try 5: 2.64 cores of others. Is the computer busy? Then this cannot be shown
ok    two other programs that work for a moment give a mark: 6.45 cores of others
FAIL  our own load gives no mark, in try 5: 7.74 cores of others. Is the computer busy? Then this cannot be shown
ok    two other programs that work for a moment give a mark: 7.95 cores of others
```

On a quiet computer (load 2.4, no builds) the first test was still red:

```text
FAIL  our own load gives no mark, in try 5: 1.01 cores of others. Is the computer busy? Then this cannot be shown
ok    two other programs that work for a moment give a mark: 1.74 cores of others
```

**So this mark is not good enough to judge with.** What was missing is the same count on the computer at rest, just before each part.

**Since then no mark is given at all.** The count at rest is taken just before each part, and both counts are shown. The self-test proves the counting, also on a full computer, and tries a rule that nothing uses yet:

```text
ok    a program that we start counts as ours: 0.91 cores, and it says 0.92
ok    three programs that are not ours count as others: 9.24 cores, and they say 2.22. Ours: 0.0
OPEN  the rule for a busy computer: only our own load: 7.73 cores of others at rest, 8.92 during it. With three other programs: 9.24 cores of others at rest, 6.07 during it. It is not used
```

## The part `agents`

Red: `FAIL  a sound server is measured: no such part: agents. There are pages, crowd, first, history, app`. Green:

```text
ok    a person with a place of their own does not wait for the agents: (0.7, 14.5, 249)
ok    a person who waits behind the agents is seen: 350.4 ms
```

## What is not proven

- **`crowd` and `first` have no starting numbers.** The old rule marked them on a quiet computer. They wait for the next quiet time. The others are in `evals/speed/README.md`.
- One try on the real program, on a busy computer, took 50 seconds for the short run. The limit is 90.
- That a real session keeps to its own temporary folder is only proven with a fake one. The paid trial begins with one tiny session that checks it.
- The self-test of the third test takes two to three minutes, because each run starts about 45 sessions. Faults can be run one by one.
