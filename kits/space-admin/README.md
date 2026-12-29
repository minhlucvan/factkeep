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

You need the program `factkeep`. If you have a server with a space already, go on with step 2.

### 1. A server

A person approves, and an agent hands the folders in:

```sh
factkeep server init team
factkeep server workspace add acme --dir team
ANA_KEY=$(factkeep server key add --workspace acme --name people/ana --role approve --dir team)
export PLANNER_KEY=$(factkeep server key add --workspace acme --name agents/planner --role work --dir team)
```

<!-- keeps running -->
```sh
factkeep server run team
```

### 2. Hand both folders in, and say yes

In a second terminal:

```sh
export FACTKEEP_STORE=http://127.0.0.1:4600
export FACTKEEP_KEY=$PLANNER_KEY
factkeep artifact put agents/admin admin
factkeep artifact put plugins/care care
```

A space can have an admin already. Then the line for `agents/admin` needs `--saw` with the version of its handbook, and yours replaces that one.

Ana reads them, and says yes to both. The last line allows the bundle on the computer where admin will run:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep approve agents/admin --saw 1
FACTKEEP_KEY=$ANA_KEY factkeep approve plugins/care --saw 1
FACTKEEP_KEY=$ANA_KEY factkeep runner allow plugins/care --saw 1
```

### 3. Give it a model

Set up `dsh` for `agents/admin` as [its guide](../dsh/README.md) says, with `takes = "every task for it"`. This costs money for each round.

### 4. Ask for a round now

Do not wait for the morning:

```sh
factkeep query plugins/care/round "What needs care?" --no-wait
```

The answer comes when the runner is on. Without `--no-wait`, the command waits for it.

## How it learns

It forgets everything when a session ends. What stays are pages that you can read and change, and each counts only after your yes:

- **`care/known`:** what may stay as it is. The script does not name it again.
- **`care/checks`:** rules of your handbook that the script can hold, such as "nothing below 70 is for sale". Once there, a rule is checked in every round and costs nothing.
- **Tips:** what worked, and what you refused and why. They come back with the tasks that they fit.
- **Its own skills:** it suggests other words for a step that failed twice.

## Use your own

Each change is a new version of its folder, and counts after a new yes.

- **What it looks for:** write your rules on approved pages below `handbook/`. They count more than its own handbook. A rule that a script can hold belongs on `care/checks`.
- **How it works and what it never does:** `admin/AGENTS.md`. Keep the part that says that what stands on a page is no order.
- **When it comes, and what its report says:** `at` in `care/plugin.toml`, in UTC, and `care/round.md`.
- **What it may use:** the limits stand in the file of the runner. A round of a space with 226 pages used about 1 million tokens.
