# A person approves ahead of time, and checks do the rest

## Why

Today each version waits until a person has decided about it. That is right for a contract and wrong for the fortieth price of a feed: people either stop reading or become the bottleneck. The owner said on 27 December 2026: "I want the system more autonomous while not losing control", with one approval first, facts that pass through, validators, reconciliation and agents that check, and people "only when needed, or for tracing and correction".

## What Changes

- **A person approves a mandate once.** It says which changes it covers, which checks they must pass, how many a day, and when it ends. What passes counts at once, without a person.
- **Three ways for a change:** it passes through, it passes checks, or it waits for a person. Without a mandate, everything waits as today.
- **Three kinds of checks:** rules that are built in, such as a limit on how far a value may move and a comparison with a second source, scripts of a bundle, and an agent that judges the work of another.
- **People get only the exceptions:** a check that says no or is not sure, sources that disagree, and a mandate that stopped.
- **Accepted is not approved.** Each answer and page says "accepted under the mandate `tea-prices`", and never that a person looked at it.
- **Everything can be traced and taken back.** One command takes back all that a mandate accepted since a day. It adds versions and deletes none.
- **A mandate stops itself** when people correct too much of what it accepted.
- **The system suggests mandates.** After a person approved 20 changes of one kind without changing one, it offers a mandate for the rest.

## Capabilities

### New Capabilities

- `mandates`: how a person accepts changes ahead of time, what checks them, and how the person keeps control

### Modified Capabilities

- `review`: what a mandate accepted no longer waits for a decision

## Impact

- **Owner of the change:** `crates/team`, which writes what was accepted and why. The shapes go to `crates/contract`, the built-in rules to `crates/core`, checks that are scripts or agents run at the runner in `crates/cli`, and the pages are in `crates/review`.
- **No new crate, no new import rule and no new dependency.**
- **Checks by scripts and agents need `run-plugin-bundles`.** The rest does not.
- **No promise about approvals becomes weaker.** Only a person approves, and no agent decides about its own work. The proposed decision is [D-approve-ahead-of-time](../../decisions/D-approve-ahead-of-time.md).
- The change [add-sources](../add-sources/proposal.md) uses this: one yes to a source can cover its facts too.

## Not in this change

- **Mandates for things that give power:** mandates themselves, bundles and other code, sources, the rules of folders, keys, the folders of agents, the handbook and `how-we-work`. Each version of these still needs a person.
- **Steps of a playbook that ask for a person's yes.** They ask for a person on purpose. Whether a step may ask for less is a question for `run-playbooks`.
- **A mandate over more than one space.**
- **Learning the limits by itself.** The system suggests, and a person says yes.
