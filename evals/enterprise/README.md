# What a company expects

Checks a built `factkeep` from outside for what companies ask of a knowledge base: data model, transparency, workflow, security and recovery. The marks stand in [RULES.md](RULES.md), written before the first run. No model, no network, about two seconds.

```bash
python3 evals/enterprise/bench.py target/release/factkeep
```

Prove first that each check can fail. It plants a fault for each:

```bash
python3 evals/enterprise/selftest.py target/release/factkeep
```

Speed is measured by [evals/speed](../speed/README.md) and finding by [evals/find](../find/README.md).
