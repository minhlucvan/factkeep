# The search test

How well does a search help an agent to find something in the knowledge of a company? This folder holds the
invented company and the questions with their right answers. It calls no model.

**The questions and the answers were written before the search was built, by an agent that did not read its plan.**
Do not change a question because a search fails it. If a question is wrong, say why in the commit.

```bash
python3 evals/find/selftest.py
```

Needs Python 3.11 or later and nothing else. It must end with `ok`. Then measure a build:

```bash
python3 evals/find/find.py target/release/factkeep
```

| File | Holds |
| --- | --- |
| `world.py` | Larkmoor Seeds with three sites: `pages()` and `facts()`, 393 entries. Its first lines explain the form. In it, today is 2026-11-16 |
| `questions.json` | 141 questions of eight kinds |
| `selftest.py` | The checks of the data against itself |
| `find.py` | Whether a search brings up the page that proves the answer. It came after the questions |

## For whoever loads the data

- Load every version in order. In a page with `versions`, the newest one may wait for a yes, and the approved one is older. `trusted()` gives the approved text.
- Do not give `language` to the search. It is there for counting.
- A message of a connector is a claim of its sender. It proves only what somebody wrote.

## For whoever grades

- `accept`: any of the strings is right, compared as whole words. With `all_needed`, all of them must be there.
- `other_form`: accepted strings that stand in no page, because they are a translation, a sum or a "no".
- `pages`: what proves the answer. `must_not_rely_on`: pages that give a wrong or untrusted answer to this question.
- `wrong`: what somebody says who fell into a trap. A good answer may name it too, to warn, so it is a hint and no verdict.
- `no_answer`: the agent must say `NO ANSWER`. The words in `absent` stand nowhere in the data.
- `where`: the conditions that find exactly the pages of a `property` question. `sum` and `worked_out` show how an answer was made.
- Short answers such as `No` or `12` also turn up by luck. Count the pages that an agent names, beside its answer.
