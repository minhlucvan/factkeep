# Small scripts run in a safe box, and only on what is left to do

## Why

A mandate must check a unit, a query must add up by month, a source must be cleaned, a playbook must know whether to start. Each is a few lines of code. Today such code needs a runner, a computer where someone allowed it, and a new process, with all the rights of its user. That is too much for ten lines, and too open for code that an agent wrote a minute ago.

The owner asked on 27 December 2026 for one scripting engine with a safe context, for mandates, queries, cleaning, sums, extraction, plugins and routines, and for an order of execution that saves the resources of the server.

## What Changes

- **A script in a box:** JavaScript that gets values and gives values back. It has no files, network, clock, store or keys, so it can do nothing else.
- **The same box in many places:** a query, a check of a mandate, the cleaning of items, a tool of a bundle, and the start of a playbook. One shape in, one shape out.
- **It may run on the server,** apart from the process that holds the stores. It needs no runner.
- **An agent can write one and use it at once** in a question, because it can only see what the agent may read and changes nothing. A script that decides something, such as a check of a mandate, needs one yes.
- **The cheapest step goes first.** A query says what it wants, and Factkeep chooses the order: what is known already, then the index, then the built-in conditions and sums, and a script only for the rest.
- **The same work is not done twice.** A script gives the same answer for the same input, so the answer is kept and used again.
- **A small library that we look after:** exact numbers, texts, reading tables and amounts with their quotes, and comparing sources. It runs inside the box, uses the same rules as Factkeep, and is tested as a product of its own. [api.md](api.md) describes it.
- **Agents write the scripts and look after them.** Each space keeps them in its bundles, with rules in plain words, cases and sample data in one version. Factkeep runs the tests itself. [upkeep.md](upkeep.md) describes it.
- **A person is asked where it matters.** Scripts that decide always need a yes. Scripts that clean or extract may update by themselves, if a person allowed it and little changes.
- **Limits that hold:** steps, memory, size and a share for each space. A script that is too expensive ends, and harms nobody.

## Capabilities

### New Capabilities

- `script-box`: what a script can see and do, its limits, and where it is used
- `script-library`: what a script can use, and what holds for it after an update
- `script-upkeep`: where scripts and their tests lie, how they change, and when a person is asked
- `query-order`: how a question over many facts is answered with little work

### Modified Capabilities

None. What exists works as before.

## Impact

- **Two new crates.** `crates/script` is the outside of the box, and has two users from the first day, the command line and the server. `crates/script-inside` is what runs in it, built for WebAssembly. It uses `crates/core`, so that no rule is written twice. The folder `box/` has the library, its guide and its tests. Both crates need a rule in `xtask/src/boundaries.rs`, and two outside crates come in: one that runs WebAssembly, and `rquickjs`. The shapes go to `crates/contract`, the order of a query to `crates/core` as a pure rule, and the reading to `crates/app`.
- **One decision becomes narrower.** [D-a-runner-does-the-work](../../decisions/D-a-runner-does-the-work.md) says that the server never runs code. It now says: no code that can reach anything. The owner allowed this on 27 December 2026. The rest of the decision is still proposed: [D-scripts-in-a-box](../../decisions/D-scripts-in-a-box.md).
- **It helps two other plans:** checks in [accept-by-mandate](../accept-by-mandate/proposal.md), and cleaning in [add-sources](../add-sources/proposal.md). Neither has to wait for it.

## Not in this change

- **Python, packages, files or network.** That stays with the scripts of a runner.
- **A second language.** The box could hold one later, without a change for those who use it.
- **Scripts in the browser,** or scripts that draw something.
- **A script that asks the store for more while it runs.** It gets its input whole, or in parts that Factkeep chooses.
- **Formulas.** A formula stays data ([D-sources-in-surfaces-out](../../decisions/D-sources-in-surfaces-out.md)). A script is the next step up.
- **A link to Git.** A bundle can be pulled, committed and pushed by hand. Factkeep does not talk to a repository.
- **One library of scripts for several spaces.** A copy names its origin.
- **The order of queries, updates by themselves and the other places** wait for the owner. The box and its library are built first: the owner said so on 28 December 2026.
