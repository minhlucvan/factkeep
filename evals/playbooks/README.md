# Do playbooks help?

An agent does a first round of tasks and writes down what it learned. Does it do better on a second round of like tasks when that comes back to it? The rules, written before any run, are in [RULES.md](RULES.md). **No agent with a model has run it yet.**

| File | Does |
| --- | --- |
| `second_round.py` | Runs all three arms of a seed, shows them, and works out the words of the verdict |
| `fake_clerk.py` | Plays the agent without a model, with faults that can be switched on |
| `roundtest.py` | Proves the harness with it: right numbers worked out by hand, made-up results, and planted faults |

It needs Python 3.11 or later. This calls no model and takes about three minutes:

```bash
FACTKEEP_BIN=target/debug/factkeep python3 evals/playbooks/roundtest.py
```

A run with a model costs money, needs a signed-in `claude`, and must be the only measurement on the computer:

```bash
FACTKEEP_BIN=target/release/factkeep python3 evals/playbooks/second_round.py run --seed 2000 --model claude-haiku-5-5 --out trial
```

`report` shows runs, and `verdict` gives the words. Both take the folders of the runs. Each folder holds every transcript, playbook and page of notes.
