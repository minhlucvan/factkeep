# Evaluation

Does an agent with Factkeep do better than the same agent with plain files and good instructions? The rules are in [DESIGN.md](DESIGN.md). Needs Python and a signed-in `claude`. Tried only with Python 3.14 on macOS.

Prove the harness, with fake agents and no model (about 30 seconds):

```bash
python3 evals/evals.py selftest
```

Abuse a build, no model (about 30 seconds). Do this first: it is free.

```bash
python3 evals/abuse.py target/release/factkeep
```

Run the evaluation. This calls a model 120 times:

```bash
python3 evals/evals.py run --binary target/release/factkeep
```

The report is `evals/results/<time>/report.md`, beside every run and transcript. If it stops, the same command with `--out` and that folder goes on from there. To try a part, add `--tasks drift --runs 1`. `--arms` also takes `mcp`.

| File | Holds |
| --- | --- |
| `world.py` | The invented data, the task texts and the right answers |
| `grade.py` | The verdicts, by exact comparison |
| `agents.py` | How an agent is started, shut in and measured |
| `report.py` | The report and the decision rules |
| `factkeep_cli.py` | The only place that knows the command line. **Its options are guesses until a build exists** |
| `abuse.py` | The abuse list |
| `selftest.py`, `fake_claude.py`, `toy_factkeep.py` | The proof that all this can tell good from bad. The toy is not Factkeep |
| `pilots/` | What trial runs taught us. Not results |

Agents work in a temporary folder. Their shell is told to run without network and without reading this repository. No run has tested that wall, so every tool call is also searched, and a run that names the repository or the home folder is thrown away.
