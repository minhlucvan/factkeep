# A plugin bundle answers questions and reacts to events

## Why

Agents and people ask the same questions again: how did sales go, what changed in the prices, is the stock enough. Today each agent writes its own script for that, with its own mistakes, and nobody sees which script gave which number. And nothing happens by itself: if a price changes, someone must notice it and make a task.

The owner asked for this on 26 December 2026: a plugin bundle that can be a trigger, a handler or a query, as in serverless. One registers a script or an agent as a tool, asks it something, and an agent gathers the data and reports.

The standard for plugins is decided ([[D-plugin-standard]]), but no part of it is built.

## What Changes

- **A bundle is one folder** with `plugin.toml`, its scripts and its instructions. It lies in the scope that it serves, has versions, and works only after a person approved it.
- **A bundle has tools.** A tool is a **script** in any language, or an **agent** with instructions. An agent tool can name other tools: they run first, and their results are its inputs. So scripts fetch and count, and the agent puts it together and reports.
- **Anyone who may work can ask a tool:** `factkeep query shop/plugins/sales/report "Which tea sold best in May?"`, or the same over MCP. The answer comes back when it is ready.
- **A bundle can have triggers:** a fact changed in a scope, a person approved something, or a time of day. A trigger asks a tool, as a person would.
- **A question is a task, and an answer is an artifact.** So the board, history, limits, locks and approval work as they do today. What a tool gives is `proposed` and names the exact tool version and inputs.
- **A runner does the work.** `factkeep runner` is a program on a computer that the owner chooses. It takes the waiting questions and starts the script or the agent program. The server itself still runs no code.

## Capabilities

### New Capabilities

- `plugin-bundles`: what a bundle is, how a tool is asked and run, and what starts it by itself

### Modified Capabilities

None. A workspace without bundles works as before.

## Impact

- **Owner of the change:** `crates/team` for bundles, questions and triggers. The values are in `crates/contract` and the rules without storage in `crates/core`. The runner is in `crates/cli`. Then `mcp`, `server` and `review`. No new import rule and no new dependency
- **The [Vision](../../Vision.md) changed, and the owner accepted that with this plan** on 26 December 2026: [[D-a-runner-does-the-work]]. It said that we are no program that starts agents, and no scheduler. After this the runner is both, for the tools of a bundle, on a computer where someone turned it on. The server and the ledger stay as they are
- **[[D-plugin-standard]] gets a fourth shape of answer:** a report with facts. The tools of a bundle use the same one request in and one answer out
- **Routines became playbooks** on 26 December 2026: [[D-playbooks-are-processes]]. Their rules for one event and for stopping are in the plan `run-playbooks`, which uses the triggers of this change

## Not in this change

- **A wall around scripts.** A script has all rights of the user who starts the runner. The guide says to use a user of its own or a container
- **A shop for bundles,** or installing what a script needs
- **An address on the internet that others can call.** A script or the CI sends an outside event with one command
- **Connectors, renderers, processors, resolvers and selectors.** They keep their place in the standard, and can come later as more kinds of tool
- **Tools that change something outside,** such as sending a mail or placing an order. A tool answers. We cannot stop a script from doing more, so the guide says it, and whoever approves the bundle looks for it
