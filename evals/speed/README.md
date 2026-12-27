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
| `history` | Opening a page with many versions |
| `app` | The files that the first page needs, without a browser. No browser draws anything here |

## How to read it

- **A part is `disturbed`** if the same small work, the ruler, took more than 25% longer at its start than at its end, or the other way round. Such numbers are shown, and prove little.
- **"about this program"** means that our own lateness was more than 5 ms and more than a tenth of that number. Then the number says nothing about the server.
- The slowest hundredth is kept in the file only where there are 100 values, and is never compared.
- A save that is refused, or news that does not arrive, is shown under the numbers.

## Files

`routes.py` alone knows the addresses of the server. `results/` holds each result as one file, without the name of the computer or a path. The command refuses a place that Git ignores.

## Results

There are none yet. The first ones wait for a quiet computer. **They will replace the rough numbers in the architecture proposal,** which came from two scripts with these faults: one process played all 1,000 watchers, a late save delayed the next one, and 20 people asked at once for a list that nobody had opened yet.
