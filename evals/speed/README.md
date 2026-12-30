# How fast is a build?

One command with invented data, for anybody with Python 3.11 or later on macOS or Linux. It starts servers of its own in temporary folders, and stops only those. The plan is [measure-every-step](../../knowledge/changes/measure-every-step/design.md).

```bash
cargo build --release
```

```bash
python3 evals/speed/speed.py run --bin target/release/factkeep
```

That is three runs of about a minute each. Prove the command itself first, against a small server with known times (about a minute):

```bash
python3 evals/speed/selftest.py
```

The long one has up to 100,000 pages and 1,000 watchers. Start it by hand on a quiet computer:

```bash
python3 evals/speed/speed.py run --long --runs 1 --bin target/release/factkeep
```

## Compare a step with the one before

```bash
python3 evals/speed/speed.py compare --old OLD_PROGRAM --old-commit ID --new target/release/factkeep
```

Both programs run in turns, five pairs for each part. That takes 5 to 15 minutes, and a full computer makes the pairs differ more, so less is found. The words are fixed:

- **"slower" or "faster"** needs a difference of at least 10% and of 2 (ms, MB or KB), in the same direction in all five pairs, and the same again in five new pairs.
- **"no difference shown"** is everything else. `could see` says how large a difference had to be to show in these pairs.

Never compare numbers from two computers or two days. Build the old commit again.

## What it measures

| Part | What |
| --- | --- |
| `pages` | One person: start, first table and search, then table, search, open, save, a table right after a save, memory |
| `crowd` | Many watch, some save, and 20 look at the same table twice a second. News counts from the moment a save was due until a watcher has it |
| `first` | Why a few tables are slow: three ways that differ in one thing each |
| `agents` | 64 requests of four agents are always under way, twice as many as a space works on. One person opens and saves a page meanwhile |
| `history` | Opening a page with many versions |
| `app` | The files that the first page needs, without a browser. No browser draws anything here |

## How to read it

- **"others used"** is how many cores all programs that are not ours used: for a moment just before the part, when we do nothing, and during it. **Read it yourself: the command judges nothing with it.** Much before the part means a busy computer. Much more during it can be other programs, or work of the system for us. We cannot tell these apart yet. `selftest.py` tries a rule for it, and says `OPEN` as long as the rule does not hold.
- The `rulers` in a file are the same small work before and after. They judge nothing either. Files with `"format": 1` still have the old mark `disturbed`. It was wrong both ways, so do not read it as a finding.
- **"about this program"** means that our own lateness was more than 5 ms and more than a tenth of that number. Then the number says nothing about the server.
- The slowest hundredth is kept in the file only where there are 100 values, and is never compared.
- A save that is refused, or news that does not arrive, is shown under the numbers.

## Files

`cheap.py` says what one small request costs the server. `moved.py` asks what moves cost: two spaces with the same pages at the same addresses, and in one of them 1,000 came there by a move. `waits.py` shows where the time of a person goes among busy agents. `window.py` measures what a person waits for in Safari's engine, in Chrome and in the packed app for macOS, from the click until the page is there; its first lines say how to start it. `routes.py` alone knows the addresses of the server. `results/` holds each result as one file, without the name of the computer or a path. The command refuses a place that Git ignores.

## Results

**27 December 2026, the base `1c6f9e1`, three short runs.** The computer has 10 cores (arm64) and ran on mains power. Load 2.1 at the start and 2.4 at the end, falling from builds that had ended before. No `cargo` or `rustc` ran before, between or after the runs. The owner's own programs were open.

| One person | 1,000 pages | 5,000 pages |
| --- | --- | --- |
| First table after a start | 40 ms | 187 ms |
| Table | 0.8 ms | 2.1 ms |
| Search | 1.4 ms | 4.0 ms |
| Open | 0.6 ms | 1.5 ms |
| Save | 4.0 ms | 4.0 ms |
| Memory | 35 MB | 95 MB |

A page with 100 versions opens in 6.1 ms. The files of the first page are 367 KB and load in 5.4 ms.

These are good starting numbers, with one exception: **the start with 1,000 pages** went from 15.8 to 18.4 ms, which is more than our rule allows.

**The parts `crowd` and `first` have no starting numbers yet.** All three runs were marked `disturbed`: the ruler took about 28 to 31 ms before and 38 to 45 ms after. The computer was quiet, and it happened the same way each time. The ruler was a bad judge, and does not give the mark any more. The two files keep the mark that they got, and nobody should use these numbers. They are measured again at the next quiet time.

**`1c6f9e1` against `c0e629b`, in turns:** no difference shown in `pages`, `history` and `app`. `crowd` was `disturbed` in six of eight pairs, so nothing is said about many people at once. The files of the first page grew from 367 to 389 KB, which is 6% and below our limit of 10%.

### Later that day: a person among busy agents, `1c6f9e1` and `8251294`

No `cargo` or `rustc` ran, and the load was 2 to 3. **All parts have the mark `disturbed`, and we do not judge with it here:** its own test was red. Others used 0.6 to 4 cores, also in parts where we hardly work. We did not measure the computer at rest, so we cannot say how much of that is our own load. So the numbers stand beside their whole range, of all eight pairs.

| The middle, and from the lowest to the highest | `1c6f9e1` | `8251294` |
| --- | --- | --- |
| Open a page, 64 requests of agents under way | 312 ms (303 to 335) | 157 ms (153 to 159) |
| Save a page, the same | 114 ms (111 to 134) | 4.6 ms (3.8 to 5.1) |
| 100 watch: news | 11.9 ms (11.8 to 12.6) | 12.1 ms (11.6 to 13.0) |
| 100 watch: a table | 25.2 ms (24.0 to 26.1) | 24.8 ms (23.7 to 27.4) |

Opening and saving among agents got faster in all eight pairs. In `crowd`, `pages`, `history` and `app` nothing differs by our rule.

**Opening still takes about 80 times as long as without agents (2.0 ms).** `cheap.py` says what one small request costs the server. `waits.py` shows where the time goes, in `8251294`:

| Searches under way | 0 | 4 | 8 | 16 | 32 | 64 |
| --- | --- | --- | --- | --- | --- | --- |
| Open a page, ms | 2.0 | 17 | 65 | 114 | 172 | 167 |
| Save a page, ms | 4.0 | 4.3 | 5.0 | 4.5 | 5.4 | 5.7 |
| Searches a second | | 233 | 220 | 243 | 273 | 282 |
| Cores that the server uses | 0.5 | 1.2 | 1.1 | 1.2 | 1.2 | 1.2 |

More searches at once do not give more answers: they run one after the other, on about one core. A page waits for its turn twice. A sample of the program with 16 searches says the same: of the time to open a page, 95% is waiting for a lock, 59% in `listing::leads` and 36% in `editor::shown`. The searches wait in `listing::find`.

**The three runs on `1c6f9e1`** agree for `agents` (open 304 to 316 ms, save 111 to 122 ms). For `crowd` they do not (a table 10 to 24 ms), so they are no good starting numbers.

**Slow tables:** if 20 people ask at once for a list that nobody has opened yet, the slowest waits 244 to 259 ms. If one person opened it first, 92 to 114 ms, and saves change nothing about that. It was the same in the three runs before.

### What a cheap request costs, `/v1/me`

Measured on a busy computer, so only the shares count, and not the numbers themselves. Microseconds of the server's processor time, the lower quarter of ten rounds in turns:

| `1c6f9e1` | `8251294` | `87243a0` |
| --- | --- | --- |
| 116 | 119 | 123 |

**An earlier hint was wrong:** 26,600 answers a second before and 16,800 after. The start of the asking program was counted as time in which it asked, and that was measured only once. `8251294` costs about the same as `1c6f9e1`.

Then one program from `87243a0`, changed in a copy so that one part can be left out. 20 rounds in turns:

| Left out | Processor time |
| --- | --- |
| Nothing, the same program again | -1% |
| Handing over to another thread, three times for each request | **-29%** |
| The mark of the answer (`ETag`) | -5% |
| The number of the protocol | -3% |
| All other addresses of the table | -3% |

The last two are hardly more than the noise. In a round before with 8 turns, the places to work and the log were not clearly different either. **So only the change of threads is worth a look.** It is as old as `1c6f9e1`. Simply leaving it out is no repair, because then a slow disk holds up everybody.

**The rough numbers in the architecture proposal are replaced** where a number stands here. For many people, use only a comparison in turns. The rough ones should not be used. They came from two scripts with these faults: one process played all 1,000 watchers, a late save delayed the next one, and 20 people asked at once for a list that nobody had opened yet.
