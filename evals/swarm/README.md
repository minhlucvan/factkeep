# A swarm of agents on one server

Does the team server keep its promises, and does it help? The rules, written before any run, are in [RULES.md](RULES.md).

**Know this first:** the test with models can hardly show that the server gives more right answers. In trials the shared Git folder already had all of them right. It can show a loss, and what each way costs.

| File | Does |
| --- | --- |
| `swarm.py` | Many client processes, kills, restarts, conflicts. No model |
| `check.py` | Reads the store file and judges the whole history, with code of its own |
| `bench.py` | 100,000 finished tasks and 1,000 instances that wait |
| `rights.py` | The attack on rights |
| `team.py` | Ten instances with a real model, on a shared Git folder or on the server |
| `api.py` | The only place that knows the server's routes and files |
| `RULES-2.md`, `second.py`, `folder-guide-2.md` | The second test with a real model: the command line, lists that change, a table that many write |
| `gradertest.py`, `secondtest.py`, `fake_second.py` | They prove the grader and the second test. `secondtest.py` needs `FACTKEEP_BIN` |
| `RESULTS.md`, `RESULTS-2.md`, `results` | What came out of the first and the second test. The server lost both |
| `third.py`, `purse.py` | The third test with a real model: eight kinds of work, and a hard stop for the money. **Not run. It waits for its rules, its guide and the owner's yes** |
| `thirdtest.py`, `fake_third.py` | They prove the third test without a model. `thirdtest.py` needs `FACTKEEP_BIN`, and takes two to three minutes |
| `aftersecond.py` | Where the lost items of the second test come from |
| `standin.py`, `fake_agent.py`, `selftest.py` | A small server and a worker of our own, with faults that can be switched on. They prove the harness and say nothing about Factkeep |

```bash
python3 evals/swarm/selftest.py
```

It needs Python 3.11 or later and nothing else, and takes about two minutes. Then the real server:

```bash
FACTKEEP_BIN=target/release/factkeep python3 evals/swarm/swarm.py --seed 1
```

`bench.py` and `rights.py` start in the same way.
