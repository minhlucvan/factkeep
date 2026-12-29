# An admin that keeps your space in order

An agent that looks through your space each morning, tells you in one page what needs care, and hands in small repairs. You say yes or no to each. It learns from both.

## Who it is for

A team whose space grows faster than anybody tidies it: two pages for one thing, numbers that disagree, links that lead nowhere, rules that nobody checks.

## When not to use it

- **The pages must not leave your computer.** What it reads goes to its model: read [the guide of dsh](../dsh/README.md) first.
- **Nobody has ten minutes for it.** Without a yes or a no, its repairs pile up and it learns nothing.

## What is in it

| | |
| --- | --- |
| `admin/` | The agent: its handbook, and the skills `look`, `mend` and `learn` |
| `admin/skills/look/look.mjs` | Looks through the whole space. It is a script: it asks no model, costs nothing and changes nothing |
| `care/` | A bundle with the tool `round`, which asks admin each morning at 06:00 UTC |

## Start

Set up `dsh` for `agents/admin` as [its guide](../dsh/README.md) says, with `takes = "every task for it"`. Then hand both folders in, and say yes to them:

```sh
factkeep artifact put agents/admin admin
factkeep artifact put plugins/care care
factkeep approve agents/admin --saw 1
factkeep approve plugins/care --saw 1
factkeep runner allow plugins/care --saw 1
```

A space can have an admin already. Then the first line needs `--saw` with the version of its handbook, and yours replaces that one.

Ask for a round now, and do not wait for the morning:

```sh
factkeep query plugins/care/round "What needs care?"
```

## How it learns

It forgets everything when a session ends. What stays are pages that you can read and change, and each counts only after your yes:

- **`care/known`:** what may stay as it is. The script does not name it again.
- **`care/checks`:** rules of your handbook that the script can hold, such as "nothing below 70 is for sale". Once there, a rule is checked in every round and costs nothing.
- **Tips:** what worked, and what you refused and why. They come back with the tasks that they fit.
- **Its own skills:** it suggests other words for a step that failed twice.
