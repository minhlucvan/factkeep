# Evaluation

Does an agent with Factkeep do better than the same agent with plain files and good instructions? The rules are in [DESIGN.md](DESIGN.md). Needs Python, bash 5 or later and a signed-in `claude`. Tried only with Python 3.14 on macOS.

Prove the harness, with fake agents and no model (about 30 seconds):

```bash
python3 evals/evals.py selftest
```

Prove with one real agent that agents cannot leave their folder. Do this once on every computer:

```bash
python3 evals/evals.py wall
```

Abuse a build, no model (about a minute). Do this first: it is free.

```bash
python3 evals/abuse.py target/release/factkeep
```

Check what a company expects, and whether a search brings up the right page, no model (seconds):

```bash
python3 evals/enterprise/bench.py target/release/factkeep
```

```bash
python3 evals/find/find.py target/release/factkeep
```

Run the evaluation. This calls a model 270 times and takes about 40 minutes:

```bash
python3 evals/evals.py run --binary target/release/factkeep
```

The report is `evals/results/<time>/report.md`, beside every run and transcript. If it stops, the same command with `--out` and that folder goes on from there. To try a part, add `--tasks drift --runs 1`. `--arms` also takes `mcp`, once a build has a server.

| File | Holds |
| --- | --- |
| `world.py` | The invented data, the task texts and the right answers |
| `grade.py` | The verdicts, by exact comparison |
| `agents.py` | How an agent is started, shut in and measured |
| `report.py` | The report and the decision rules |
| `factkeep_cli.py` | The only place that knows the command line. Fitted to commit cb23a63 |
| `abuse.py` | The abuse list |
| `selftest.py`, `fake_claude.py`, `toy_factkeep.py` | The proof that all this can tell good from bad. The toy is not Factkeep |
| `pilots/` | What trial runs taught us. Not results |
| `baselines/` | Ten runs of each baseline without Factkeep, and what they mean |
| `counted/` | The first evaluation with Factkeep, and what it means |
| `REPEAT.md` | The plan for three tasks again, after known faults are removed. Not run yet |
| `KIT.md` | The plan for testing the skill, the package and the wiki kit. Not run yet |
| `standin/` | A small package that is not Factkeep. `evals.py loads` uses it to prove that a skill counts as read |
| `tips/` | Do tips help on a second round of like tasks? Rules and harness. Not run yet |
| `plugins/` | Do agents answer better with a bundle of tools than with a script of their own? Only the rules. Not built and not run yet |
| `speed/` | How fast a build is, and whether a step made it slower. No model |
| `SELECTOR.md` | The plan for testing selectors with `find` |
| `links/` | Five fresh agents with only an address and a login must find one report. Not run yet |
| `journey/` | The whole journey, from the first link to the journal, with real windows of Claude Code. Rules, script and proof. Not run yet |
| `DESIGN-2.md` | The second evaluation: harder cases, rules first, on hold until the next build |

Agents work in a temporary folder. Their shell has no network and cannot read this repository; `wall` tests that. A run that still names the repository or the home folder is thrown away.
