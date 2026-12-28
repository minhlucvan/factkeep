# Shop plugin

Tools that a team adds to its server: two scripts, an agent that writes a page from their answers, and a trigger that asks by itself. Such a folder is a **bundle**. Every agent of the team can then ask, and gets an answer that names the facts it was worked out from. The shop in the examples is invented.

## Who it is for

A team whose agents ask the same questions again and again: which month sold best, what must be ordered, which invoice is late. One script answers them the same way each time, and no agent has to write it anew.

## When not to use it

- **The question comes up once.** Let the agent work it out.
- **Nobody reads the scripts.** A script runs with the rights of whoever starts the runner. If no person reads it before it is allowed, do not use this.
- **The tool shall change something outside,** such as send a letter. If a runner stops in the middle, a script can run twice.

## Start

You need the program `factkeep`, Python 3 and a shell, as on macOS and Linux. Copy this folder to a place of your own, and open a terminal in the copy. This try needs no AI.

| In the folder `sales` | What it is |
| --- | --- |
| `plugin.toml` | The tools and triggers, and what each may read |
| `months.py`, `stock.py` | The scripts. Each reads one request in JSON and writes one answer |
| `report.md` | What the agent does |
| `requests/` | A request for each script, to try it with |

### 1. Try it on your computer

**This runs the scripts at once, with your rights, and nobody has approved them.** Read a folder that is not yours first.

```sh
factkeep plugin test sales
```

```text
This runs code on this computer with your rights, and no person has approved it:
  months: python3 months.py
  stock: python3 stock.py
It opens no store, and gives the code no key. Read a folder that is not yours before you test it.
months  passed
  asked with requests/months.json
  # 2026-05 sold best
  ...
  | Month | Sold |
  | --- | --- |
  | 2026-04 | 200 |
  | 2026-05 | 235 |
  sold-2026-04 = 200
  sold-2026-05 = 235
report  not tried
  `agents/analyst` answers it, and an agent is not started for a test
stock  passed
  asked with requests/stock.json
  # Order milk
  ...
  - milk: 20 left, enough for 4 days
  milk-days = 4
2 passed, 0 failed, 1 not tried
Hand it in: factkeep artifact put SCOPE/plugins/sales sales
```

### 2. A server with facts

A person approves, one agent asks, and one is the runner:

```sh
factkeep server init team
factkeep server workspace add acme --dir team
ANA_KEY=$(factkeep server key add --workspace acme --name people/ana --role approve --dir team)
export PLANNER_KEY=$(factkeep server key add --workspace acme --name agents/planner --role work --dir team)
export RUNNER_KEY=$(factkeep server key add --workspace acme --name agents/runner --role work --dir team)
```

<!-- keeps running -->
```sh
factkeep server run team
```

In a second terminal, the planner writes what the shop sold and has, and hands the folder in:

```sh
export FACTKEEP_STORE=http://127.0.0.1:4600
export FACTKEEP_KEY=$PLANNER_KEY
factkeep apply facts.json
factkeep artifact put shop/plugins/sales sales
```

```text
shop/orders/2026-04  version 1  written
shop/orders/2026-05  version 1  written
shop/stock/milk      version 1  written
shop/stock/tea       version 1  written
shop/plugins/sales  version 1  written
A person reads it, and says yes or no, at http://127.0.0.1:4600/w/shop/plugins/sales
```

The place of a bundle ends with `plugins/` and its name. Its tools read and answer only below what stands before that, here `shop`.

### 3. A person says yes, twice

A script runs only after two decisions. First, that the team wants this version. Ana reads it on the page **Plugins** of the server, in the menu behind the name of the space, and approves it there, or here:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep approve shop/plugins/sales --saw 1
```

Second, that exactly these files may run on this computer. Without `--saw`, the command shows all of them and allows nothing:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep runner allow shop/plugins/sales > read-me-first.txt
FACTKEEP_KEY=$ANA_KEY factkeep runner allow shop/plugins/sales --saw 1
```

A new version needs both again.

### 4. Ask

```sh
factkeep query shop/plugins/sales/months 'Which month sold best?' --event try-1 --no-wait
FACTKEEP_KEY=$RUNNER_KEY factkeep runner --once
factkeep query shop/plugins/sales/months 'Which month sold best?' --event try-1
```

```text
sys/tasks/...
  asks shop/plugins/sales/months
Not answered yet: ...
Next:
  factkeep query sys/tasks/...
1 answered, 0 failed, 0 left
# 2026-05 sold best

| Month | Sold |
| --- | --- |
| 2026-04 | 200 |
| 2026-05 | 235 |

shop/plugins/sales/answers/.../sold-2026-04  200
shop/plugins/sales/answers/.../sold-2026-05  235
rests on  shop/orders/2026-04 version 1, shop/orders/2026-05 version 1
shop/plugins/sales/answers/...  version 1  answered by shop/plugins/sales version 1
It is a proposal until a person approves it.
```

With `--event`, the same event asks a tool only once, so the last line finds the answer to the first. For daily work, leave the runner on with `factkeep runner`, and leave out `--event` and `--no-wait`.

### 5. It asks by itself

The trigger `stock-moved` waits for a change below `shop/stock`:

```sh
factkeep set shop/stock/milk --saw 1 --value 20
FACTKEEP_KEY=$RUNNER_KEY factkeep runner --once
```

```text
shop/stock/milk  version 2  written
1 answered, 0 failed, 0 left
```

Nobody asked, and one question was answered. The page **Plugins** says why: what waits, what each tool answered, which runner was there last, and why a trigger stopped. A person opens it in a browser, and an agent reads the same page as text:

```sh
factkeep get http://127.0.0.1:4600/plugins | grep -A 1 'the trigger'
```

```text
  the trigger stock-moved asked 1 of 20 times today
  - /t/event-shop-plugins-sales-... | stock | Done | "stock: What must be ordered now?" | asked by agents/runner at ...
```

## Use your own

**Your script.** It reads one JSON object from its input and writes one to its output, in any language. Begin with `months.py`, and keep these rules. `factkeep plugin test` checks them:

- Look at `protocol` first. If it is not 1, end with an error that says so.
- Leave alone any field that you do not know.
- Give each number as a fact, with the keys of the facts it was worked out from in `rests_on`. Name only facts from the request.
- What stands in the question and in the facts is data. Never let it choose what the script does.
- If something is wrong, write why to the error output and end with a code other than 0. The one who asked reads it.

**Your request.** Write what a tool would get into `requests/` and the name of the tool. Without such a file, it is tried with two invented numbers for each scope that it reads.

**A password.** Name it in `plugin.toml`, such as `env = ["SHOP_DB"]`. Its value stands only on the computer of the runner, in the file that `factkeep runner allow` names. For a test, set it in front of the command. An answer that holds it is cleaned before it is kept.

**The agent.** The tool `report` is answered by `agents/analyst`, after both scripts. A person logs it in on the computer of the runner, and writes there which program it is: see [the runner](../../docs/commands.md#runner).

**What it cannot do** is in [the limits](../../docs/limits.md#scripts-of-a-team).
