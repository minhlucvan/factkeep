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

Both programs run in turns, five pairs for each part. That takes 5 to 15 minutes. The words are fixed:

- **"slower" or "faster"** needs a difference of at least 10% and of 2 (ms, MB or KB), in the same direction in all five pairs, and the same again in five new pairs.
- **"no difference shown"** is everything else. `could see` says how large a difference had to be to show in these pairs.
- **"disturbed"** means that the computer was too busy, and that nothing is said.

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

- **A part is `disturbed`** if programs that are not ours used more than three quarters of one core on average while it ran. Such numbers are shown, and prove little. The `rulers` in a file are the same small work before and after. They judge nothing.
- **"about this program"** means that our own lateness was more than 5 ms and more than a tenth of that number. Then the number says nothing about the server.
- The slowest hundredth is kept in the file only where there are 100 values, and is never compared.
- A save that is refused, or news that does not arrive, is shown under the numbers.

## Files

`routes.py` alone knows the addresses of the server. `results/` holds each result as one file, without the name of the computer or a path. The command refuses a place that Git ignores.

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

**The rough numbers in the architecture proposal are replaced** where a number stands here. Those for many people are not replaced yet, and should not be used either. They came from two scripts with these faults: one process played all 1,000 watchers, a late save delayed the next one, and 20 people asked at once for a list that nobody had opened yet.
